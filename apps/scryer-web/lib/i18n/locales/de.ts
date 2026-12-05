import type { LocaleDictionary } from "../types";

const de: LocaleDictionary = {
  "settings.defaultMonitorType": "Standardüberwachung für neue Titel",
  "settings.defaultMonitorTypeHelp":
    "Anfangsauswahl beim Hinzufügen oder Anfragen eines Titels. Vorhandene Titel und Listenabonnements bleiben unverändert.",
  "settings.libraryDefaultTitleTags": "Tags für neue Titel",
  "settings.libraryDefaultTitleTagsHelp":
    "Wird jedem Titel hinzugefügt, der dieser Bibliothek hinzugefügt wird – von Hand, aus einer Liste oder durch Genehmigung einer Anfrage. Titel, die ein Bibliotheksscan findet, und bereits vorhandene Titel bleiben unverändert.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Diese Prowlarr-Version wird nicht unterstützt. Prowlarr auf 2.0 oder neuer aktualisieren.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "Die Proxy-Konfiguration wurde nicht gefunden.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "Dem Download-Client ist ein Proxy zugewiesen, aber das Proxy-Repository ist nicht angebunden.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "Der Wiederherstellungs-Suchjob wurde nicht gefunden.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "Die Download-URL des Releases ist ungültig.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Nicht unterstütztes Release-Flag.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Release-Name und Quelle sind erforderlich und müssen begrenzt sein.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Ein ausgewählter Client erfordert ein Release-Protokoll.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "Die Release-Größe darf nicht negativ sein.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "Release-URL oder Flag-Liste überschreitet die Eingabegrenze.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "Die Release-URL muss HTTP, HTTPS oder einen gültigen Magnet-Link verwenden.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Ein Ersatzpasswort ist erforderlich.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Die aufgelösten NZB-Bytes sind ungültig.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "Der zugewiesene Download-Client wurde nicht gefunden.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd benötigt einen API-Schlüssel oder Benutzername und Passwort.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Dieser gesuchte Eintrag wurde nicht gefunden. Lade die Seite neu.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "Der Suchauslöser ist deaktiviert.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "Der Suchauslöser existiert nicht mehr.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "Der Suchauslöser ist nicht verfügbar.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Ungültige Facette in der gespeicherten Suche.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED":
    "Eine Suchfacette ist erforderlich.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Nicht unterstützte Suchfacette.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "Eine Beschaffungssuche läuft bereits.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Nicht unterstützte Version der gespeicherten Suche.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Staffel und Folge müssen Zahlen enthalten.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Staffel und Folge sind erforderlich.",
  "error.reason.ACQUISITION_SEASON_INVALID":
    "Die Staffel muss eine ganze Zahl sein.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "Das Ziel der Staffelpaket-Suche hat weder einen durchsuchbaren Titel noch externe IDs.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Ungültiger Staffelwert.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Ein Seeding-Profil mit diesem Namen existiert bereits.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Das Seeding-Profil wurde nicht gefunden.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "Die ausgewählte Bibliothek ist nicht verfügbar oder mit diesem Endpunkt nicht kompatibel.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "Die ausgewählte Staffel passt nicht mehr zu diesem Titel. Aktualisiere den Titel und versuche es erneut.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "Das Ziel der Serienfilm-Suche hat keinen durchsuchbaren Titel.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "Die Nutzlast überschreitet die Größenbeschränkung für die Bereitstellung.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Dieser Titel wird gerade verschoben. Die Suche ist verfügbar, sobald die Verschiebung abgeschlossen ist.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Der Titel wurde nicht gefunden.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Der ausgewählte Titel wurde nicht gefunden.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "Der Titel hat weder einen Namen noch externe IDs.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "Die zugewiesene Transport-Proxy-Konfiguration ist ungültig.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "Das gesuchte Element wurde nicht gefunden.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Ungültige Art des gespeicherten gesuchten Elements.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Ungültige Weaver-Job-Identität.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Ungültige Weaver-Job-ID.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Dieser Weaver ist zu alt für Torrents. Aktualisiere Weaver, um ihn für Torrents zu verwenden.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API-Schlüssel sind Benutzern vorbehalten, die Systemeinstellungen verwalten.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Entwicklungs-API-Schlüssel müssen eindeutige Lookup-IDs haben.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Ungültige Deklaration eines Entwicklungs-API-Schlüssels.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "Die Lookup-ID des Entwicklungs-API-Schlüssels kollidiert mit einem benutzerverwalteten Schlüssel.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "Die Lookup-ID des Entwicklungs-API-Schlüssels hat ein anderes Geheimnis.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "Der Besitzer des Entwicklungs-API-Schlüssels existiert nicht.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "Aus der Umgebung angelegte API-Schlüssel werden über SCRYER_DEV_API_KEYS verwaltet.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "Der API-Schlüssel ist abgelaufen oder widerrufen.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "Die Bezeichnung des API-Schlüssels darf keine Steuerzeichen enthalten.",
  "error.reason.API_KEY_LABEL_REQUIRED":
    "Eine Bezeichnung für den API-Schlüssel ist erforderlich.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "Die Bezeichnung des API-Schlüssels darf höchstens 120 Zeichen lang sein.",
  "error.reason.API_KEY_OWNER_DISABLED":
    "Der Besitzer des API-Schlüssels ist deaktiviert.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "Der Besitzer des API-Schlüssels existiert nicht mehr.",
  "error.reason.API_KEY_VALUE_INVALID": "Ungültiger API-Schlüssel.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Der Update-Hinweis für die Anwendung ist nicht verfügbar.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Eine vorhandene Sicherung der Anwendung wird nicht überschrieben.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag passt nicht zum aktuellen Update-Hinweis der Anwendung.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag darf nicht leer sein.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion passt nicht zum aktuellen Update-Hinweis der Anwendung.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion muss echt neuer sein als die laufende Version.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion darf nicht leer sein.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Diese Installation kann nicht über die Anwendung aktualisiert werden.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Ungültiger Installer-Digest.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "Für das Anwendungsupdate ist nicht genug freier Speicher vorhanden.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Ein Anwendungsupdate läuft bereits.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "Das Journal des Anwendungsupdates enthält eine nicht unterstützte Phase.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "Das Journal des Anwendungsupdates verwendet ein nicht unterstütztes Schema.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Es ist kein Update-Hinweis für die Anwendung verfügbar.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "Die laufende Programmdatei hat kein übergeordnetes Verzeichnis.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "Der Lauf des Anwendungsupdates wurde nicht gefunden.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "Das Tag im Update-Manifest passt nicht zu expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "Die Version im Update-Manifest passt nicht zu expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "Du hast keine Berechtigung für diese Aktion.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "Du hast keinen Zugriff auf diese Bibliothek.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Das Einreihen zusätzlicher Dateien kann vorhandene Medien nicht ersetzen.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Das Einreihen zusätzlicher Dateien unterstützt noch keine Sammlungen als Bereich.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Das Einreihen zusätzlicher Dateien erfordert einen Titel oder eine Folge als Bereich.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Das Einreihen zusätzlicher Dateien unterstützt nur Titel und einzelne Folgen als Bereich.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Das Einreihen zusätzlicher Dateien für einen Titel unterstützt nur Filme.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "Die Suche nach dem besten Release wird für Sammlungen nicht unterstützt.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "Der Sperrlisteneintrag wurde nicht gefunden.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Die Facette eines Titels kann nicht geändert werden, da Titel nicht zwischen Bibliotheken wechseln können.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Mindestens ein Sammlungsfeld muss angegeben werden.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "Ein Sammlungsindex ist erforderlich.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND":
    "Die Sammlung wurde nicht gefunden.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED":
    "Ein Sammlungstyp ist erforderlich.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Unbekannter Sammlungstyp.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Ein konfiguriertes Qualitätsprofil fehlt im Katalog.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "Vor dem Löschen von Dateien auf dem Datenträger muss die Löschvorschau bestätigt werden.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Für diesen Titel ist bereits ein Download in der Warteschlange.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "Der ausgewählte Download-Client ist deaktiviert.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "Der ausgewählte Download-Client existiert nicht.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Der ausgewählte Download-Client kommt nicht in Frage.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Mindestens ein Feld der Folge muss angegeben werden.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "Der Folge fehlt die Folgennummer.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "Der Folge fehlt die Staffelnummer.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "Die Folge wurde nicht gefunden.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Folgensuchen erfordern eine Staffel.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED":
    "Ein Folgentyp ist erforderlich.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Unbekannter Folgentyp.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Der vorhandene Download kann nicht mehr sicher ersetzt werden.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Diese externe ID ist bereits einem anderen Titel zugewiesen.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "Einer der ausgewählten Indexer ist unbekannt.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "Die interaktive Release-Suche wurde nicht gefunden.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND":
    "Die Bibliothek wurde nicht gefunden.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Ein Tag ist sowohl zum Hinzufügen als auch zum Entfernen aufgeführt; wähle eines davon.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Dieses Release ist ein Magnet-Link und hat keine Datei zum Herunterladen.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "Für diese Mediendatei läuft bereits ein Löschvorgang.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND":
    "Die Mediendatei wurde nicht gefunden.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "Die Metadatensprache muss eine der folgenden sein: eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces oder rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "Die Mindestverfügbarkeit muss announced, in_cinemas oder released sein.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "Die Mindestverfügbarkeit gilt nur für Filme.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Es können höchstens 50 Releases auf einmal heruntergeladen werden.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND":
    "Der Filmeintrag wurde nicht gefunden.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG hat keine Metadaten für diesen Film geliefert.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Filmsuchen dürfen keine Staffel oder Folge enthalten.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "Der Film hat keinen kanonischen Ordnerpfad.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Dies ist kein definiertes Tag; ein Administrator muss es in den Einstellungen anlegen, bevor es verwendet werden kann.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Es ist kein Qualitätsprofil konfiguriert; wähle ein globales, Kategorie-, Bibliotheks- oder Titelprofil.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Dieses Release hat keine nutzbare Download-Quelle.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Eine ausstehende Umbenennung verweist auf ein Titel-Tag, das nicht mehr existiert.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Eine Haupt-Filmdatei kann nur für Filme, Serienfilm-Dateien oder Folgendateien festgelegt werden.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Gib genau eines an: Titel-ID oder Suchanfrage.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Wähle mindestens ein Release zum Herunterladen aus.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Dieses Release ist nicht mehr in den Suchergebnissen. Starte die Suche erneut.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "Das Release hat kein Protokoll.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "Das Release hat keine nutzbare Download-Quelle.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "Die Release-Größe stimmt nicht mit dem signierten Kandidaten überein.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId muss auf einen Stammordner der Bibliothek des Titels verweisen.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "Die Bibliothek des Titels muss mindestens einen Stammordner haben.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED":
    "Eine Suchanfrage ist erforderlich.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Die ausgewählte Datei liegt außerhalb des kanonischen Filmordners des Titels.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "Die ausgewählten Release-Dateien überschreiten die Grenze von 64 MiB für ein Download-Paket.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "Der Serienfilm gehört nicht zu diesem Titel.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "Die Verknüpfung des Serienfilms wurde nicht gefunden.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "Der Serienfilm wurde nicht gefunden.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Mindestens ein Serienfilm muss angegeben werden.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Serienfilm-Suchen dürfen keine Staffel oder Folge enthalten.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "Die SMG-ID muss eine positive Zahl sein.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG hat keine Serie zu diesem Titel.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "Ungültiges Snapshot-JSON.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Der Snapshot-Titel fehlt oder ist mehrdeutig.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "Der Snapshot-Titel existiert nicht mehr.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Mindestens ein Tag zum Hinzufügen oder Entfernen muss angegeben werden.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Titel dieses Typs haben keine Serienmetadaten.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "Ein Titel kann höchstens 50 Tags tragen; mit dieser Änderung wären es mehr.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Nicht unterstützte Titelfacette.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Mindestens ein Titelfeld muss angegeben werden.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "Eine Titelidentität ist erforderlich.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Ein Titelname ist erforderlich.",
  "error.reason.CATALOG_TITLE_REQUIRED":
    "Mindestens ein Titel muss angegeben werden.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Ein Titel-Tag hat sich geändert, während seine Umbenennung ausstand.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Zu viele gleichzeitige interaktive Suchen.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "Die TVDB-ID muss eine Zahl sein.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "Ein Kandidatenübergang muss die erwarteten Zustände angeben.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "Der Abschluss eines Lebenszyklus-Aktionsschritts muss ein Versuchsergebnis enthalten.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "Die Lebenszyklusregel hat für diesen Titel bereits einen aktiven Kandidaten.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "Der Fortschritt einer Lebenszyklus-Sequenz akzeptiert höchstens 100 Kandidaten pro Seite.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "Ein generischer Lebenszyklus-Job muss im Zustand „Wird ausgelöst“ beginnen.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Der Marker einer fehlgeschlagenen Lebenszyklus-Sequenz enthält nicht die ID des fehlgeschlagenen Schritts.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Angenommene Lebenszyklus-Jobquittungen erfordern eine echte Job-Run-ID.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "Die Mitgliedschaft in der Lebenszyklus-Sequenz ist abgeschlossen, bis ein Nicht-Treffer bestätigt wird.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "Ein Übergang einer Lebenszyklus-Jobquittung muss die erwarteten Zustände angeben.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "Die Quittungsprojektion einer Lebenszyklus-Sequenz akzeptiert höchstens 700 Schritte.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Ein wiederholter Lebenszyklus-Aktionsschritt muss seinen Versuch weiterzählen.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Diese Lebenszyklusregel hat aktive Kandidaten oder einen Aktionsverlauf; deaktiviere sie stattdessen.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "Der Lebenszyklus-Aktionsschritt passt nicht zur gespeicherten Sequenzidentität.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "Die Übernahme eines Lebenszyklus-Aktionsschritts muss einen nicht negativen, laufenden Versuch starten.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "Der Marker einer fehlgeschlagenen Lebenszyklus-Sequenz bewahrt das Schrittpräfix nicht.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "Die Übernahme eines Lebenszyklus-Aktionsschritts hat eine ungültige Zielidentität.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Dem Marker einer erfolgreichen Lebenszyklus-Sequenz fehlen vollständige Schrittnachweise.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "Der Abschlussmarker des Lebenszyklus passt nicht zu den gespeicherten Schrittnachweisen.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "Abschlussmarker der Lebenszyklus-Sequenz und Endzustand des Kandidaten widersprechen sich.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "Der Abschlussmarker der Lebenszyklus-Sequenz hat ungültige erwartete Schritt-IDs.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "Das Plugin ist nicht mehr installiert.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Plugin-Einstellungen erfordern ein installiertes Plugin.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "Zum Ersetzen von Qualitätsprofilen ist ein Bereich erforderlich.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "Zum Auflisten von Qualitätsprofilen ist ein Bereich erforderlich.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Kopierte Regelsätze müssen gewöhnliche Benutzerregeln sein.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "Der Regelsatz gehört nicht zum angeforderten Paket.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Zum Löschen einer Einstellungsüberschreibung werden Bereich und Schlüssel der Einstellung benötigt.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Dieser Einstellungsschlüssel kommt in mehr als einer Kategorie vor.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Zum Lesen einer Einstellung werden Bereich und Schlüssel der Einstellung benötigt.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Zum Aktualisieren einer Einstellung werden Bereich und Schlüssel der Einstellung benötigt.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "Der Einstellungswert darf nicht leer sein.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Die Konfiguration des Untertitelanbieters wurde nicht gefunden.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Mindestens ein Feld der Untertitelanbieter-Konfiguration muss angegeben werden.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY":
    "Unbekannter Einstellungsschlüssel.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "Die Blob-Nutzlast der Sicherung ist kein gültiges Base64.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "Der Blob-Nutzlast der Sicherung fehlen die Base64-Bytes.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "Die Sicherungszeile enthält einen nicht unterstützten PostgreSQL-bytea-Wert.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "Die wiederhergestellte Datenbank hat die Fremdschlüsselprüfung nicht bestanden.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "Die Sicherungszeile enthält eine Ganzzahl außerhalb des SQLite-i64-Bereichs.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "Die Sicherungszeile enthält einen nicht unterstützten Zahlenwert.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "Der Sicherungszeile fehlt eine Pflichtspalte.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "Die Sicherungszeile enthält null in einer Pflichtspalte.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Eine Sicherungszeile konnte nicht importiert werden.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Ungültige Sicherungszeile.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "Die Sicherungszeile muss ein Objekt sein.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "Die Sicherungszeile konnte nicht gelesen werden.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "Die Tabellennutzlast der Sicherung fehlt.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "Die Tabellen der Sicherung passen nicht zum aktuellen Wiederherstellungskatalog.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "Die Sicherungszeile enthält einen leeren Pflicht-Zeitstempel.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "Die Prüfung der Datenbankmigration ist fehlgeschlagen; es stehen Migrationen aus.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "Die Wiederherstellung aus einem vorbereiteten Sicherungsverzeichnis wird nur für PostgreSQL unterstützt.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE enthielt kein Passwort.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "SCRYER_DB_PASSWORD_FILE konnte nicht gelesen werden.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "Die PostgreSQL-Datenspeicher-URL muss einen Datenbanknamen enthalten.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "Die PostgreSQL-Datenspeicher-URL muss einen Host enthalten.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Das PostgreSQL-Passwort konnte nicht in der Datenspeicher-URL gesetzt werden.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "Der PostgreSQL-Datenspeicher benötigt SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE oder ein Passwort in der URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "Die PostgreSQL-Datenspeicher-URL muss einen ausdrücklichen sslmode enthalten.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "Der PostgreSQL-SSL-Modus wird nicht unterstützt.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "Der PostgreSQL-Benutzername konnte nicht in der Datenspeicher-URL gesetzt werden.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "Der PostgreSQL-Datenspeicher benötigt SCRYER_DB_USER oder einen Benutzernamen in der URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Die Nutzlast des wiederhergestellten Domänenereignisses konnte nicht kodiert werden.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Die wiederhergestellte Release-Erklärung konnte nicht komprimiert werden.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Die wiederhergestellte Release-Erklärung konnte nicht kodiert werden.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "Eine vorhandene wiederhergestellte Release-Erklärung wurde als null kodiert.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "Der wiederhergestellte Wert enthält ungültiges JSON.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Ein erforderlicher wiederhergestellter Wert ist null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "Die Zeilenanzahl der wiederhergestellten Tabelle stimmt nicht mit der Sicherung überein.",
  "error.reason.DATASTORE_URL_INVALID": "Ungültige SCRYER_DB_URL.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "Die Datenspeicher-URL muss SQLite oder PostgreSQL verwenden.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Ein Änderungstyp des Entdecken-Kontexts wird nicht unterstützt.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "Das Titelbild der Entdecken-Startseite wurde nicht gefunden.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "Das inkrementelle Neuladen von Entdecken ergibt mehr als 250 geänderte Einträge und liegt damit über dem SMG-Limit.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Eine ausstehende Entdecken-Änderung hat ungültiges JSON für den vorherigen Eintrag.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Eine ausstehende Entdecken-Änderung hat ungültiges Roh-JSON für den Eintrag.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "Einer ausstehenden Entdecken-Änderung fehlt das Roh-JSON des Eintrags.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "Einer ausstehenden Entdecken-Änderung fehlt der Eintragsschlüssel.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "Einer ausstehenden Neuzuordnung in Entdecken fehlt der vorherige Eintragsschlüssel.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "Einer ausstehenden Entfernung in Entdecken fehlt der Eintragsschlüssel.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Ungültiges JSON in der Download-Client-Konfiguration.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Ungültiges JSON in der Download-Client-Konfiguration.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Die gespeicherten Remote-Pfadzuordnungen sind ungültig.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Eine Zeile der Remote-Pfadzuordnung wiederholt einen Remote-Pfad, der bereits zugeordnet ist.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Jede Zeile der Remote-Pfadzuordnung muss das Format REMOTE => LOCAL verwenden.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "Der lokale Pfad einer Remote-Pfadzuordnung muss absolut sein.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "Der Remote-Pfad einer Remote-Pfadzuordnung darf nicht mit Leerraum enden.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "Der Remote-Pfad einer Remote-Pfadzuordnung darf nicht mit Leerraum beginnen.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "Einer Zeile der Remote-Pfadzuordnung fehlt der lokale Pfad.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "Einer Zeile der Remote-Pfadzuordnung fehlt der Remote-Pfad.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Für dieses Plugin läuft keine Installation.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "Die Folge wurde nicht gefunden.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "Du hast keinen Zugriff auf diese Bibliothek.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "Das externe Konto ist bereits mit einer anderen Anbieteridentität verknüpft.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Dieses Konto ist bereits mit einem anderen Benutzer verknüpft.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "Die API-Version der externen Anwendung wird nicht unterstützt.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Die Version der externen Anwendung konnte nicht ermittelt werden.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "Die externe Anwendung hat keine API-Version gemeldet.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "Die Quell-URL hat einen ungültigen Host.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "Die Importsitzung existiert nicht mehr. Verbinde dich erneut.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "Die Quell-URL gehört zu einer anderen Anwendung.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID":
    "Die Quell-URL ist ungültig.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "Die Quell-URL darf keinen Query-String und kein Fragment enthalten.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Die Quellanwendung ist nicht erreichbar. Prüfe die URL und ob sie läuft.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "Die Quellanwendung hat den API-Schlüssel abgelehnt.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Zu viele Anfragen an die Quellanwendung. Versuche es gleich noch einmal.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "Die Quellanwendung bietet die erwartete API nicht an. Prüfe die URL und ihren Basispfad.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "Die Quellanwendung hat eine Antwort geliefert, die Scryer nicht lesen konnte.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "Die Quellanwendung hat mehr Daten geliefert, als Scryer annimmt.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Diese Regelimport-Anfrage ist ungültig.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Dieser Import wurde bereits mit einer anderen Quelle gestartet. Starte einen neuen Import.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Dieser Regelimport existiert nicht oder gehört einem anderen Benutzer.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Es laufen zu viele Regelimporte. Warte, bis einer abgeschlossen ist.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "Für diese Quelle ist ein API-Schlüssel erforderlich.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer kann Regeln aus dieser Quelle noch nicht umwandeln.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Die Regeln konnten nicht aus der Quellanwendung gelesen werden.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "Die Quelle hat mehr Regeln, als ein Import annimmt.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "Der Regelimport wurde vor dem Abschluss unterbrochen.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Eine Regel mit diesem Namen existiert bereits, daher wurde sie übersprungen.",
  "error.reason.RULE_IMPORT_ITEM_FAILED":
    "Diese Regel konnte nicht importiert werden.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Einige Qualitätsprofile konnten nicht aus der Quelle gelesen werden.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "Die Quelle verweist auf mehr verbundene Anwendungen, als ein Import liest.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Dieses Custom Format verwendet Bedingungen, die Scryer nicht umwandeln kann, daher wurde keine Regel gespeichert.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Dieses Custom Format konnte nicht gelesen werden, daher wurde keine Regel gespeichert.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Qualitätsprofile bewerten dieses Format unterschiedlich, und Scryer kann einige davon keinem einzelnen Scryer-Qualitätsprofil zuordnen. Die Regel vergibt 0 Punkte, bis du sie prüfst.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer konnte den Import aus seinen eigenen Einstellungen nicht vorbereiten. Es wurden keine Regeln gespeichert.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "Die Punktzahl folgt dem gleichnamigen Scryer-Qualitätsprofil.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Jedes Qualitätsprofil bewertet dieses Format mit 0, daher vergibt die Regel 0 Punkte.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Diese Regelgruppe konnte nicht übersetzt werden und wurde daher als Startregel gespeichert, die du von Hand fertigstellst.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr hat mehr Daten geliefert, als ein Import liest.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Die Regelgruppen von Maintainerr konnten nicht gelesen werden.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Der Regelkatalog von Maintainerr konnte nicht gelesen werden.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr enthält mehr Regelgruppen, als ein Import annimmt.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Die von Maintainerr gelieferten Sonarr- oder Radarr-Qualitätsprofile konnten nicht gelesen werden.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Diese Version der externen Anwendung wird nicht unterstützt; eine neuere Hauptversion ist erforderlich.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Ein Bibliotheks-Stammordner kann nicht als Titelordner beansprucht werden.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Der Ordner kann nicht mit einem Ordner verglichen werden, der einem anderen Titel gehört.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Ein Ordner, der einem anderen Titel gehört, kann nicht untersucht werden.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Der Titelordner kann nicht untersucht werden.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Der Titelordner kann nicht aufgelöst werden.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "Der Ordner gehört bereits einem anderen Titel.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "Der hinterlegte Ordner des Titels ist ein Bibliotheks-Stammordner, kein Titelordner. Korrigiere zuerst den Ordner des Titels.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "Der Ordner überschneidet sich mit einem Ordner, der einem anderen Titel gehört.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Ein Titelordner außerhalb der Stammordner seiner Bibliothek kann nicht beansprucht werden.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "Das Ziel der Wiederherstellung aus dem Papierkorb überschneidet sich mit dem Ordner eines anderen Titels; die Dateien im Papierkorb wurden behalten.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Der Wiederherstellungspfad liegt außerhalb des aktuellen Ordners des Titels. Kläre die Ordneränderung, bevor du wiederherstellst.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Diesem Titel gehört bereits ein anderer Ordner.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "Der Ordner des Titels hat sich beim Speichern geändert. Lade neu und versuche es erneut.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "Der Titelordner muss ein absoluter Pfad ohne Verweise auf übergeordnete Ordner sein.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Das Laufwerk oder Volume des Titelordners fehlt.",
  "error.missingDriveNamed":
    "Der Titelordner {{titleFolder}} ist nicht erreichbar: Laufwerk oder Volume {{missingDrive}} fehlt.",
  "error.weaverVersionUnsupportedNamed":
    "Torrents benötigen Weaver {{requiredVersion}} oder neuer; dieser Weaver meldet Version {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "Für eine am Ziel angelegte Verknüpfung ließ sich nicht nachweisen, dass sie auf die Quelle zeigt, und sie konnte nicht entfernt werden. Sie liegt daher noch unter {{leftBehindPath}}. Die Quelle wurde behalten; prüfe diesen Pfad, bevor du es erneut versuchst.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Ein Pfad für den Titelordner ist erforderlich.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Ein konfigurierter Medien-Stammordner ist leer.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Ein konfigurierter Medien-Stammordner ist kein Verzeichnis.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Ein konfigurierter Medien-Stammordner ist ein Symlink.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Ein konfigurierter Medien-Stammordner ist nicht verfügbar.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "Ein konfigurierter Medien-Stammordner ist nicht lesbar.",
  "error.reason.HTTP_API_EXPLORER_DISABLED":
    "Der API-Explorer ist deaktiviert.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Doppelter Zugriffsmodus für den API-Explorer.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Ungültiger Zugriffsmodus für den API-Explorer.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "Die Sitzung des API-Explorers hat sich geändert.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "Der API-Explorer erfordert eine Websitzung.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Ungültiger Authorization-Header.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "Das Sicherungspaket wurde nicht gefunden.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "Die Berechtigung zum Herunterladen der Sicherung ist ungültig.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Zum Herunterladen der Sicherung ist eine Berechtigung erforderlich.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "Ungültiger Dateiname der Sicherung.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "Die Metadaten der Sicherung wurden nicht gefunden.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Ein Download-Ticket für die Sicherung im Query-String wird nicht akzeptiert.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Ungültige Anfrage zum Herunterladen eines Releases.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "Die Vorgabe für den Standardadministrator hat sich während der Ersteinrichtung geändert.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "Ein API-Schlüssel mit dieser Lookup-ID wird nicht über die Umgebung verwaltet.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Die Anmeldesitzung wurde ungültig gemacht.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED":
    "Das Emby-Konto ist deaktiviert.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Der Emby-Administrator kann keine API-Schlüssel auflisten.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID": "Ungültige Emby-Avatar-ID.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "Die Emby-Basis-URL ist ungültig.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Die Emby-Basis-URL darf keine Pfadsegmente enthalten.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Die Emby-Basis-URL muss eine absolute HTTP(S)-URL ohne Zugangsdaten, Query-String oder Fragment sein.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Ungültige Emby-Connect-Zugangsdaten.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Das Emby-Connect-Konto hat keinen Zugriff auf den konfigurierten Server.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Die Anmeldung bei Emby Connect ist fehlgeschlagen.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Ungültige Emby-Zugangsdaten.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Der Emby-Zugangsnachweis ist ungültig.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "Die Emby-Endpunkt-URL ist ungültig.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Das Emby-Konto muss ein lokaler Administrator sein.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Die Identität des Emby-Servers passt nicht zur gespeicherten Verbindung.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "Die angegebene URL ist kein Emby-Server.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Der Emby-API-Schlüssel ist ungültig oder kann keine Benutzer auflisten.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Die Überprüfung des Emby-Benutzers ist fehlgeschlagen.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "Beim Beanspruchen muss die Identität des externen Kontos vorhanden sein.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Das externe Konto wurde nicht gefunden.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Das Jellyfin-Konto muss ein Administrator sein, um einen Scryer-API-Schlüssel zu erstellen.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Ungültige Jellyfin-Administrator-Zugangsdaten.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Das Jellyfin-Administrator-Token kann keine API-Schlüssel auflisten.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Der Jellyfin-API-Schlüssel ist nicht verfügbar.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "Die Jellyfin-API-Schlüssel-URL ist ungültig.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Der Jellyfin-API-Schlüssel ist ungültig oder darf keine Benutzer auflisten.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "Die Jellyfin-Authentifizierungs-URL ist ungültig.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "Die Jellyfin-Basis-URL ist ungültig.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Die Basis-URL der Jellyfin-Verbindung darf keinen Query-String und kein Fragment enthalten.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Ungültige Jellyfin-Zugangsdaten.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "Die angegebene URL hat sich nicht als Jellyfin-Server ausgewiesen.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "Die Jellyfin-Systeminfo-URL ist ungültig.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "Die Jellyfin-Benutzer-URL ist ungültig.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "Die Jellyfin-Benutzer-ID ist ungültig.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Der Jellyfin-API-Schlüssel ist ungültig oder kann keine Benutzer auflisten.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "Die Jellyfin-Benutzer-URL ist ungültig.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Die Überprüfung des Jellyfin-Benutzers ist fehlgeschlagen.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Die letzte verfügbare Anmeldemethode kann nicht entfernt werden.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "Die Anmeldebestätigung wurde nicht gefunden.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "Die Basis-URL des Medienservers ist ungültig.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "Das Aktualisieren des Medienservers erfordert einen API-Schlüssel.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "Der Katalogscan des Medienservers erfordert einen API-Schlüssel.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "Zum Lesen von Medienserver-Signalen ist eine Benutzer-ID des Anbieters nötig.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Der OAuth-Client ist deaktiviert oder nicht verfügbar.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "Die OAuth-Berechtigung wurde nicht gefunden.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "Die Sitzung zum Löschen des Passkeys ist nicht mehr aktuell.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "Die Sitzung zum Einrichten des Passkeys ist nicht mehr aktuell.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Eine Passwortänderung ist nicht mehr erforderlich.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Ungültiges Plex-Auth-Token.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Ein Plex-Auth-Token ist erforderlich.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Das Aktualisieren über Plex erfordert einen ausgewählten Server.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Der Plex-Katalogscan erfordert einen ausgewählten Server.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Das Plex-Konto hat keinen Zugriff auf den konfigurierten Server.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Das Plex-Token ist ungültig oder kann keine Benutzer auflisten.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "Die Sitzung zum Ersetzen der Wiederherstellungscodes ist nicht mehr aktuell.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "Die TOTP-Abfrage wurde nicht gefunden.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "Der TOTP-Zugangsnachweis wurde nicht gefunden.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "Die Sitzung zum Deaktivieren von TOTP ist nicht mehr aktuell.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "Die Sitzung zum Einrichten von TOTP ist nicht mehr aktuell.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "Der Benutzer wurde nicht gefunden.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "Die Oberflächeneinstellungen des Benutzers wurden nicht gefunden.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Die WebAuthn-Abfrage wurde nicht gefunden.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "Die WebAuthn-Anmeldedaten wurden nicht gefunden.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "Der aktive Importstream wurde nicht gefunden.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Bei der Archiverkennung wurde das Verzeichnis- oder Tiefenlimit überschritten.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Bei der Archiverkennung wurde das Eintragslimit überschritten.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Ein Archiveintrag verlässt das Entpackverzeichnis.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "Die Archive des Downloads werden entpackt; der Import wartet darauf.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "Der Entpackordner des Downloads enthält etwas, das Scryer nicht dafür angelegt hat; es bleibt unverändert. Leere ihn und wiederhole dann den Import.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "Ein früheres Entpacken der Archive des Downloads ist fehlgeschlagen; der nächste Versuch ist noch nicht fällig.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "Die Archive des Downloads konnten nicht entpackt werden; der Import versucht es später erneut.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Das Entpacken der Archive des Downloads hat zu lange gedauert; der Import versucht es später erneut.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "Die Archive des Downloads ließen sich bei keinem Versuch entpacken; wiederhole den Import, um es erneut zu versuchen.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "Das Entpacken der Archive des Downloads wurde zuvor blockiert; wiederhole den Import, um es erneut zu versuchen.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Heruntergeladen, aber die Datei war nicht besser als die bereits in der Bibliothek vorhandene. Auf allen Indexern gesperrt, damit sie nicht erneut heruntergeladen wird.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "Das Entpacken von Archiven erfordert ein aufgelöstes Importziel, bevor die Ausgabe bereitgestellt wird.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "Das Archiv enthält Archive, die mehr als 2 Ebenen tief verschachtelt sind.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "Das Archiv enthält mehr als 16 verschachtelte Archive.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "Das Archiv passt zu einem Titel, aber die entpackten Dateien konnten nicht ohne Kopieren an das Ziel des Titels verschoben werden.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "Das Ausgabeverzeichnis des Archivs liegt nicht im Bereitstellungsbereich.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "Das Archiv-Plugin unterstützt das Entpacken dieses Archivformats nicht.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "Eine Ausgabe im Manifest des Archiv-Plugins ist keine reguläre Datei.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "Das Manifest des Archiv-Plugins nennt für eine entpackte Datei eine andere Größe.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "Die Ausgabe des Archiv-Plugins enthält einen Symlink.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "Die Ausgabe des Archiv-Plugins enthält zu viele Verzeichnisse.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "Die Ausgabe des Archiv-Plugins enthält zu viele Einträge.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "Die Ausgabe des Archiv-Plugins enthält zu viele Dateien.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "Die Ausgabe des Archiv-Plugins überschreitet die Grenze von 2 TiB.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "Die Ausgabe des Archiv-Plugins ist keine reguläre Datei.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "Die Ausgabe des Archiv-Plugins ist zu groß.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "Das Archiv passt zu einem Titel, konnte aber nicht erneut am Ziel des Titels entpackt werden.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "Die Archivquelle liegt in ihrer eigenen Entpackausgabe.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Die Metadaten der Archivquelle verlassen ihr Quellverzeichnis.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Die Metadaten der Archivquelle überschreiten das Eintragslimit.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Die Metadaten der Archivquelle müssen eine reguläre Datei bezeichnen.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "Die Archivquelle ist kein reguläres Verzeichnis.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "Die Archivquelle darf kein Symlink sein.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "Das Bereitstellungs-Ausgabeverzeichnis des Archivs ist nicht leer.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Die Ergebnisse der Sonarr- oder Radarr-Importprüfung sind nicht mehr verfügbar. Starte die Prüfung erneut.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "Der Import hat sich geändert, während die Wiederholung angefordert wurde; aktualisiere seinen Verlauf.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "Die erfasste Bereinigung hat keine gültige Routing-Zuordnung.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "Der Bereinigungsverweis wird wiederverwendet oder die Identität ist mehrdeutig.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "Der erfasste Bereinigungszustand ist ungültig.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "Der Ausgabe-Stammordner des Download-Clients wird nicht gelöscht.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "Die Nutzlast des Download-Clients wird nicht gelöscht, da sie sich mit einem konfigurierten Bibliotheks-Stammordner überschneidet.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "Der Client meldet keinen abgeschlossenen Download; eine Importwiederholung kann keinen fehlgeschlagenen oder laufenden Download neu starten.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "Die Job-ID des Clients gehört jetzt zu einem anderen Download; verwende den manuellen Import für die behaltenen Dateien.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "Der vom Client gemeldete Untertitel ist keine reguläre Datei.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "Der vom Client gemeldete Untertitel ist ein Reparse-Point.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "Der Client hat eine andere Download-Identität geliefert; aktualisiere und versuche es erneut.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "Der abgeschlossene Download wurde noch nicht erfasst; gib ihn erneut frei, sobald das geschehen ist.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "Die abgeschlossene Quelle hat keine vertrauenswürdige Download-Identität; verwende den manuellen Import.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "Die Kopie wurde am Ziel behalten, weil die Quelle die Datei nicht mehr enthält.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Es ließ sich nicht feststellen, ob das vorhandene Ziel die Quelldatei selbst ist. Es wurde nichts entfernt. Wird ein behaltener Pfad angezeigt, liegt die Quelle dort statt unter ihrem eigenen Namen.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "Das vorhandene Ziel ist die Quelldatei selbst; das Entfernen der Quelle würde die einzige Kopie entfernen. Es wurde nichts entfernt.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "Am Ziel liegt bereits eine Datei, die nicht von diesem Import stammt. Dort wurde nichts ersetzt.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Die Ziele eines Disc-Imports müssen genau seinen ausdrücklichen Folgenzuordnungen entsprechen.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "Die Disc-Auswahl darf kein separates Folgen- oder Serienfilm-Ziel enthalten.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Ungültige Disc-Auswahl oder Zuordnungslimit überschritten.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Disc-Titel erfordern eindeutige, ausdrückliche Zuordnungen zu je einer Folge.",
  "error.reason.IMPORT_DISK_FULL":
    "Es ist nicht genug Speicherplatz vorhanden, um die Datei zu importieren.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Dieser Download wird bereits importiert.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "Der Download ist bereits abgeschlossen; aktualisiere seinen Verlauf.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Dieser Download wartet auf den Abgleich einer Importwiederholung.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "Der Download ist beschäftigt oder der Import hat sich geändert; aktualisiere und versuche es erneut.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Der abgeschlossene Download des Download-Clients ist für die Bereinigung der Nutzlast nicht verfügbar.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "Die Konfiguration des Download-Clients passt nicht mehr zu dieser Quelle; verwende den manuellen Import.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "Der Download-Client wurde nicht gefunden.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "Die Pfadzuordnung des Download-Clients hat einen unbrauchbaren lokalen Stammordner.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "Der Prüfpunkt für die Bereinigung der Download-Client-Nutzlast ist kein Verzeichnis.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "Die Bereinigung der Download-Client-Nutzlast erfordert eine konfigurierte Client-ID.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "Der Nutzlastpfad des Download-Clients muss absolut sein.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "Der Nutzlastpfad des Download-Clients ist weder Datei noch Verzeichnis noch Symlink.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "Der Nutzlastpfad des Download-Clients liegt außerhalb seines Ausgabe-Stammordners.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "Der Nutzlastpfad des Download-Clients führt über einen Symlink.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "Der Download ist fehlgeschlagen; wiederhole den Download vor dem Import.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "Der Download enthält mehr als 256 Archivsätze.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Dieser Download hat noch keine stabile Identität; seine Quellen bleiben zurückgehalten.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "Ein Import dieses Downloads hat keinen Titel, für den seine Freigabe autorisiert werden kann.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "Das Nutzlastverzeichnis des Downloads ist kein echtes Verzeichnis mehr.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "Das Nutzlastverzeichnis des Downloads hat zu viele Einträge, um es sicher zu erfassen.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Ein Eintrag im Nutzlastverzeichnis des Downloads ist kein sicherer relativer Pfad.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "Der aktuelle Download-Status des Clients ließ sich nicht ermitteln; versuche es erneut, wenn sein Verlauf verfügbar ist.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Dieser Download wird noch importiert; gib seine Quellen frei, sobald das abgeschlossen ist.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "Du hast auf keine Bibliothek Zugriff.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED":
    "Die Folge konnte nicht geladen werden.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "Die Folge wurde nicht gefunden.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Serien-Discs erfordern Zuordnungen der Wiedergabetitel; Film-Discs können keine Folgen zuordnen.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "Die Einrichtung des externen Imports führt denselben Eintrag mehrfach auf.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "Doppelte instanceId in der Einrichtung des externen Imports.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "Ein Geheimnisentwurf in der Einrichtung des externen Imports darf nicht leer sein; verwirf stattdessen den Entwurf.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Ein Geheimnis in der Einrichtung des externen Imports ist zu lang.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Ein Geheimnis in der Einrichtung des externen Imports darf nicht leer sein.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "Die Einrichtung des externen Imports unterstützt höchstens 500 Überschreibungen je Art.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "Die Einrichtung des externen Imports unterstützt höchstens 25 Instanz-API-Schlüssel.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "Der Arbeitsbereich mit dem entpackten Archiv ist nicht zugänglich.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "Die Quelldatei wurde nicht gefunden.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "Die Dateinutzlast hat sich seit dem Import geändert; Quelle und Client-Eintrag werden behalten.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "Die Bereinigung der Dateinutzlast erfordert eine dauerhafte Job-Zuordnung.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "Die Zugehörigkeit der Dateinutzlast ist nicht bestätigt; Quelle und Client-Eintrag werden behalten.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "Der Grab, aus dem dieser Download stammt, konnte nicht aufgelöst werden; gib ihn erneut frei, sobald das möglich ist.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "Das importierte Video hat keinen Dateinamensstamm.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "Das importierte Video hat kein übergeordnetes Verzeichnis.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Nicht genug Speicherkontingent für Szene-Untertitel; der Arbeitsbereich wurde behalten.",
  "error.reason.IMPORT_IO_FAILED": "Der Dateisystemvorgang ist fehlgeschlagen.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "Du hast keinen Zugriff auf diese Bibliothek.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "Die Kandidaten-IDs des manuellen Imports müssen eindeutig sein.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "Eine Kandidaten-ID für den manuellen Import ist erforderlich.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "Mindestens ein Kandidat für den manuellen Import ist erforderlich.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Eine Ziel-Folge des manuellen Imports gehört nicht zu diesem Titel.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "Die Ziel-Folge des manuellen Imports ist nicht verfügbar.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "Die Datei für den manuellen Import muss einen Dateinamen haben.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Die Datei für den manuellen Import liegt außerhalb des vertrauenswürdigen Quell-Stammordners.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Der Dateipfad für den manuellen Import liegt außerhalb des vertrauenswürdigen Quell-Stammordners.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Die Datei für den manuellen Import ist nicht zugänglich.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Eine manuelle Importzuordnung kann auf eine Episode oder einen verknüpften Film zeigen, nicht auf beides.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Eine manuelle Importzuordnung muss auf eine Episode oder einen verknüpften Film zeigen.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Der Pfad für den manuellen Import ist nicht zugänglich.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "Der Auslöser der manuellen Importanfrage existiert nicht mehr.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "Der manuellen Importanfrage fehlt ein Auslöser.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Ein Serienfilm-Ziel des manuellen Imports gehört nicht zu diesem Titel.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "Das Serienfilm-Ziel des manuellen Imports ist nicht verfügbar.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "Die Quelle des manuellen Imports hat eine widersprüchliche kanonische Download-Identität.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "Die Quelle des manuellen Imports ist keine Datei.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "Der Quell-Stammordner des manuellen Imports ist weder Datei noch Verzeichnis.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "Ein Quell-Stammordner für den manuellen Import ist erforderlich.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "Der Quell-Stammordner des manuellen Imports ist nicht zugänglich.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Der Titel des manuellen Imports passt nicht zur Scryer-Übermittlung, die diesen Download geholt hat.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "Der manuell gewählte Titel ist nicht der Titel, für den dieser Download übermittelt wurde.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Eine zugeordnete Disc-Folge gehört nicht mehr zum Importtitel.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Die Mediendatei hat sich geändert, bevor die Importmetadaten veröffentlicht wurden.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND":
    "Die Mediendatei wurde nicht gefunden.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Diese Datei kann nicht sicher aktualisiert werden, weil kein konfigurierter Medien-Stammordner aufgelöst werden konnte.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Mehrere Szene-Untertitel zeigen auf dasselbe Ziel; die Quellen wurden behalten.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Ein neuerer Importversuch ist für diesen Download zuständig; aktualisiere seinen Verlauf.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Dieser Import hält seine Quellen nicht zurück.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Es gibt keinen abgeschlossenen Importversuch, der wiederholt werden kann; verwende den manuellen Import.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "Die Bereinigungsidentität in NZBGet hat sich geändert.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "Das Entfernen aus dem NZBGet-Verlauf würde behaltene oder nicht überprüfte Daten löschen.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "Das übergeordnete Verzeichnis für das native Löschen in NZBGet ist nicht verfügbar.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "Der Pfad für das native Löschen in NZBGet ist nicht bestätigt.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Die NZBGet-Aufräumdaten für diesen Download sind nicht mehr verfügbar.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Das Upgrade wird verweigert, weil die alte Datei außerhalb der aktuellen Medien-Stammordner liegt. Lass den alten Stammordner konfiguriert, bis vorhandene Dateien verschoben, ersetzt oder gelöscht sind.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "Die Zugehörigkeit des Nutzlastverzeichnisses ist nicht bestätigt; ein gemeinsam genutztes Verzeichnis wird nicht gelöscht.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "Die Nutzlast überschneidet sich mit einem Papierkorb-Stammordner.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "Der Nutzlastpfad des Download-Clients darf kein Dateisystem-Stamm sein und keine Verweise auf übergeordnete Ordner enthalten.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "Das Dateisystem hat den Zugriff für den Import verweigert.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Die Ergebnisse der Prowlarr-Importprüfung sind nicht mehr verfügbar. Starte die Prüfung erneut.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "Der Importeintrag widerspricht der Identität seiner abgeschlossenen Quelle; verwende den manuellen Import.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Das Upgrade wird verweigert, weil für den Stammordner der alten Datei keine Papierkorb-Einstellungen aufgelöst werden konnten.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Die alte Datei wird beim Upgrade nicht ersetzt, weil sie keine reguläre Datei ist.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Das Freigeben dieser Quellen gibt auch einen Import für einen Titel frei, für den du keine Importe klären darfst.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "Der Import wurde nicht gefunden.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Diese Importwiederholung läuft bereits oder wartet auf den Abgleich.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "Der Importeintrag für die Wiederholung wurde nicht gefunden.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Automatische Importwiederholungen wurden eingestellt: Wiederholte Versuche brachten keinen Fortschritt. Wiederhole den Import, sobald die Ursache behoben ist.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Die gespeicherte Disc-Auswahl hat sich geändert, bevor die Importmetadaten veröffentlicht wurden.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Die Gesamtgrößengrenze für Szene-Untertitel wurde überschritten; der Arbeitsbereich wurde behalten.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "Der Zustellkontext für Szene-Untertitel ist nicht verfügbar.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "Das Ziel des Szene-Untertitels existiert bereits mit anderem Inhalt; die Quelle wurde behalten.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Das Eintragslimit für das Verzeichnis der Szene-Untertitel wurde überschritten.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Das Verschachtelungslimit für das Verzeichnis der Szene-Untertitel wurde überschritten.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Die Höchstzahl an Szene-Untertiteldateien wurde überschritten; der Arbeitsbereich wurde behalten.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Das Handle des Szene-Untertitels liegt außerhalb seines eigenen Arbeitsbereichs oder ist ein Reparse-Point.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Der Handle-Pfad des Szene-Untertitels ist kein gültiges UTF-16.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Der Szene-Untertitel liegt außerhalb seines eigenen Arbeitsbereichs.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Der Szene-Untertitel ist keine reguläre Datei begrenzter Größe.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Der Szene-Untertitel ist keine reguläre Datei.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Ungültiger Pfadbestandteil des Szene-Untertitels.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Der Pfad des Szene-Untertitels enthält einen Symlink.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Ungültiger Pfad des Szene-Untertitels.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Der Pfad des Szene-Untertitels hat keinen Dateinamen.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Die Größengrenze für Szene-Untertitel wurde überschritten.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "Das Bereitstellen von Szene-Untertiteln erfordert einen eigenen Archiv-Arbeitsbereich.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "Der Bereitstellungsbereich für Szene-Untertitel ist nicht verfügbar.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "Die Identität des Arbeitsbereichs für Szene-Untertitel hat sich geändert.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Geplante Skripte benötigen einen Zeitplan.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Das Skript wurde nicht gefunden.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "Der Auslöser eines Skripts kann nach dem Erstellen nicht geändert werden.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED":
    "Der Quelldownload ist fehlgeschlagen.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "Die Quelle des manuellen Imports ist nicht verfügbar.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Nur fehlgeschlagene oder übersprungene Importe können wiederholt werden.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Die alte Datei wird beim Upgrade nicht ersetzt, weil sie ein Symlink ist.",
  "error.reason.IMPORT_UNAVAILABLE":
    "Der Import kann nicht mehr abgebrochen werden.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Unsicherer Pfad eines Archiveintrags.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Die vorhandene Datei wurde behalten, weil die Vorbereitung ihres Ersatzes fehlgeschlagen ist.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Das Upgrade wird verweigert, weil der Papierkorbpfad unsicher ist.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "Du hast keine Berechtigung für diese Aktion.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "Der API-Schlüssel scheint ein maskierter Platzhalter zu sein – gib den echten Schlüssel ein.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Weise einen Indexer zu, um HTTP/3 CONNECT über dessen Ziel zu testen.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "Die Basis-URL darf keine eingebetteten Zugangsdaten enthalten.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "Die Basis-URL muss einen Host enthalten.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "Die Basis-URL muss http oder https verwenden.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Challenge-Solver-Proxys akzeptieren weder Benutzername noch Passwort.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED":
    "Eine Client-ID ist erforderlich.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "Der Client-Name darf nicht leer sein.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED":
    "Ein Client-Typ ist erforderlich.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Dieser Download wird bereits verarbeitet.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "Der Download ist bereits geklärt; es gibt nichts zu ignorieren.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Die Konfiguration des Download-Clients ist ungültig.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Die Download-Client-Konfiguration wurde nicht gefunden.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "Der Download-Client unterstützt nicht alle Protokollfamilien, die der Indexer benötigt.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Dieser Download-Client unterstützt keine Passwortwiederholungen.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Mindestens ein Download-Client-Feld muss angegeben werden.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Eine Element-ID des Download-Clients ist erforderlich.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "Ein Name für den Download-Client ist erforderlich.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Dieser Download-Client-Typ wird nicht unterstützt.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Dieser Download kann gerade nicht von Hand importiert werden.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Die Download-Übermittlung wurde nicht gefunden.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "Der Download ist für den manuellen Import nicht mehr verfügbar.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Aktiviere diesen Proxy, bevor du seine ausgehende Route testest.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Ein Pflichtfeld ist leer.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Zurückgehaltene Quellen konnten nicht abgeschlossen werden.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "Der HTTP/3-CONNECT-Endpunkt muss https://host[:port] ohne Pfad, Query-String oder Fragment sein.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT erfordert einen https-Endpunkt.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "Die Basis-URL des HTTP-Proxys muss http oder https verwenden.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "Eine Indexer-Konfigurations-ID ist erforderlich.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "Die Indexer-Konfiguration ist ungültig.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Die Indexer-Einstellungen müssen ein JSON-Objekt sein.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "Die Indexer-Konfiguration wurde nicht gefunden.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "Der Verbindungstest des Indexers hat kein gültiges Newznab-Caps-Dokument geliefert.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Der Verbindungstest des Indexers ist fehlgeschlagen.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Der Verbindungstest des Download-Clients ist fehlgeschlagen.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "Der Indexer war nicht erreichbar.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "Eine Verbindungs-URL für den Indexer ist erforderlich.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Dieser Indexer unterstützt keine Torrents, daher kann ihm kein Seeding-Profil zugewiesen werden.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Mindestens ein Indexer-Feld muss angegeben werden.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED":
    "Eine Indexer-ID ist erforderlich.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "Der Indexer-Name darf nicht leer sein.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Das Indexer-Plugin deklariert mehr als ein Feld für die Verbindungs-URL.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "Der Indexer-Anbieter gibt keine unterstützte Protokollfamilie an.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Dieser Indexer-Anbietertyp wird nicht unterstützt.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "Der Indexer-Anbieter ist nicht verfügbar.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "Der Indexer hat die Anfrage abgelehnt.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Die Indexer-Einstellungen haben sich während der Prüfung geändert. Lade neu und teste erneut.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "Du hast keinen Zugriff auf diese Bibliothek.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Verwaltete untergeordnete Indexer können nicht direkt synchronisiert werden.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Verwaltete untergeordnete Indexer werden über die Synchronisierung ihres übergeordneten Eintrags gesteuert.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Verwaltete untergeordnete Indexer werden über die Synchronisierung ihres übergeordneten Eintrags gesteuert und können nicht direkt bearbeitet werden.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "Ein verwalteter untergeordneter Indexer benötigt einen Kind-Schlüssel.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "Ein verwalteter untergeordneter Indexer benötigt einen übergeordneten Eintrag.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "Der Plan der verwalteten untergeordneten Einträge führt denselben Kind-Schlüssel mehrfach auf.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Jeder verwaltete untergeordnete Indexer-Eintrag braucht einen Kindschlüssel.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Ein verwalteter untergeordneter Eintrag benötigt einen Namen.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Ein verwalteter untergeordneter Eintrag benötigt einen Anbietertyp.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "Das Routing verwalteter untergeordneter Einträge führt denselben Bereich mehrfach auf.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Ein Routing-Bereich eines verwalteten untergeordneten Eintrags wird nicht unterstützt.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Verwaltete Indexer können keinen Proxy verwenden; die verwaltende Anwendung übernimmt das Lösen von Challenges.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "Der Kandidat für den manuellen Import ist nicht verfügbar.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Die Dateien für den manuellen Import sind nicht mehr verfügbar.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "Die Auswahl für den manuellen Import hat sich geändert; öffne den Importdialog erneut.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "Der Titel der Auswahl für den manuellen Import ist nicht verfügbar.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "Die Auswahl für den manuellen Import ist nicht verfügbar; öffne den Importdialog erneut.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Der Titel des manuellen Imports passt nicht zur Scryer-Übermittlung, die diesen Download geholt hat.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Ein zugeordneter Download-Client existiert nicht mehr.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Die maximalen Abfragen pro Minute müssen mindestens 1 betragen oder leer sein, um kein Budget festzulegen.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Die maximalen Abfragen pro Minute werden für jeden verwalteten Indexer festgelegt, nicht für den Indexer, der sie synchronisiert.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "Das lokal konfigurierte monatliche Anfragelimit dieses Indexers ist erreicht.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "Das lokal konfigurierte monatliche Grab-Limit dieses Indexers ist erreicht.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Die monatliche Indexer-Nutzung konnte nicht zuverlässig geprüft werden; die Anfrage wurde abgelehnt.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Monatliche Anfrage- und Grab-Limits müssen positive ganze Zahlen sein oder leer, um keine Grenze festzulegen.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "Die Mindestzahl an Seedern darf nicht negativ sein.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "Ein DNS-Eintrag ist keine DNS-Serveradresse; die Zeile `DNS` nimmt IP-Adressen auf.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "Für diesen Anbietertyp ist kein Indexer-Verwaltungsclient verfügbar.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "Für diesen Anbietertyp ist kein Indexer-Anbieter verfügbar.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Nur SSH-Tunnel nehmen eine Passphrase für den privaten Schlüssel an.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Nur SSH-Tunnel-Proxys pinnen einen Host-Schlüssel.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Nur Tunnel nehmen einen privaten Schlüssel an.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Eine Passwortwiederholung erfordert einen eindeutigen Download-Client.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "Das Plugin hat ungültige Konfigurationsfelder geliefert.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "Der private Schlüssel muss ein PEM-Block sein, der mit -----BEGIN beginnt und mit ----- endet.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Dieser Anbietertyp unterstützt keine Synchronisierung verwalteter untergeordneter Einträge.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Der Anbietertyp darf nicht leer sein.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr-Indexer können keine Challenge-Solver verwenden; Prowlarr übernimmt die Behandlung von Challenges.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Prowlarr-Verwaltungseinträgen kann kein Seeding-Profil zugewiesen werden.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Prowlarr-Verwaltungseinträge können keinem Download-Client zugeordnet werden.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Proxys dieses Typs verwenden kein Challenge-Solver-Protokoll.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "Die Basis-URL des Proxys muss einen Host enthalten.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "Die Basis-URL des Proxys ist ungültig. Gib eine vollständige URL mit unterstütztem Schema, Host und Port ein.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "Eine Basis-URL für den Proxy ist erforderlich.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "Die Proxy-Konfiguration wurde nicht gefunden.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "Der Proxy ist aktivierten Download-Clients zugewiesen.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "Der Proxy ist aktivierten Indexern zugewiesen.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "Die Proxy-Konfiguration ist einem oder mehreren Download-Clients zugewiesen.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "Die Proxy-Konfiguration ist einem oder mehreren Indexern zugewiesen.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "Eine Proxy-Konfigurations-ID ist erforderlich.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "Die Proxy-Konfiguration wurde nicht gefunden.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "Die Proxy-Zugangsdaten sind ungültig.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Der Proxy ist für diesen Download-Client deaktiviert.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "Der Proxy ist für diesen Indexer deaktiviert.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Mindestens ein Proxy-Feld muss angegeben werden.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED":
    "Ein Proxy-Name ist erforderlich.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Ein Proxy-Passwort erfordert einen Benutzernamen.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Das Proxy-Timeout muss zwischen 1 und 120 Sekunden liegen.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "Die Basis-URL des Proxys darf keine Zugangsdaten enthalten; verwende die Felder für Benutzername und Passwort.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Remote-DNS gilt nur für SOCKS-Proxys.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Mindestens ein Feld des Seeding-Profils muss angegeben werden.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "Eine Seeding-Profil-ID ist erforderlich.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Das Seeding-Profil wurde nicht gefunden.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "Das Seeding-Profil ist noch einem Indexer oder Download-Client zugewiesen.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4-Proxys übertragen keine Zugangsdaten; verwende SOCKS5 für einen Proxy mit Anmeldung.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "Die Basis-URL eines SOCKS4-Proxys muss socks4 oder socks4a verwenden.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Die Schemata socks5h:// und socks4a:// lösen Namen am Proxy auf. Nutze socks5:// oder socks4://, um sie lokal aufzulösen.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "Die Basis-URL eines SOCKS5-Proxys muss socks5 oder socks5h verwenden.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "Der private SSH-Schlüssel konnte nicht gelesen werden.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH-Tunnel akzeptieren keine Passwörter; verwende einen privaten Ed25519-Schlüssel.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH-Tunnel erfordern einen privaten Ed25519-Schlüssel.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH-Tunnel erfordern einen Benutzernamen.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "Die Basis-URL eines SSH-Tunnels muss ssh verwenden.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Das gespeicherte Proxy-Protokoll passt nicht zu seinem Anbieter.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "Die Test-URL muss HTTP oder HTTPS verwenden und darf keine Zugangsdaten enthalten.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Dieser verfolgte Download wird gerade verarbeitet.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "Der verfolgte Download wurde nicht gefunden.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Nur ein Download, dessen Import blockiert oder fehlgeschlagen ist, kann ignoriert werden.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "Die Tunnel-MTU liegt außerhalb des zulässigen Bereichs.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "Die WireGuard-Schnittstellenadresse ist ungültig.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard-Tunnel benötigen mindestens eine Schnittstellenadresse; kopiere die Zeile `Address` aus der WireGuard-Konfiguration (zum Beispiel `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "Die WireGuard-Basis-URL muss wireguard verwenden.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Nur WireGuard-Tunnel nehmen einen öffentlichen Schlüssel der Gegenstelle, einen Preshared Key, Tunneladressen, DNS-Server, MTU oder Keepalive an.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "Die WireGuard-Schlüssel sind ungültig.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard-Tunnel authentifizieren sich mit Schlüsseln, nicht mit Benutzername oder Passwort.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard-Tunnel haben keinen Host-Schlüssel, der zurückgesetzt werden könnte.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard-Tunnel benötigen den öffentlichen Schlüssel der Gegenstelle aus dem Abschnitt `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard-Tunnel benötigen einen privaten Schlüssel; WireGuard-Schlüssel sind 32 Bytes Base64, genau so, wie `wg genkey` sie ausgibt (44 Zeichen, die auf `=` enden).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Release-Grab-Jobs müssen über die Grab-Mutation gestartet werden.",
  "error.reason.JOB_TASK_FAILED":
    "Die angeforderte Hintergrundaufgabe ist fehlgeschlagen.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Beschaffungssuchjobs müssen über die Beschaffungssuche-Mutation gestartet werden.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "Du hast keine Berechtigung für diese Aktion.",
  "error.reason.JOB_ALREADY_RUNNING": "Dieser Job läuft bereits.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Anwendungsupdate-Jobs müssen über die Anwendungsupdate-Mutation gestartet werden.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "Die Artwork-Kodierung wird beendet.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "Die Bibliotheksaktualisierung im Hintergrund ist vorübergehend deaktiviert.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "Der benutzerdefinierte Joblauf nennt kein Skript.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "Ein benutzerdefinierter Joblauf benötigt die ID des auszuführenden geplanten Skripts.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "Inkrementelles Entdecken erfordert eine aktive Generation.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "Inkrementelles Entdecken erfordert einen vorherigen Fingerabdruck.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "Der Papierkorb wird bereits geleert.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Das Nachtragen vollständiger Hashes wird beendet.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "Du hast keinen Zugriff auf diese Bibliothek.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Jobs zum Löschen einer Bibliothek werden durch das Löschen der Bibliothek gestartet.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Speicherortvorgänge müssen über die Speicherortvorgang-Mutation gestartet werden.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Jobs zum Löschen von Mediendateien müssen über die Mediendatei-Löschmutation gestartet werden.",
  "error.reason.JOB_NO_LIBRARIES": "Für diesen Job gibt es keine Bibliotheken.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Dieser Job kann nur nach seinem konfigurierten Zeitplan laufen.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Dieser Papierkorbeintrag wird nicht wiederhergestellt, weil sein ursprünglicher Pfad außerhalb der Bibliotheks-Stammordner liegt.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Papierkorb-Stapel dürfen dasselbe Element nicht mehrfach enthalten.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Papierkorb-Stapel sind auf 250 Elemente begrenzt.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Wähle mindestens ein Element im Papierkorb aus.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND":
    "Der Papierkorbeintrag wurde nicht gefunden.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "Für diesen Papierkorbeintrag läuft bereits ein Vorgang.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Jobs zum endgültigen Löschen aus dem Papierkorb müssen über die Papierkorb-Mutation gestartet werden.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "Für diesen Papierkorbeintrag läuft bereits eine Wiederherstellung.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Für eines der ausgewählten Ziele läuft bereits eine Wiederherstellung aus dem Papierkorb.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Wiederherstellungsjobs aus dem Papierkorb müssen über die Wiederherstellungs-Mutation gestartet werden.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "Die Vorschau der Wiederherstellung ist veraltet; prüfe die Konfliktauswahl erneut.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Das Wiederherstellungsziel wird nicht ersetzt, weil es keine reguläre Datei ist.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Die Datei wird nicht ersetzt, weil der Papierkorb nicht verfügbar ist.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "Das Wiederherstellungsziel hat sich nach der Bestätigung geändert; erstelle eine neue Vorschau und versuche dieses Element erneut.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Dieses geplante Skript läuft bereits.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Dieses geplante Skript ist deaktiviert.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Dieses geplante Skript existiert nicht mehr.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Das Skript wurde nicht gefunden.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Dieses Skript ist kein geplantes Skript.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Ausgewählte Papierkorbeinträge dürfen nicht dasselbe Wiederherstellungsziel haben.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Wähle Dateien, Staffeln oder Titel aus, um die Bewertungen zu aktualisieren.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Das Wiederherstellungsziel wird nicht ersetzt, weil es ein Symlink ist.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Jobs zum Löschen von Titeln müssen über die Titel-Löschmutation gestartet werden.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Jobs zum Umbenennen von Titeln müssen über die Umbenennungs-Mutation gestartet werden.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "Du hast keine Berechtigung, den Papierkorb anzuzeigen.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Das Tiefenlimit der automatischen Titelerkennung wurde erreicht.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "Die Stapelgröße muss positiv sein.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "Die Sammlung gehört nicht zu diesem Titel.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Ein konfigurierter Stammordner ist ungültig.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Standardbibliotheken können nicht gelöscht werden.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Für diesen Medientyp gibt es keine Standardbibliothek.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Wähle eine Standardüberwachung, die diese Bibliothek unterstützt.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Beim Löschen einer einzelnen Datei wird kein Verzeichnis gelöscht.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Dieser Pfad wird nicht gelöscht, weil er außerhalb der konfigurierten Stammordner liegt.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Dieser Pfad wird nicht gelöscht, weil er kein übergeordnetes Verzeichnis hat.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Diese Bibliothek wird bereits gelöscht.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "Der Zielordner enthält eine eigenständige oder ungeklärte Titelgrenze.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Diese Datei wird nicht aus dem Papierkorb wiederhergestellt, weil ihr Ziel belegt ist.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Ungültige optionale Gruppe im Folgenordner.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Ungültiges Muster für den Folgenordner.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "Mindestens eine Folgen-ID ist erforderlich.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Mindestens eine Folge muss ausgewählt sein.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "Der externe Untertitel wurde nicht gefunden.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Die ausstehende Importdatei konnte nicht dem ausgewählten Film zugeordnet werden.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Die ausstehende Importdatei konnte nicht den ausgewählten Folgen zugeordnet werden.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "Der Zielordner enthält bereits andere Titelordner; er ist ein Ordnungsordner, kein Titelordner.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Ordner mit Zugehörigkeitskonflikten können nicht zugeordnet oder übernommen werden.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "Für den verknüpften Ordner muss die Zugehörigkeit vor dem Scan ausdrücklich geklärt werden.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Die Datei für das Lebenszyklus-Löschen hat sich geändert; eine Neubewertung ist erforderlich.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "Der Fingerabdruck für das Lebenszyklus-Löschen hat sich geändert.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Die Ziele des Lebenszyklus-Löschens haben sich geändert; eine Neubewertung ist erforderlich.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND":
    "Die Mediendatei wurde nicht gefunden.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "Die Medienidentität widerspricht dem vorgeschlagenen Titelordner.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Diese Datei wird weder gelöscht noch wiederhergestellt, weil keine konfigurierten Medien-Stammordner verfügbar sind.",
  "error.reason.LIBRARY_NAME_REQUIRED": "Ein Bibliotheksname ist erforderlich.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Für ein sicheres Löschen sind keine konfigurierten Stammordner verfügbar.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Dieser Titel hat Dateien, daher ändert sich seine Bibliotheksnummerierung nur zusammen mit der Umbenennung, die sie verschiebt.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Dieser ausstehende Import wartet nicht auf eine Wahl der Bibliotheksnummerierung.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Einige Dateien können nicht auf die neue Nummerierung umgestellt werden, daher wurde sie nicht geändert.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "Das Episodenlayout für diese Nummerierung konnte nicht gespeichert werden, daher wurden Nummerierung und Dateien unverändert gelassen.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "Die Nummerierung wurde geändert, aber ihr Episodenlayout konnte nicht gespeichert und die vorherige Nummerierung nicht wiederhergestellt werden. Es wurden keine Dateien verschoben.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Eine oder mehrere ausgewählte Folgen gehören nicht zum Zieltitel.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Nur von einem Anbieter heruntergeladene Untertitel können gesperrt werden.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "Der zugehörige Ordner ist nicht verfügbar.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "Der Pfad darf seinen Stammordner nicht verlassen.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "Der Pfad oder die Benennungsvorlage enthält einen ungültigen Pfadbestandteil; verwende nur relative, nicht leere Bestandteile außer . und ..",
  "error.reason.LIBRARY_PATH_INVALID": "Der Pfad muss absolut sein.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY":
    "Der Bibliothekspfad ist kein Verzeichnis.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Dieser Pfad wird weder gelöscht noch wiederhergestellt, weil er außerhalb der konfigurierten Medien-Stammordner liegt.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Dieser ausstehende Import wird bereits geklärt.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "Das Verzeichnis des ausstehenden Imports enthält keine Dateien zum Zuordnen.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "Der ausstehende Import hat keinen bekannten Titel.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Die Datei des ausstehenden Imports ist nicht verfügbar.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "Eine ID für den ausstehenden Import ist erforderlich.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Zu viele ausstehende Importe, um sie auf einmal zu ignorieren.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "Der ausstehende Import wurde nicht gefunden.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Der Pfad des ausstehenden Imports ist ein Ordner, keine Datei, und kann daher keinen Folgen zugeordnet werden. Seine veraltete Titelverknüpfung wurde entfernt; lade die ausstehenden Importe neu und ordne den Ordner erneut einem Titel zu.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Der Pfad des ausstehenden Imports fehlt oder ist ungültig.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Der Pfad des ausstehenden Imports ist keine Datei.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Der Pfad des ausstehenden Imports ist weder Datei noch Verzeichnis.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "Der Pfad des ausstehenden Imports hat keinen übergeordneten Ordner.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Der Pfad des ausstehenden Imports ist nicht verfügbar.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "Der ausstehende Import erfordert eine ausdrückliche Zuordnung zu Folgen.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "Der erfasste Medienpfad hat keinen Ordner.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Der erfasste Medienpfad liegt außerhalb des Ordners seines Titels.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Der erfasste Untertitelpfad liegt außerhalb des Ordners seines Titels.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Diese Datei wird nicht in den Papierkorb verschoben, weil der Papierkorbpfad unsicher ist.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "Die ID des Papierkorbeintrags ist keine gültige ID.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Diese Datei wird weder gelöscht noch wiederhergestellt, weil sie keine reguläre Datei ist.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Umbenennen ist für diesen Medientyp ausgeschaltet.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Für diesen Titel läuft bereits eine Umbenennung.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "Die ausgewählten Titelordner überschneiden sich.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "Der vorgeschlagene Umbenennungspfad liegt außerhalb seines Bibliotheks-Stammordners.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Die Dateien haben sich nach der Vorschau der Umbenennung geändert. Zeige die Vorschau erneut an.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "Die angeforderte Facette passt nicht zur Facette des Titels.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND":
    "Die Bibliothek wurde nicht gefunden.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "Für diesen Medientyp sind keine Bibliotheks-Stammordner konfiguriert.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Dieser Bibliotheks-Stammordner wird bereits von einer anderen Bibliothek verwendet.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Dieser Bibliotheks-Stammordner kann nicht verwendet werden.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Bibliotheks-Stammordner müssen innerhalb einer Bibliothek eindeutig sein.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "Derselbe Stammordner ist zweimal aufgeführt. Behalte für jeden Stammordner nur einen Eintrag.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "Die zum Entfernen bestätigten Stammordner passen nicht mehr zum Speichern. Lade die Bibliothek neu und versuche es erneut.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Dieses Speichern würde nicht bestätigte Stammordner entfernen. Lade die Bibliothek neu und prüfe die Stammordner vor dem Speichern.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Dieser Ordner ist bereits ein Stammordner dieser Bibliothek. Behalte den vorhandenen Stammordner, statt ihn erneut hinzuzufügen.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Bibliotheken benötigen mindestens einen Stammordner.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Ein Titel unter einem zu entfernenden Stammordner wird gerade verschoben oder gelöscht. Versuche es erneut, wenn das abgeschlossen ist.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "Ein Bibliotheksscan läuft bereits.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "Die Bibliotheksscan-Sitzung kann nicht abgebrochen werden.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "Der Ordner ist keine gültige Titelgrenze für den Scan.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "Die Bibliotheksscan-Sitzung wurde nicht gefunden.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "Für diese Facette wird kein Bibliotheksscan unterstützt.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "Bereichsbezogenes Löschen per Richtlinie kann keine Verzeichnisse entfernen.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "Der ausgewählte Ordner ist ein Ordnungsordner oder enthält gemischte Titel; wähle den Titelordner, der die Medien enthält.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Diese Datei wird weder gelöscht noch wiederhergestellt, weil sie ein Symlink ist.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "Die Benennungsvorlage enthält eine nicht geschlossene Klammer.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "Die Benennungsvorlage muss ein Identitäts-Token enthalten.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "Die optionale Gruppe der Vorlage ist ungültig.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED":
    "Eine Umbenennungsvorlage ist erforderlich.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "Die Benennungsvorlage verwendet ein nicht unterstütztes Token.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "Der Titel existiert bereits in dieser Bibliothek.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "Das Titelverzeichnis ist kein Verzeichnis.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "Der Titelordner überschneidet sich mit einem anderen Titel; Medien werden nicht gelöscht.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "Eine Titelidentität ist erforderlich.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "Doppelte Titel-ID in der Umbenennungsanfrage.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "Der Bibliotheksscan eines Titels wird nur für Titel mit Folgen unterstützt.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "Der Titel hat keinen eigenen Ordner.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "Der Titel hat keine erfassten Medien.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "Zum Umbenennen ist mindestens ein Titel erforderlich.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Nicht geschlossenes Token im Folgenordner.",
  "error.reason.LIST_ACCOUNT_DISABLED": "Das Konto ist deaktiviert.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "Die Kontoverknüpfung der Liste wurde nicht gefunden.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND":
    "Das Listenkonto wurde nicht gefunden.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Hinzufügen und Suchen erfordern die Berechtigung zur Titelverwaltung.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Die Kontoverknüpfung konnte nicht gestartet werden.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Änderungen beim Verlassen der Liste erfordern die Berechtigung zur Titelverwaltung.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND":
    "Der Listenausschluss wurde nicht gefunden.",
  "error.reason.LIST_OWNER_DISABLED": "Der Besitzer der Liste ist deaktiviert.",
  "error.reason.LIST_OWNER_NOT_FOUND":
    "Der Besitzer der Liste wurde nicht gefunden.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Persönliche Listen sind für dieses Mitglied nicht erlaubt.",
  "error.reason.LIST_PROVIDER_NOT_FOUND":
    "Der Listenanbieter wurde nicht gefunden.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Das Konto dieser Liste hat sich während der Anfrage geändert. Lade die Seite neu und versuche es erneut.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "Das Listenabonnement wurde nicht gefunden.",
  "error.reason.LIST_TITLE_NOT_FOUND": "Der Titel wurde nicht gefunden.",
  "error.reason.LIST_USER_NOT_FOUND": "Der Benutzer wurde nicht gefunden.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "Der Katalog kann keine Datei außerhalb des erfassten Ordners des Titels zuordnen. Korrigiere zuerst seine Ordnerzuordnung.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "Der Katalogpfad für diesen Titel ist mehrdeutig. Korrigiere seine Ordnerzuordnung, bevor du ihn verschiebst.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "Der bestätigte Plan enthält keine Anweisungen für diesen Titel.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Die Dateien konnten nicht verglichen werden. Prüfe, ob sie lesbar sind, und versuche es erneut; die Quelle wurde behalten.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "Das Ziel hat sich während des Vergleichs geändert. Die Quelle wurde behalten; versuche es erneut, wenn sich die Dateien nicht mehr ändern.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "Die Kopie am Ziel enthält nicht mehr den Inhalt, den diese Verschiebung als identisch mit der Quelle nachgewiesen hat. Die Quelle wurde behalten; versuche es erneut, um die Dateien neu zu vergleichen.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "Am Ziel ist nicht genug freier Speicher für diese Datei. Die Quelle wurde behalten; schaffe dort Platz und versuche es erneut.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "Der Bereitstellungspfad am Ziel ist durch eine Datei belegt, die diese Verschiebung nicht geschrieben hat. Beide Dateien wurden behalten; verschiebe oder entferne diese Datei und versuche es erneut.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer darf diese Datei am Ziel nicht schreiben. Die Quelle wurde behalten; prüfe die Berechtigungen des Ordners und versuche es erneut.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Wähle eine Zielbibliothek oder einen Ziel-Stammordner.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "Der Zieltitel wurde nicht gefunden.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Ein vorhandener Pfad ist keine reguläre Datei. Kläre den kollidierenden Pfad und versuche es erneut; die Quelle wurde behalten.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Eine Datei hat sich vor der Bereinigung der Quelle geändert. Die Quelle wurde behalten; versuche es erneut, um sie neu zu vergleichen.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Eine Datei hat sich während des Vergleichs geändert. Die Quelle wurde behalten; versuche es erneut, wenn sich die Dateien nicht mehr ändern.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "Die Datei hat sich während des Hashens geändert.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "Der Ordner gehört bereits einem anderen Titel; wähle Tauschen oder Übernehmen.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "Der Ordner liegt nicht in einem Stammordner dieser Bibliothek.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "Der Ordner gehört keinem anderen Titel, daher trifft diese Lösung nicht zu.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "Der Ordner ist ein Bibliotheks-Stammordner, kein Titelordner.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED":
    "Ein Ordnerpfad ist erforderlich.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Das Nachtragen vollständiger Hashes läuft bereits.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Das Nachtragen vollständiger Hashes wurde abgebrochen.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND":
    "Die Bibliothek wurde nicht gefunden.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "Der Bibliotheks-Stammordner wurde nicht gefunden.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "Das Zusammenführen dieser Titel ist blockiert.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "Die Zusammenführung hat keine gültige Identitätszuordnung.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Mehr als ein Katalogeintrag würde auf denselben Pfad zeigen. Kläre diesen Katalogkonflikt, bevor du die manuelle Verschiebung bestätigst.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "Der Speicherortvorgang wurde nicht gefunden.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Die Quellbibliotheken des Speicherortvorgangs sind nicht verfügbar.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Dieser Speicherortvorgang läuft noch; brich ihn ab oder warte, bis er beendet ist.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Ein Speicherortvorgang bearbeitet diese Elemente gerade.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "Der Ordner darf keine Bestandteile . oder .. enthalten.",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Der Pfad wurde nicht gefunden.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "Der ausgewählte Ordner führt aus seinem Bibliotheks-Stammordner heraus.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "Der erfasste Ordner des Titels ist ein Bibliotheks-Stammordner, kein Ordner zum Tauschen; übernimm stattdessen den Ordner.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING":
    "Die Wiederherstellung läuft bereits.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "Die Wiederherstellung wurde bereits übernommen; eine fehlende Quittung kann keine weitere Kopie autorisieren.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Das Limit für die Inhaltserkennung wurde erreicht.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Keiner der übergeordneten Ordner des Wiederherstellungsziels existiert.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "Das Wiederherstellungsziel ist kein gültiger Titelordner.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "Das Ziel hat sich während der Inhaltserkennung geändert.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "Das Ziel konnte nicht beansprucht werden; Original- und bereitgestellte Dateien wurden behalten.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "Der Inhalt am Ziel stimmt nicht überein; beide Dateien wurden behalten.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Mehrere Zieldateien passen zum Hash der fehlenden Quelle.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Keine Zieldatei passt zum Hash des vollständigen Inhalts der fehlenden Quelle.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Mehr als eine Zieldatei hat den Namen und die Größe der fehlenden Quelle.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Keine Zieldatei hat den Namen und die Größe der fehlenden Quelle.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Das Inventarlimit für das erzeugte Ziel wurde überschritten.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Der Wiederherstellungsplan hat kein Ziel.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "Das Ziel liegt außerhalb der Bibliothek des Titels.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Ein anderer Titel besitzt einen überlappenden Zielordner.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "Das übergeordnete Element des Wiederherstellungsziels ist kein Verzeichnis.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "Das Ziel hat kein übergeordnetes Verzeichnis.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Die Dateiziele der Wiederherstellung kollidieren oder verlassen den Titelordner.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Ein Ziel ist bereits einem anderen Medieneintrag zugeordnet.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Kein nachgewiesener Ziel-Stammordner.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "Kein nachgewiesenes Ziel.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "Das erzeugte Ziel enthält fremde Inhalte; die Zugehörigkeit bleibt ungeklärt.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "Die Wiederherstellung folgt keinen Pfaden mit Punktsegmenten.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "Die Dateisystemidentität ist nicht verfügbar.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "Die Dateisystemidentität wird nicht unterstützt.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Die Wiederherstellungsdatei ist nicht im gespeicherten Plan enthalten.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Ein anderer Titel verfolgt eine Quell- oder Zieldatei.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Das Limit für die Ordnererkennung wurde erreicht; keine automatische Reparatur.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Mehrere Ordner kennzeichnen diesen Titel.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "Die genaue Ordneridentität hat sich geändert; die Zugehörigkeit bleibt ungeklärt.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Weder Medien noch ein Ordner mit genauer ID belegen die Zugehörigkeit.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "Die Identität des verfolgten Ordners widerspricht dem Titel.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED":
    "Vollständiger Hash fehlt.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "Das erzeugte Ziel ist nicht der erfasste Ordner dieser Wiederherstellung.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "Das erzeugte Ziel ist kein Verzeichnis.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "Das erzeugte Ziel existiert bereits ohne Nachweis der Zugehörigkeit.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Die Nachweise zur Ordneridentität widersprechen sich.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Die Identitäts-Begleitdatei wird nicht unterstützt oder ist zu groß.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "Die Wiederherstellung erfordert eine eigenständige Kopie am Ziel, keinen Hardlink.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Die Medien liegen nicht lose im beschädigten übergeordneten Ordner.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "Die Medien haben keinen übergeordneten Ordner.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "Die Wiederherstellung erfordert einen absoluten, nativen Dateisystempfad.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "Die Zugehörigkeit des Titels hat sich geändert; die Originale wurden behalten.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Der Wiederherstellungspfad ist nicht verfügbar.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "Der Wiederherstellungsplan wurde nicht gefunden.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Nicht unterstützter Wiederherstellungsplan.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "Das Wiederherstellungsziel überschneidet sich mit dem konfigurierten Papierkorbspeicher.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "Die Wiederherstellung erfordert eine reguläre Datei.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "Die Wiederherstellung folgt keinen Reparse-Points.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Die Bibliotheks-Stammordner haben sich geändert; die Wiederherstellung braucht einen neuen Plan.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "Die Bibliothek des Titels hat keine konfigurierten Stammordner.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "Die Zugehörigkeit des Titels ist kein Fall eines beschädigten Stammordners.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "Der Bibliotheksstamm für diese Wiederherstellung ist nicht mehr eingerichtet.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "Der ausgewählte Stammordner wurde nicht gefunden.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "Der ausgewählte Stammordner liegt nicht unterhalb des beschädigten übergeordneten Ordners.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Sowohl die Quelle als auch das Ziel fehlen.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "Die Quelle hat sich während der Prüfung geändert.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "Für die fehlende Quelle gibt es keinen Nachweis des vollständigen Inhalts.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "Der Dateiname der Quelle ist nicht verfügbar.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "Für die fehlende Quelle gibt es keinen bestätigten vollständigen Hash.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "Die verfolgte Quelle liegt weder im nachgewiesenen Ordner noch lose im beschädigten übergeordneten Ordner.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "Das übergeordnete Verzeichnis der Quelle ist nicht verfügbar.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "Die Wiederherstellung folgt keinen symbolischen Links.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "Der Titel hat sich während der Wiederherstellung geändert; die ursprünglichen Zuordnungen wurden behalten.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND":
    "Der Titel wurde nicht gefunden.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "Die verfolgten Medien haben sich geändert; die Originale wurden behalten.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "Die zugehörige Mediendatei konnte nicht übertragen werden. Ihre Begleitdateien wurden behalten.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "Die Übertragung der zugehörigen Medien wurde unterbrochen. Die Quelle wurde behalten.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "Eine Stammordner-Verschiebung umfasst eine Bibliothek; wähle eine Zielbibliothek für eine Auswahl, die mehrere umfasst.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Wähle einen neuen Pfad für diesen Stammordner.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Dieser Stammordner ist kein eingerichteter Stamm der Bibliothek.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "Der ausgewählte Ordner überschneidet sich mit dem Ordner eines anderen Titels; an der Zugehörigkeit wurde nichts geändert.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "In dieser Auswahl gibt es nichts zu verschieben.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "Eine Bereinigung hat die Quelle beiseitegelegt, um sie von ihrer Kopie zu unterscheiden, und konnte sie nicht unter ihrem eigenen Namen zurücklegen. Sie bleibt dort, wo sie beiseitegelegt wurde, und es wurde nichts entfernt.",
  "error.setAsideSourceKeptNamed":
    "Eine Bereinigung hat die Quelle beiseitegelegt, um sie von ihrer Kopie zu unterscheiden, und konnte sie nicht unter ihrem eigenen Namen zurücklegen. Sie liegt unter {{leftBehindPath}}, und es wurde nichts entfernt.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "Die Quelle hat sich vor der Bereinigung geändert; sie wurde behalten.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "Die Quelle hat sich beim Ablegen der Datei geändert.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "Die Quelle hat sich während der Übertragung geändert. Sie wurde behalten; versuche es erneut, wenn sich die Datei nicht mehr ändert.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "Quelle oder Ziel haben sich vor der Bereinigung geändert.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "Quelle und Ziel sind derselbe Pfad.",
  "error.reason.LOCATION_STALE_PLAN":
    "Der Plan hat sich geändert. Erstelle die Vorschau erneut.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Dieser Titel besitzt keinen Ordner zum Tauschen; übernimm stattdessen den Ordner.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Wähle mindestens einen Titel zum Verschieben aus.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "Die übertragene Datei muss erneut überprüft werden, bevor ihr Katalogeintrag aktualisiert werden kann.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "Die Überprüfung der übertragenen Datei ist nicht abgeschlossen. Ihr Katalogeintrag blieb unverändert.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "Für eine am Ziel angelegte Verknüpfung ließ sich nicht nachweisen, dass sie auf die Quelle zeigt, und sie konnte nicht entfernt werden; sie liegt daher noch dort. Die Quelle wurde behalten; prüfe diesen Pfad, bevor du es erneut versuchst.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "Die Überprüfung der übertragenen Datei ist fehlgeschlagen.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "Das Ziel hat die Überprüfung nicht bestanden.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Diese Regel hat bereits Aktionen in deiner Bibliothek ausgeführt, und durch das Löschen ginge die Aufzeichnung darüber verloren. Setze sie stattdessen auf „Deaktiviert“: Die Regel stoppt sofort und ihr Verlauf bleibt erhalten.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Mehrdeutige Dateiabdeckung im Lebenszyklus.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "Die Zahl der Kandidaten hat sich geändert. Prüfe die aktuelle Zahl, bevor du scharf schaltest.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "Das Löschen untergeordneter Elemente erfordert eine Folge oder Staffel.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Diese Regel verfolgt gerade Titel, und durch das Löschen würden sie spurlos verworfen. Setze sie stattdessen auf „Deaktiviert“ oder entferne zuerst die Kandidaten.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles hat eine inkompatible Unmonitor-Voraussetzung.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles erfordert einen vorherigen Unmonitor-Schritt.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "Der Lebenszyklus-Ausschluss wurde nicht gefunden.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Ein Pflichtfeld ist leer.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "Die Dateizugehörigkeit im Lebenszyklus hat sich geändert.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Die Dateiziele des Lebenszyklus haben sich geändert; eine weitere Auswertung ist erforderlich.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "Die Schonfrist muss null oder mehr Tage betragen.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "Die Schonfrist darf höchstens 3650 Tage (zehn Jahre) betragen.",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Filme haben keinen Folgenbestand.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Diese Regel liest Angaben über bestimmte Personen, daher erfordert das Speichern die Berechtigung zur Rechteverwaltung. Bitte einen Administrator, sie zu speichern, oder formuliere die Regel ohne diese Angaben.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "Die Vorschau akzeptiert höchstens 50 Titel.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "Die Vorschau erfordert zwischen einem und fünfzig Elementen.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Ein Vorschauelement fehlt, liegt außerhalb der Bibliotheken der Regel oder gehört nicht zu den ausgewählten Titeln und dem Bereich.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "Die Regel hat sich während der Bestätigung geändert; prüfe sie erneut, bevor du das Löschen scharf schaltest.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "Die Regelkonfiguration muss erneut geprüft werden, bevor du das Löschen scharf schaltest; öffne die Bestätigung erneut.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "Die Regelauswertung ist fehlgeschlagen.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "Die Lebenszyklusregel konnte nicht kompiliert werden.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "Der Lebenszyklus-Regelsatz wurde nicht gefunden.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Diese Regel wird mit Scryer ausgeliefert und kann nicht bearbeitet werden. Du kannst sie ansehen und ihren Zustand ändern.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Diese Regel wird mit Scryer ausgeliefert und kann nicht gelöscht werden. Setze sie stattdessen auf „Deaktiviert“.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Diese Regel wird mit Scryer ausgeliefert und kann nicht umbenannt werden.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "Der Quelltext der Lebenszyklusregel ist ungültig.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "Die Aktion dieser Regel ändert nie etwas, daher kann sie nur als Probelauf ausgeführt werden.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "Die Regelprüfung ist fehlgeschlagen.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Die Parameter eines Lebenszyklus-Sequenzschritts sind ungültig.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "Eine ID für das Lebenszyklus-Element ist erforderlich.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Ungültige Art des Lebenszyklus-Elements.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "Das Lebenszyklus-Element wurde nicht gefunden oder gehört nicht mehr zu diesem Titel.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "Die Identität des Kandidaten zum Aufheben der Überwachung passt nicht zu seinem Titel.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "Das Ergebnis der Medienanalyse ist ungültig.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Die Zahl der Artwork-Worker muss zwei oder vier sein.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "Der JPEG-Encoder für den Cache hat ungültiges AVIF geliefert.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "Das zwischengespeicherte Bild ist kein JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Das zwischengespeicherte JPEG konnte nicht dekodiert werden.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Ungültige Größe des zwischengespeicherten JPEG oder ungültige Zielbreite.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Nicht unterstützte Art des zwischengespeicherten JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "Das zwischengespeicherte JPEG überschreitet die Größengrenze für Quellen.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "Die Verlängerung des Anspruchs muss in der Zukunft liegen.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "Die Verlängerung des Anspruchs muss eine aktive, befristete Reservierung verlängern.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND":
    "Die Sammlung wurde nicht gefunden.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Mindestens ein Sammlungsfeld muss angegeben werden.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "Die Zielbibliothek wurde nicht gefunden.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "Die Disc-Analyse muss geprüft werden, bevor Folgen verfügbar gemacht werden können.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Disc-Folgenzuordnungen erfordern ein ISO-Image.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Doppelte Disc-Folgenzuordnung.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Ungültige oder unvollständige Disc-Folgenzuordnung.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Das Limit für Disc-Folgenzuordnungen wurde überschritten.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "Die Disc-Folge gehört zu einem anderen Titel oder existiert nicht mehr.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "Die Disc-Auswahl erfordert ein ISO-Image.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "Die Laufzeit eines Disc-Titels ist für die zugeordnete Folge nicht plausibel.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Jede Folge und jeder einzelne Wiedergabetitel darf nur in einer Zuordnung vorkommen.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Folgenzuordnungen erfordern eine Serie.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "Die Folge wurde nicht gefunden.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Mindestens ein Feld der Folge muss angegeben werden.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Externe IDs sind bereits mehreren Titeln zugeordnet.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "Die Bibliothek der Facette wurde nicht gefunden.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "Die Mediendatei wurde nicht gefunden.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "Die Zugehörigkeit der Mediendatei hat sich geändert.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED":
    "Das Bild konnte nicht dekodiert werden.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Die Bildabmessungen dürfen nicht null sein.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Dieses Bild hat mehr Pixel, als Artwork haben darf.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Das Bildformat konnte nicht erkannt werden.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Nicht unterstütztes Bildformat.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "Das Image enthält keine erkannten Disc-Titel.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Die Bytes der Bild-Proxy-Antwort passen nicht zu ihrem Bild-Inhaltstyp.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Nicht unterstützter Inhaltstyp des Bild-Proxys.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "Die Antwort des Bild-Proxys ist zu groß.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Nicht zugelassene Quelle für den Bild-Proxy.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "Die Bildquelle hat die Prüfung als öffentliche HTTP-URL nicht bestanden.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND":
    "Die Bibliothek wurde nicht gefunden.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Der Bibliothekspfad muss ein Verzeichnis sein.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "Fehler beim Bibliothekspfad.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Dieser Bibliotheks-Stammordner ist bereits konfiguriert.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "Der Bibliotheks-Stammordner wurde nicht gefunden.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Dieser Ordner ist bereits ein Stammordner dieser Bibliothek. Behalte den vorhandenen Stammordner, statt ihn erneut hinzuzufügen.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "Der Pfad eines Bibliotheks-Stammordners darf nicht leer sein.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "Der Bibliotheks-Stammordner kann nicht entfernt werden, solange Titel darauf verweisen.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "Der Lebenszyklus-Anspruch ist nicht mehr aktiv.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND":
    "Das Listenkonto wurde nicht gefunden.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "Der Listenausschluss wurde nicht gefunden.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "Die Filmauswahl der Liste fehlt.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "Das Listenabonnement wurde nicht gefunden.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "Der Speicherortvorgang wurde nicht gefunden.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Ein zugeordneter Disc-Titel hat eine unvollständige oder nicht unterstützte Analyse.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Für einen zugeordneten Disc-Titel ist keine Laufzeit ermittelt.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Ein zugeordneter Disc-Titel existiert nicht mehr; prüfe die Zuordnung.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "Die zugeordnete Folge gehört nicht zu diesem Titel.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Ordne jeden vollständigen Disc-Titel genau einer Folge zu; zusammengefasste Folgen erfordern eigene Wiedergabetitel.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "Höchstens 16 Suchsprachen sind erlaubt.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "Der ausgewählte Film hat keine unterstützte Identität.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Native Diagnosefunktionen sind in dieses Ziel nicht einkompiliert.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Ungültige numerische Identität des Disc-Titels.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "Der ausstehende Import konnte für den Titel nicht aufgelöst werden.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "Die Verbindungs-ID der Wiedergabezuordnung passt nicht zum Speicherziel.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Die Wiederherstellung wurde vor der Übernahme in den Katalog abgebrochen; die ursprünglichen Zuordnungen wurden behalten.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Das Limit für Katalognachweise der Wiederherstellung wurde überschritten; es wurde nichts geändert.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "Die Identität der Wiederherstellung hat sich geändert.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "Die Medien haben sich während der Wiederherstellung geändert.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "Die Wiederherstellung kann in ihrem aktuellen Zustand nicht neu geplant werden.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Ungültiger Wiederherstellungsvorgang.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "Der Wiederherstellungsvorgang wurde nicht gefunden.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "Der Wiederherstellungsplan hat sich geändert oder ist weiterhin ungeklärt.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING":
    "Der Stammordner der Wiederherstellung fehlt.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Das Limit für Bereitstellungsnachweise der Wiederherstellung wurde überschritten.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "Der Titel der Wiederherstellung wurde nicht gefunden.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "Die Wiederherstellung erfordert übereinstimmende vollständige Prüfquittungen.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "Die Wiederherstellungsdatei hat keine dauerhafte Prüfquittung.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Der registrierte Medienpfad hat sich vor der Untersuchung geändert.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Für Verschiebeaktionen ist ein Zielpfad für die Umbenennung erforderlich.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "Der angeforderte Disc-Titel konnte nicht ermittelt werden; prüfe seinen Untersuchungsstatus.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "Der angeforderte Disc-Titel existiert nicht.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "Die erweiterte Überwachung gilt nur für Serien und Anime.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "Der Titel der Anfrage hat sich während der Genehmigung geändert; versuche es erneut.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Der Name des genehmigten Qualitätsprofils ist erforderlich.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Ein genehmigtes Qualitätsprofil ist erforderlich.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "Die Verlängerung des Anspruchs muss eine befristete Reservierung in die Zukunft verlängern.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Diese Medienanfrage gehört dir nicht.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Externe IDs sind mehreren Titeln zugeordnet.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED":
    "Eine ID der Medienanfrage ist erforderlich.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Die Facette der Bibliothek passt nicht zur Facette des angefragten Mediums.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND":
    "Die Bibliothek wurde nicht gefunden.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "Der Lebenszyklus-Anspruch wurde nicht gefunden.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "Die Genehmigung eines Films aus einer Liste muss den ausgewählten Film beibehalten.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "Die Anfrage eines Films aus einer Liste muss den ausgewählten Film beibehalten.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Medienanfragen müssen eine durchsuchbare SMG-Kennung enthalten.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "Die erweiterte Überwachung erfordert mindestens eine Staffel oder einen Serienfilm.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG hat keine Metadaten für diesen Film geliefert.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Nur eine abgewiesene Medienanfrage kann wieder geöffnet werden.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "Die Anfrage wurde nicht gefunden.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING":
    "Die Anfrage ist nicht mehr ausstehend.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "Die Medienanfrage ist nicht mehr ausstehend.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Nur eine abgewiesene Medienanfrage kann wieder geöffnet werden.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "Eine Qualitätsprofil-ID ist erforderlich.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Das ausgewählte Qualitätsprofil ist unbekannt.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "Ein Freigabegrund ist erforderlich.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "Das angefragte Qualitätsprofil ist für diese Bibliothek nicht erlaubt.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "Der Überwachungstyp der Anfrage wird nicht unterstützt.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "Ein Titel für die Anfrage ist erforderlich.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "Die Medienanfrage wurde nicht gefunden.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "Die Medienanfrage ist nicht mehr ausstehend.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "Der Titel existiert bereits in der Zielbibliothek.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "Der Titel wird gerade geändert; versuche die Genehmigung erneut.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "Der Titel hat sich während der Genehmigung geändert; versuche es erneut.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND":
    "Der Titel wurde nicht gefunden.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "Die Stapelgröße muss größer als 0 sein.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Eine Suchsprache ist unbekannt; wähle eine Sprache aus der Suchsprachenauswahl.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED":
    "Der ausgewählte Stammordner hat sich geändert.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "Die Verknüpfung des Serienfilms wurde nicht gefunden.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Konten können nur aus einem Jellyfin- oder Emby-Server ausgewählt werden; Plex-Konten werden durch die Anmeldung mit Plex verknüpft.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "Die Basis-URL des Medienservers muss eine HTTP- oder HTTPS-URL sein.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "Die Basis-URL des Medienservers darf keinen Query-String und kein Fragment enthalten.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "Eine Basis-URL für den Medienserver ist erforderlich.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Benutzername und Passwort des Emby-Administrators sind beide erforderlich.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Benutzername und Passwort des Jellyfin-Administrators sind beide erforderlich.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "Der Anbieter einer Verbindung mit verknüpften Konten kann nicht geändert werden.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Das Ändern einer Emby-Server-URL erfordert einen gespeicherten API-Schlüssel.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Wähle entweder einen Emby-API-Schlüssel oder lokale Administrator-Zugangsdaten, nicht beides.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Wähle entweder einen Jellyfin-API-Schlüssel oder Jellyfin-Administrator-Anmeldedaten, nicht beides.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "Eine ID der Medienserver-Verbindung ist erforderlich.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Die Serververbindung wurde nicht gefunden.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "Auf die Medienserver-Verbindung verweisen verknüpfte Konten; deaktiviere sie stattdessen.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "Auf die Medienserver-Verbindung verweisen Benachrichtigungskanäle; deaktiviere sie stattdessen.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Suche und wähle einen Plex-Server, bevor du Anmeldung, Verknüpfung oder automatisches Hinzufügen aktivierst.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Ein Emby-API-Schlüssel ist erforderlich.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "Der Emby-Avatar wurde nicht gefunden.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Die Emby-Verbindung hat keine bestätigte Serveridentität.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Die Emby-Verbindung erfordert einen bestätigten Integrations-API-Schlüssel.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Der Test der Emby-Verbindung erfordert einen gespeicherten Integrations-API-Schlüssel.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Die Einrichtung von Emby Connect akzeptiert weder einen eingefügten API-Schlüssel noch lokale Administrator-Zugangsdaten.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Die Anmeldung über Emby Connect erfordert eine bestätigte Serveridentität.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Ein Emby-Connect-Passwort ist erforderlich.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Die Anmeldung über Emby Connect ist für diese Verbindung deaktiviert.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Der Emby-Connect-Test erfordert eine Emby-Verbindung.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Ein Emby-Connect-Benutzername oder eine E-Mail-Adresse ist erforderlich.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Die Identität des Emby-Servers passt nicht zur gespeicherten Verbindung.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Das Auflisten von Emby-Benutzern erfordert eine Emby-Verbindung.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Das Auflisten von Emby-Benutzern erfordert einen gespeicherten Integrations-API-Schlüssel.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Eine aktivierte Emby-Verbindung muss einen bestätigten API-Schlüssel behalten.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND":
    "Die Folge wurde nicht gefunden.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "Die externe URL des Medienservers darf keine Zugangsdaten enthalten.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "Die externe URL des Medienservers muss eine HTTP- oder HTTPS-URL sein.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "Die externe URL des Medienservers darf keinen Query-String und kein Fragment enthalten.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Das Auflisten von Jellyfin-Benutzern erfordert eine Jellyfin-Verbindung.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Das Auflisten von Jellyfin-Benutzern erfordert einen gespeicherten API-Schlüssel; speichere einen API-Schlüssel, um Jellyfin-Benutzer zu laden.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "Die lokale Emby-Einrichtung akzeptiert keine Emby-Connect-Zugangsdaten.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Die Pfadzuordnungen des Medienservers müssen eindeutige Quellpfade haben.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Das Plex-Konto hat keinen Zugriff auf den ausgewählten Server.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex hat für dieses Konto keine zugänglichen Server geliefert.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "Die Identität des ausgewählten Emby-Connect-Servers passt nicht zum erreichbaren Server.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Der ausgewählte Plex-Server wurde von der Plex-Suche nicht gefunden.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Wähle einen Emby-Connect-Server aus.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Wähle einen Plex-Server, bevor du diese Verbindung speicherst.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Melde dich bei Plex an, bevor du einen Plex-Server auswählst.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Melde dich bei Plex an, um diese Verbindung zu testen.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "Die Medienquelle hat sich während der Untersuchung geändert.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "Medienquelle oder Auswahl haben sich während der Untersuchung geändert; aktualisiere und versuche es erneut.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "Medienquelle oder Auswahl haben sich während der Zuordnung geändert; aktualisiere und versuche es erneut.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Die Facette eines Titels kann nicht geändert werden, da Titel nicht zwischen Bibliotheken wechseln können.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Nicht unterstützter Inhaltstyp des Titelbilds.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "Der Host des Titelbilds ist kein zugelassener Artwork-Anbieter.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Weiterleitungen für Titelbilder sind nicht erlaubt.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "Das Titelbild ist größer als die zulässige Höchstgröße.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "Die URL des Titelbilds darf keine Zugangsdaten enthalten.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "Die URL des Titelbilds darf nicht leer sein.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "Die URL des Titelbilds muss einen Host enthalten.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID": "Ungültige URL des Titelbilds.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "Die URL des Titelbilds muss http oder https verwenden.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "Die ausgewählten Titel können nicht zusammengeführt werden.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "Der Titelname darf nicht leer sein.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "Der Slug des Titels ist mehreren Titeln zugeordnet.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "Der Titel hat sein Tag-Limit erreicht.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND":
    "Das Titel-Tag wurde nicht gefunden.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Mindestens ein Titelfeld muss angegeben werden.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Eine Übertragung benötigt sowohl eine Zielbibliothek als auch einen Ziel-Stammordner.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "In den ausgewählten Medien wurde kein Videostream gefunden.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Benachrichtigungskanäle können nicht auf Medienserver-Verbindungen verweisen.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "Der Benachrichtigungskanal ist deaktiviert.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "Der Anbieter der Medienserver-Verbindung des Benachrichtigungskanals passt nicht zum Kanaltyp.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "Der Kanalname darf nicht leer sein.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND":
    "Der Kanal wurde nicht gefunden.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Ungültiger Kanaltyp.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "Die Benachrichtigungskonfiguration muss ein JSON-Objekt sein.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "Dieser Benachrichtigungs-Ereignistyp kann nicht abonniert werden.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Unbekannter Benachrichtigungs-Ereignistyp.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "Die Medienserver-Verbindung ist deaktiviert.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Die Medienserver-Verbindung wurde nicht gefunden.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Benachrichtigungsanbieter für Medienserver müssen über Medienserver-Verbindungen angesprochen werden.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Benachrichtigungsziele für Medienserver müssen unter „Medienserver“ verwaltet werden.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "Der Medienserver-Anbieter ist ungültig.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "Die Basis-URL des Plex Media Servers ist ungültig.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Kein installiertes Benachrichtigungs-Plugin unterstützt diesen Kanaltyp.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Dieser Benachrichtigungsanbieter unterstützt eines der ausgewählten Ereignisse nicht.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Dieser Benachrichtigungsanbieter unterstützt keine Testbenachrichtigungen.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "Diesem Benachrichtigungsanbieter fehlt eine erforderliche Einstellung.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Dieser Benachrichtigungsanbieter ist nicht verfügbar.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "Das Abonnement wurde nicht gefunden.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "Ein Ziel für das Benachrichtigungsabonnement ist erforderlich.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Für diese Zielart ist eine Benachrichtigungsziel-ID erforderlich.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Ungültige Art des Benachrichtigungsziels.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Wenn eine Ziel-ID angegeben ist, ist die Art des Benachrichtigungsziels erforderlich.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Ein Autorisierungscode ohne Authentifizierung ist nicht mehr erlaubt.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "Eine Refresh-Berechtigung ohne Authentifizierung ist nicht mehr erlaubt.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "Die Bindung des Autorisierungscodes stimmt nicht überein.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "Der Autorisierungscode ist abgelaufen oder wurde bereits verwendet.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "Der Autorisierungscode ist ungültig.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "Die Sitzung des Autorisierungscodes ist nicht mehr gültig.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "Der Autorisierungscode ist nicht mehr gültig.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Der OAuth-Client ist deaktiviert oder nicht verfügbar.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "Ein Anzeigename für den OAuth-Client ist erforderlich.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "Der Anzeigename des OAuth-Clients darf höchstens 120 Zeichen lang sein.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND":
    "Der OAuth-Client wurde nicht gefunden.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Unbekannter OAuth-Client.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "Der Parameter code_challenge muss ein gültiger S256-Wert in base64url sein.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "Der Parameter code_challenge_method muss S256 sein.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "Der Parameter code_verifier muss aus 43 bis 128 nicht reservierten Zeichen nach RFC 7636 bestehen.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Eigene OAuth-Weiterleitungs-URIs müssen absolute HTTPS-URLs ohne Zugangsdaten sein.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "Die OAuth-Berechtigung wurde widerrufen oder ist nicht verfügbar.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "Der angeforderte Autorisierungsbereich wird nicht unterstützt.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Mehr als eine Jellyfin-Verbindung passt. Wähle eine Verbindung.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED":
    "Die PKCE-Überprüfung ist fehlgeschlagen.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "OAuth-Weiterleitungs-URIs müssen eindeutig sein.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "Der Parameter redirect_uri darf kein Fragment enthalten.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "Ungültige OAuth-Weiterleitungs-URI.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Diese redirect_uri ist für diesen OAuth-Client nicht erlaubt.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "Mindestens eine OAuth-Weiterleitungs-URI ist erforderlich.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "Der Client des Refresh-Tokens stimmt nicht überein.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "Das Refresh-Token ist ungültig.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "Das Refresh-Token wurde wiederverwendet.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED":
    "Das Refresh-Token wurde widerrufen.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "Die Sitzung des Refresh-Tokens ist nicht mehr gültig.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "Das OAuth-Token ist fehlerhaft.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS":
    "Der OAuth-Benutzer existiert nicht mehr.",
  "error.reason.PLUGIN_ALREADY_INSTALLED":
    "Dieses Plugin ist bereits installiert.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "Das Plugin hat bereits die Version des ausgewählten Releases.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Mehrere aktivierte Plugins zum Entpacken von Archiven unterstützen dieses Format. Deaktiviere eines unter Einstellungen → Plugins.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "Der Pfad des Archiv-Plugins liegt außerhalb des erlaubten Stammordners.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "Der Pfad des Archiv-Plugins ist kein sicherer relativer Pfad.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "Das Plugin-Artefakt muss mindestens einen Digest enthalten.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Weiterleitungen sind für dieses Plugin-Artefakt nicht erlaubt.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Eine Weiterleitung für ein Plugin-Artefakt enthielt keinen Location-Header.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Eine Weiterleitung für ein Plugin-Artefakt enthielt einen ungültigen Location-Header.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Eine Weiterleitung für ein Plugin-Artefakt enthielt eine ungültige Location-URL.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Der Download des Plugin-Artefakts wurde zu oft weitergeleitet.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "Dem Plugin-Artefakt konnte nicht vertraut werden.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Dieses Plugin ist für diese Scryer-Version gesperrt und kann daher nicht getestet werden.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Die Brotli-Dekomprimierung für Plugins ist in dieses Ziel nicht einkompiliert.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Dies ist ein mitgeliefertes Plugin; deinstalliere jede heruntergeladene Überschreibung, bevor du einen lokalen Build hochlädst.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Dieses integrierte Plugin kann nicht zurückgesetzt werden, da keine mitgelieferte Definition verfügbar ist.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Integrierte Plugins können nicht deinstalliert werden; deaktiviere sie stattdessen.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "Die Weiterleitung des Plugin-Katalogs enthielt keine Artefakte.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "Die catalog_version einer Plugin-Katalog-Weiterleitung muss größer als null sein.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "Die Weiterleitung des Plugin-Katalogs ergab keinen nutzbaren Katalog.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "Ungültiges JSON in der Weiterleitung des Plugin-Katalogs.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "Die Weiterleitung des Plugin-Katalogs muss mindestens ein Artefakt enthalten.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "Die Weiterleitung des Plugin-Katalogs verwendet ein nicht unterstütztes Schema.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "Der Plugin-Katalog verwendet ein nicht unterstütztes Schema.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "Ungültiges JSON im Plugin-Katalog v3.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "Die Katalogversion ist ungültig.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "Die Version des Plugin-Katalogs muss größer als null sein.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "Das Plugin hat sich geändert, während seine Laufzeitumgebung vorbereitet wurde.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Die Einstellungen des Download-Clients sind ungültig.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "Die genehmigte Stufe einer Community-Katalogquelle muss verified_community sein.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Eine Community-Katalogquelle muss genau ein Plugin veröffentlichen.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "Die Community-Katalogquelle hat ein anderes Plugin veröffentlicht als das, für das sie genehmigt wurde.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Das Signatur-Repository der Community-Katalogquelle passt nicht zu ihrem genehmigten Repository.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Das Quell-Repository der Community-Katalogquelle passt nicht zu ihrem genehmigten Repository.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "Die Support-Stufe der Community-Katalogquelle passt nicht zu ihrer genehmigten Stufe.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Eine Community-Katalogquelle darf keine Regelpakete veröffentlichen.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "Der Plugin-Katalog führt dieselbe Community-Quell-ID mehrfach auf.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Eine Community-Katalogquelle darf keine verschachtelten Community-Quellen veröffentlichen.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "Die Support-Stufe einer Community-Quelle muss verified_community sein.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "Der Komponenten-Deskriptor weicht von seinen gespeicherten Metadaten ab.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "Der initialisierte Komponenten-Deskriptor weicht von den eingebetteten Metadaten ab.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "Das Ersetzen der Komponente hat die Identität des Plugins geändert.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "Das Plugin-Upgrade wird durch installierte Komponenten blockiert.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Die dekomprimierte Nutzlast überschreitet ihre maximale Größe.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "Die Grenze für die dekomprimierte Größe überschreitet die maximale Puffergröße dieser Plattform.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "Die Deskriptor-ID des heruntergeladenen Plugins passt nicht zur Registry-ID.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "Der Digest-Algorithmus fehlt.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "Der blake3-Digest des Plugin-Artefakts stimmt nicht überein.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID":
    "Die Digest-Zeichenfolge ist ungültig.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "Der Digest-Wert muss hexadezimal sein.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "Der Digest-Wert fehlt.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "Das Plugin-Artefakt enthält keinen blake3-Digest.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "Der Plugin-Typ des heruntergeladenen Plugins passt nicht zu dem, was die Registry erwartet.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "Der Anbietertyp des heruntergeladenen Plugins passt nicht zu dem, was die Registry erwartet.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "Die SDK-Version des heruntergeladenen Plugins passt nicht zum ausgewählten Release.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "Die Version des heruntergeladenen Plugins passt nicht zum ausgewählten Release.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Ein Pflichtfeld ist leer.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "Der GitHub-Eigentümer fehlt.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "Das GitHub-Repository muss Eigentümer und Repo enthalten.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "Ungültige URL des GitHub-Repositorys.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "Der Name des GitHub-Repos fehlt.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "Der Plugin-Katalog führt dieselbe Plugin-ID mehrfach auf.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "Der Indexer-Host ist für diese Instanz nicht erlaubt.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Ungültige Version des installierten Pakets.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "Der Einstellungs-Deskriptor des installierten Plugins ist nicht verfügbar.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "Die installierte Version ist ungültig.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "Der gespeicherte Deskriptor des Plugins ist ungültig.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "Der Listenanbieter liest nur die eigenen Listen eines Mitglieds und benötigt dessen verknüpftes Konto.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "Der manuelle Plugin-Katalog ist kein UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "Der Quelle des manuellen Plugin-Katalogs fehlt das GitHub-Repository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "Dem manuellen Plugin fehlt sein Quell-Repository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Repositorys für manuelle Plugins müssen auf github.com gehostet sein.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Ein Repository für ein manuelles Plugin muss genau einen Plugin-Eintrag veröffentlichen.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "Das Repository des manuellen Plugins hat kein SDK-kompatibles Release.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "Das Repository des manuellen Plugins hat ein Plugin aus einem anderen Quell-Repository veröffentlicht.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Für den manuellen Plugin-Upload ist ein Dateiname erforderlich.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Ein manueller Plugin-Upload muss eine .wasm- oder .wasm.zst-Datei sein.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "Die Nutzlast des manuellen Plugin-Uploads ist kein gültiges Base64.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "Ein manueller Plugin-Upload erfordert die ausdrückliche Bestätigung des Risikos.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "Dem Plugin fehlt sein gespeicherter Deskriptor.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "Dem Plugin fehlt sein gespeicherter WASM-Digest-Algorithmus.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "Dem Plugin fehlt sein gespeicherter WASM-Digest-Wert.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "Dem Plugin fehlt seine gespeicherte WASM-Nutzlast.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "Dem Plugin-Artefakt fehlt ein nutzbarer blake3-Digest.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Ein Digest muss das unterstützte Format <algorithm>:<hex> verwenden.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "Die konfigurierten Endpunkte des Indexers konnten nicht aufgelöst werden.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "Das ausgewählte Newznab-Anbieterprofil ist ungültig.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Dieses Plugin ist im Plugin-Katalog nicht verfügbar.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "Das Plugin hat kein Release mehr, das mit dieser Scryer-Version kompatibel ist.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Dieses Plugin ist nicht mehr installiert.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Das offizielle NZBgeek-Plugin ist für die Umstellung vom integrierten Indexer nicht verfügbar.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Die Nutzlast überschreitet ihre maximale Größe.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "Die Nutzlast ist zu groß, um ihre dekomprimierte Größe zu prüfen.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Dieser Anbietertyp ist für eigenen Code von Scryer reserviert.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "Die Proxy-Konfiguration wurde nicht gefunden.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Der Proxy ist für diesen Download-Client deaktiviert.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "Die Größe eines Plugin-Release-Artefakts muss größer als null sein.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Ein Plugin-Release-Artefakt muss wasm_digests enthalten.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "Ein Plugin-Release hat doppelte Zeilen für Artefaktvariante und Kodierung.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "Ein Plugin-Release hat eine ungültige max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "Ein Plugin-Release hat eine ungültige min_scryer_version.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "Bei einem Plugin-Release ist min_scryer_version größer als max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Ein Release muss mindestens ein Artefakt enthalten.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "Die Version des Plugin-Releases ist ungültig.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Ein Plugin führt dieselbe Release-Version mehrfach auf.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "Das Plugin fordert die Host-Prozess-Fähigkeit an, die offiziellen Plugins vorbehalten ist.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Eine erforderliche Plugin-Einstellung fehlt.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND":
    "Dieses Plugin ist nicht installiert.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "Der Regelpaket-Katalog hat sich während des Downloads geändert.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "Das Regelpaket enthält eine doppelte Regel-ID.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "Das Regelpaket enthält keine Regeln.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "Das Regelpaket enthält eine Regel, der Pflichtfelder fehlen.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "Das Regelpaket passt nicht zu ID und Version im Katalog.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "Im Regelpaket ist ein Pflichtfeld leer.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "Der Plugin-Katalog führt dieselbe Regelpaket-ID mehrfach auf.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "Ein Regelpaket hat eine ungültige min_scryer_version.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND":
    "Das Regelpaket wurde nicht gefunden.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "Das Regelpaket hat kein kompatibles Artefakt.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Ein Regelpaket-Release muss rule_pack_digests enthalten.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "Ein Regelpaket führt dieselbe Release-Version mehrfach auf.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Das ausgewählte Artefakt des Regelpakets hat eine nicht unterstützte Kodierung.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "Das Regelpaket verwendet eine nicht unterstützte Schemaversion.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Ein Plugin hat eine ungültige sdk_constraint.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "Das ausgewählte Artefakt des Plugins hat nicht die im Katalog angegebene Größe.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "Das ausgewählte Artefakt des Plugins ist zu groß für die Prüfung.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Das ausgewählte Artefakt des Plugins hat eine nicht unterstützte Kodierung.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Unbekannte Plugin-Einstellung.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Ungültiger Wert für die Plugin-Einstellung.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "Die Signaturprüfung für Plugins ist in dieses Ziel nicht einkompiliert.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "Das Signatur-Repository des Plugins passt nicht zu seinem Quell-Repository.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Die Einstellungen des Untertitelanbieters müssen ein JSON-Objekt sein.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Dem Untertitelanbieter fehlt eine erforderliche Host-Bindung.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "Der Eingabepfad für Untertitel muss eine Datei bezeichnen.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "Die Untertiteleingabe überschreitet die Größengrenze.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "Die Untertiteleingabe überschreitet die Längengrenze.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "Der Pfad für die Untertitelsynchronisierung muss eine Datei bezeichnen.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "Die Ausgabe des Plugins zur Untertitelsynchronisierung ist keine reguläre Datei.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "Die Ausgabe des Plugins zur Untertitelsynchronisierung verlässt das Ausgabeverzeichnis.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "Das Plugin zur Untertitelsynchronisierung hat einen unerwarteten Ausgabepfad geliefert.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "Die Ausgabe der Untertitelsynchronisierung überschreitet die Größengrenze.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Der Verbindungstest wird für diesen Client-Typ nicht unterstützt.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Dieser Plugin-Typ wird für die integrierte Vorbereitung nicht unterstützt.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Dieser Plugin-Typ wird für die integrierte Wiederherstellung nicht unterstützt.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Dieser Plugin-Typ wird für das Entfernen zur Laufzeit nicht unterstützt.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Dieser Plugin-Typ wird für Installation oder Aktualisierung zur Laufzeit nicht unterstützt.",
  "error.reason.PLUGIN_URL_INVALID":
    "Die URL ist ungültig; sie muss http oder https verwenden.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "Der Digest verwendet einen nicht unterstützten Algorithmus.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "Das WASM-Artefakt des Plugins überschreitet die Grenze von 128 MiB.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Die zstd-Komprimierung für Plugins ist in dieses Ziel nicht einkompiliert.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Die zstd-Dekomprimierung für Plugins ist in dieses Ziel nicht einkompiliert.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Dieser Client unterstützt keinen Artefakt-Download.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "Die JPEG-Kodierung für den Cache ist nicht verfügbar.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "Die Kategorie darf höchstens 255 Byte lang sein und keine Steuerzeichen enthalten.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "Die Erkennung des Client-Routings wird nicht unterstützt.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Dieser Analysator unterstützt keine Auswahl von Disc-Titeln.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "Die Indexer-Konfiguration wurde nicht gefunden.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Die Indexer-Einstellungen haben sich während der Prüfung geändert; lade neu und versuche es erneut.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Für die Slug-Suche wurden mehrere Titel gefunden.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT": "Wähle einen Download-Client.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Dieser Analysator unterstützt keine Strukturdiagnose.",
  "error.reason.QUALITY_FILE_NOT_FOUND":
    "Die ausgewählte Datei wurde nicht gefunden.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "Die Bewertung der Datei ist fehlgeschlagen; die vorherige Bewertung wurde behalten.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "Die Eingaben für die Dateibewertung haben sich geändert; aktualisiere erneut.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND":
    "Die Mediendatei wurde nicht gefunden.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND":
    "Der Medientitel wurde nicht gefunden.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "Die Aktualisierung der Bewertung gehört einem anderen Benutzer.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "Die Warteschlange für Bewertungsaktualisierungen ist voll.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "Der Benutzer der Bewertungsaktualisierung existiert nicht mehr.",
  "error.reason.QUALITY_SEASON_NOT_FOUND":
    "Die ausgewählte Staffel wurde nicht gefunden.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Wähle zwischen 1 und 1000 Dateien, Staffeln oder Titeln.",
  "error.reason.QUALITY_TITLE_NOT_FOUND":
    "Der ausgewählte Titel wurde nicht gefunden.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "Die Suchergebnisse sind abgelaufen. Suche erneut.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "Die Release-Auswahl konnte nicht überprüft werden. Suche erneut.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Die Regel-Engine für Anfragen konnte nicht erstellt werden.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "Ein Pflichtfeld ist leer.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Eine Reservierung muss zwischen 1 und 3650 Tagen (zehn Jahren) liegen oder unbefristet sein.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Die Facette der Bibliothek passt nicht zur Facette des angefragten Mediums.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND":
    "Die Bibliothek wurde nicht gefunden.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "Du darfst die Entscheidung zu dieser Anfrage nicht lesen.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Medienanfragen müssen externe SMG-Kennungen enthalten.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "Eine ID der Medienanfrage ist erforderlich.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "Die Medienanfrage wurde nicht gefunden.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Diese Regel liest Angaben über bestimmte Personen, daher erfordert das Speichern die Berechtigung zur Rechteverwaltung. Bitte einen Administrator, sie zu speichern, oder formuliere die Regel ohne diese Angaben.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Eine Anfrage darf höchstens 16 Tags tragen.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "Die Regelauswertung ist fehlgeschlagen.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED":
    "Die Regel konnte nicht kompiliert werden.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "Die Regelprüfung ist fehlgeschlagen.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "Die Beispielbibliothek wurde nicht gefunden.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "Der Beispiel-Anfragende wurde nicht gefunden.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "Der Regelsatz für Anfragen wurde nicht gefunden.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Ein Tag darf höchstens 64 Zeichen lang sein.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Ein Tag enthält ein nicht unterstütztes Zeichen; verwende Buchstaben, Ziffern, '.', '_', '-' oder Leerzeichen.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "Das Tag darf nicht leer sein.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Ein Tag darf nicht mit dem reservierten Präfix 'scryer:' beginnen.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Automatische Regelpaket-Updates erfordern einen stabilen Patch auf der installierten Haupt-/Nebenversion.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Die Installation des mitgelieferten Regelpakets kollidierte mit einer anderen Änderung.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Das mitgelieferte TRaSH-Paket enthält keine Vorlagen.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Ungültiges mitgeliefertes TRaSH-Paket.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Das mitgelieferte TRaSH-Paket hat eine nicht unterstützte Identität oder ein nicht unterstütztes Schema.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Doppelte alte Sprachregeln können für diese Vorlage nicht übernommen werden.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Das Kopieren einer verfolgten Regel erfordert das Deaktivieren ihrer Quelle.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Zum Ausschalten der ursprünglichen Regel wird eine Regel benötigt, von der kopiert wird.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Aktivierte Vorlagen müssen eindeutige Mitglieder des ausgewählten Pakets sein.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "Beim Testen einer Filmregel kann keine Folge ausgewählt werden.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "Die Folge gehört nicht zu diesem Titel.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "Die Folge wurde nicht gefunden.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "Beim Testen einer Serien- oder Anime-Regel ist eine Folge erforderlich.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Die Regel-Engine konnte nicht erstellt werden.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Die Indexer-Sprachen sind für eine Bewertungsvorschau zu umfangreich.",
  "error.reason.RULE_INPUT_RETIRED":
    "Die Regel verwendet ein ausgemustertes Eingabefeld.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Diese Regel wird über eine Komforteinstellung verwaltet. Ändere die Einstellung, statt die Regel direkt zu bearbeiten.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Verwaltete TRaSH-Guides-Sprachpakete verwenden ihre vordefinierte Sprachrichtlinie und können nicht gefiltert werden.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Verwaltete oder verfolgte Regeln müssen vor dem Bearbeiten kopiert werden.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "Die Mediendatei deckt diese Folge nicht ab.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Diese Mediendatei wurde beim Titel nicht gefunden.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Nur eine aktivierte Regel darf eine exklusive Gruppe verwenden.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Dieses Regelpaket ist bereits installiert.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "Die Facette des Regelpakets ist ungültig.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Die Installation des Regelpakets kollidierte mit einer anderen Änderung.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "Doppelte Prioritätsvorlagen-ID im Regelpaket.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Die Einstellungen des Regelpakets verweisen auf eine unbekannte oder entfernte Vorlage.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "Doppelte Vorlagen-ID im Regelpaket.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "Ein Regelpaket-Update muss eine neuere Version sein.",
  "error.reason.RULE_PACK_UP_TO_DATE": "Das Regelpaket ist bereits aktuell.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "Version oder Digest des Regelpakets passten nicht zum überprüften Katalog-Release.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "Eine Vorschau kann eine Regel nicht gleichzeitig bearbeiten und kopieren.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Eine Vorschau erfordert entweder einen Entwurf oder einen gespeicherten Regelsatz.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "„Veröffentlicht am“ muss ein Zeitstempel nach RFC 2822 oder RFC 3339 sein.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "Der Release-Name ist für eine Bewertungsvorschau zu lang.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Regeln aus diesem Paket können nicht kopiert werden.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Mindestens ein Feld des Regelsatzes muss angegeben werden.",
  "error.reason.RULE_SET_NOT_FOUND": "Der Regelsatz wurde nicht gefunden.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "Der Regelsatz wird von keinem Regelpaket verfolgt.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "Die Größe in Byte darf nicht negativ sein.",
  "error.reason.RULE_SOURCE_INVALID": "Der Quelltext der Regel ist ungültig.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "Der Regelquelltext verwendet ausgemusterte Felder.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Eine gespeicherte Mediendatei wird nach ihrer eigenen Größe und ihren Listungsangaben bewertet; Größen- und Listungseingaben gelten nur für einen Release-Namen.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Ein Tag-Filter gilt nur für verwaltete Regelsätze.",
  "error.reason.RULE_TARGETS_PERSON":
    "Anfrageregeln können nicht auf eine Person zielen.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Der Test einer gespeicherten Regel darf keinen Entwurfs-, Bearbeitungs- oder Kopierkontext enthalten.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Teste entweder einen Release-Namen oder eine gespeicherte Mediendatei, nicht beides.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Ein Titel und entweder ein Release-Name oder eine gespeicherte Mediendatei sind erforderlich.",
  "error.reason.RULE_TITLE_REQUIRED": "Ein Titel ist erforderlich.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Diese Regel wird von einem Community-Paket verfolgt. Ändere ihre Einstellungen über das verfolgte Paket, damit Änderungen der Mitgliedschaft atomar bleiben, oder kopiere sie, um ihren Inhalt anzupassen.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Automatische Updates für das verfolgte Regelpaket sind deaktiviert.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "Das verfolgte Regelpaket hat sich geändert; lade neu und versuche es erneut.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "Das verfolgte Regelpaket wurde nicht gefunden.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "Eine verfolgte Regel fehlt.",
  "error.reason.RULE_VALIDATION_ERROR": "Fehler bei der Regelprüfung.",
  "error.reason.RULE_VALIDATION_FAILED": "Die Regelprüfung ist fehlgeschlagen.",
  "error.reason.RULE_VERSION_INVALID":
    "Die Version ist keine gültige semantische Version.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE":
    "Stimmen dürfen nicht negativ sein.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID":
    "Der Zeitplan des Skripts ist ungültig.",
  "error.reason.STANDBY_NOT_FOUND":
    "Dieser gespeicherte Kandidat existiert nicht mehr.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Dieser gespeicherte Kandidat ist nicht mehr verfügbar. Liste aktualisieren und erneut versuchen.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "Das gespeicherte Release konnte nicht eingereiht werden. Es bleibt für einen erneuten Versuch verfügbar.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Dieses Release steht auf der Sperrliste des Titels. Von der Sperrliste entfernen, um es einzureihen.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Dieses Release befindet sich bereits in der Download-Warteschlange.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Für diesen Titel läuft bereits eine Suche oder Einreihung. Erneut versuchen, sobald sie abgeschlossen ist.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "Für das Konto ist kein Passwort festgelegt.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Unbekannter Fähigkeitsanspruch des Akteurs.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "Admin ist durch SCRYER_DISABLE_DEFAULT_ADMIN deaktiviert; entferne diese Einstellung und starte neu, bevor du den Standardadministrator verwendest.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "Ein Admin-Passwort ist erforderlich.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET erfordert SCRYER_ADMIN_PASSWORD oder SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Ein Admin-Benutzername ist erforderlich.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN erfordert einen weiteren aktivierten lokalen Vollzugriffs-Administrator mit nutzbarem Passwort.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "„Anonymous“ ist für die Protokollzuordnung ohne Anmeldung reserviert.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Die Anmeldesitzung wurde ungültig gemacht.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Diese Sicherung ist verschlüsselt und erfordert ein Passwort.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Diese Sicherung enthält etwas anderes als Dateien und Ordner und kann daher nicht wiederhergestellt werden.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID": "Die Sicherung ist ungültig.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "Die Sicherung wurde nicht gefunden.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "Es ist nicht genug freier Speicherplatz vorhanden, um diese Sicherung zur Wiederherstellung zu entpacken.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "Die Sicherung wird noch erstellt.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "Die Tabellen der Sicherung passen nicht zu dem, was diese Scryer-Version wiederherstellen kann.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Diese Sicherung enthält mehr Einträge als eine Scryer-Sicherung und kann daher nicht wiederhergestellt werden.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "Das Prüfsummen-Manifest der Sicherung ist unvollständig.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Eine Prüfsumme der Sicherung stimmt nicht überein.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "Die Sicherung konnte nicht erstellt werden.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Unbekanntes Subjekt des Sicherungs-Downloads.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "Der Dateiname im Token für den Sicherungs-Download passt nicht zur Anfrage.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Ungültiges Token für den Sicherungs-Download.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Ungültige Art des Tokens für den Sicherungs-Download.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Das Subjekt des Tokens für den Sicherungs-Download passt nicht zum Akteur.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Das Subjekt des Tokens für den Sicherungs-Download ist leer.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Die Verschlüsselungsmetadaten der Sicherung sind ungültig.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "Der Export einer Sicherung erfordert einen konfigurierten Hauptschlüssel für die Verschlüsselung.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "Der Export einer Sicherung erfordert ein nicht leeres Passwort.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Ungültiger Dateiname der Sicherung.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Diese Formatversion der Sicherung wird nicht unterstützt.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "Das Manifest der Sicherung ist ungültig.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "Das Manifest der Sicherung fehlt.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Die Metadaten der Sicherung wurden nicht gefunden.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Der Pfad eines Sicherungsteils verlässt das Stammverzeichnis der Sicherung.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Der Pfad eines Sicherungsteils muss eine reguläre Datei sein.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Der Pfad eines Sicherungsteils ist nicht lesbar.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Für vollständige Sicherungen ist ein Sicherungspasswort erforderlich.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "Die Geheimnis-Nutzlast der Sicherung ist ungültig.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Die Geheimnis-Nutzlast der Sicherung fehlt.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "Der Bootstrap-Administrator hat keine nutzbaren Zugangsdaten.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Ein neuer Bootstrap-Administrator erfordert SCRYER_ADMIN_PASSWORD oder SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Der Anmeldestatus des aktuellen Benutzers kann nicht geändert werden.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Admin kann nicht erstellt werden, solange SCRYER_DISABLE_DEFAULT_ADMIN true ist.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Der aktuelle Benutzer kann nicht gelöscht werden.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Der Standard-Admin kann nicht gelöscht werden; deaktiviere stattdessen seine Anmeldung.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Der letzte Vollzugriffs-Administrator kann nicht gelöscht werden.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Der letzte Vollzugriffs-Administrator kann nicht herabgestuft werden.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Admin kann ohne einen weiteren nutzbaren Administrator nicht deaktiviert werden.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Der letzte nutzbare Vollzugriffs-Administrator kann nicht deaktiviert werden.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Admin kann nicht bereitgestellt oder ausgewählt werden, solange SCRYER_DISABLE_DEFAULT_ADMIN true ist.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Du kannst dir den Zugriff auf die Benutzer- oder Rechteverwaltung nicht selbst entziehen.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Du kannst deine eigenen Anmeldefaktoren nicht zurücksetzen.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Der Signaturschlüssel für Sicherungs-Downloads konnte für diesen Benutzer nicht ermittelt werden.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Der Signaturschlüssel für Release-Kandidaten konnte für diesen Benutzer nicht ermittelt werden.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Diese Anmeldeverbindung ist deaktiviert.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Diese Anmeldeverbindung ist nicht für die externe Anmeldung konfiguriert.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Für das externe Konto konnte kein Scryer-Benutzername vergeben werden.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Ungültige Zugangsdaten.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE":
    "Zugangsdaten nicht verfügbar.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "Das aktuelle Passwort ist falsch.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "Ungültiges aktuelles Passwort.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "Das aktuelle Passwort ist erforderlich.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Für die erneute Anmeldung ist das aktuelle Passwort erforderlich.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Der auffindbare Passkey hat sich während der Anmeldung geändert.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "Der auffindbare Passkey gehört nicht zum ermittelten Benutzer.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Der auffindbare Passkey wurde nicht gefunden.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Das Emby-Konto ist bereits verknüpft oder eingeladen.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Die Emby-Verbindung hat keine bestätigte Serveridentität.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Die Anmeldung über Emby Connect ist für diese Verbindung deaktiviert.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby-Einladungen erfordern einen gespeicherten Integrations-API-Schlüssel.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Für Emby-Einladungen muss ein Emby-Benutzer aus der Auswahl gewählt werden.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED":
    "Die Emby-Anmeldung ist fehlgeschlagen.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "Der Header der verschlüsselten Sicherung ist abgeschnitten.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "Der Metadaten-Header der verschlüsselten Sicherung ist abgeschnitten.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Die Metadaten der verschlüsselten Sicherung sind abgeschnitten.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "Die Nutzlastlänge der verschlüsselten Sicherung ist ungültig.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "Die Nutzlastlänge der verschlüsselten Sicherung ist abgeschnitten.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "Die Nutzlast der verschlüsselten Sicherung ist abgeschnitten oder ungültig.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Diese Version der verschlüsselten Sicherung wird nicht unterstützt.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Extern verwaltete Benutzer können kein Scryer-Passwort festlegen.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "Das externe Konto ist deaktiviert.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "Das externe Konto ist deaktiviert und muss von einem Administrator repariert werden.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Das externe Konto wurde nicht gefunden.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "Das externe Konto ist nicht eingeladen.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Der nächste Sicherungstag konnte nicht berechnet werden.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Die Sicherung konnte nicht entschlüsselt werden: falsches Passwort oder beschädigte Daten.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Der Verschlüsselungsschlüssel der Sicherung konnte nicht aus dem Passwort abgeleitet werden.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Die Anmeldung mit auffindbarem Passkey konnte nicht abgeschlossen werden.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Die Passkey-Anmeldung konnte nicht abgeschlossen werden.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Die Passkey-Registrierung konnte nicht abgeschlossen werden.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Die Anmeldung mit auffindbarem Passkey konnte nicht zugeordnet werden.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Die konfigurierte lokale Sicherungszeit konnte nicht ermittelt werden.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Die Anmeldung mit auffindbarem Passkey konnte nicht gestartet werden.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Die Passkey-Anmeldung konnte nicht gestartet werden.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Die Passkey-Registrierung konnte nicht gestartet werden.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Das Jellyfin-Konto ist bereits verknüpft oder eingeladen.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Die Autorisierung der Jellyfin-Verbindung hat sich geändert.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Die Jellyfin-Verbindung ist nicht verfügbar.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Ungültige Jellyfin-Zugangsdaten.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Für Jellyfin-Einladungen muss ein Jellyfin-Benutzer aus der Auswahl gewählt werden.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Jellyfin-Einladungen erfordern einen gespeicherten Jellyfin-API-Schlüssel, damit Scryer die unveränderliche Benutzer-ID ermitteln kann.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Die Autorisierung der Jellyfin-Verknüpfung hat sich geändert.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "Die Jellyfin-Benutzer-ID ist ungültig.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Die Überprüfung des Jellyfin-Benutzers ist fehlgeschlagen.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Die letzte externe Anmeldung kann ohne lokales Passwort oder Passkey nicht getrennt werden.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "Die Anmeldebestätigung wurde bereits verwendet.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "Die Anmeldebestätigung ist abgelaufen.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "Die Anmeldebestätigung wurde ungültig gemacht.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "Die Anmeldebestätigung ist nicht verfügbar.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "Der Benutzer der Anmeldebestätigung ist nicht verfügbar.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Fehlerhaftes Token für den Sicherungs-Download.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Fehlerhaftes Token.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Eine manuelle Sicherung läuft bereits.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "Das neue Passwort muss sich vom temporären Passwort unterscheiden.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Dieser Anmeldeanbieter ist für diesen Zweck nicht aktiviert.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "Der OAuth-Client ist nicht verfügbar.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "Die OAuth-Berechtigung ist für die Jellyfin-Verknüpfung nicht geeignet.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth-Tokens können keine Akteursfähigkeiten tragen.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth-Tokens können keine App-Berechtigungen tragen.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Ungültige Claims im OAuth-Token.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "Die Passkey-Anmeldung ist nicht konfiguriert.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Ungültige Antwort-Nutzlast der Passkey-Anmeldung.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "Die Passkey-Anmeldung ist nicht verfügbar, solange die Formularanmeldung deaktiviert ist.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "Die Passkey-Challenge gehört nicht zum aktuellen Benutzer.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Die Passkey-Challenge gehört nicht zu dieser Anmeldebestätigung.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "Die Passkey-Challenge ist abgelaufen.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "Die Passkey-Challenge ist an keinen Akteur gebunden.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "Die Passkey-Challenge ist kein Anmeldevorgang.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "Die Passkey-Challenge wurde nicht gefunden.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "Die Passkey-Challenge ist kein Registrierungsvorgang.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "Die Sitzung der Passkey-Challenge wurde ungültig gemacht.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "Die Passkey-Challenge hat einen Anmeldevorgang gespeichert.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "Die Passkey-Challenge hat einen Registrierungsvorgang gespeichert.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "Die Passkey-Challenge hat einen unerwarteten Anmeldezweck.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "Die Passkey-Challenge hat einen unerwarteten Registrierungszweck.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Der Passkey hat sich während der Anmeldung geändert.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "Der Passkey gehört nicht zum Benutzer der Challenge.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Der Passkey gehört nicht zu dieser Anmeldebestätigung.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Ein Passkey mit dieser Credential-ID ist bereits registriert.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Der Passkey wurde nicht gefunden.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "Der Passkey-Faktor ist nicht mehr verfügbar.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "Die Challenge zur erneuten Passkey-Anmeldung gehört einem anderen Benutzer.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Die erneute Anmeldung per Passkey ist für dieses Konto nicht verfügbar.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Ungültige Antwort-Nutzlast der Passkey-Registrierung.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Ungültige Claims im Token für die Passwortänderung.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Nicht unterstützte Version des Passwort-Hashes.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "Das Passwort muss mindestens {{minLength}} Zeichen lang sein.",
  "error.passwordLengthRequirement":
    "Das Passwort erfüllt die konfigurierte Längenanforderung nicht.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Die erneute Anmeldung per Passwort ist für dieses Konto nicht verfügbar.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Ein Passwort ist erforderlich.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Das Plex-Konto ist bereits verknüpft oder eingeladen.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Für Plex-Einladungen muss ein Plex-Benutzer aus der Auswahl gewählt werden.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Plex-Einladungen erfordern ein gespeichertes Plex-Token, damit Scryer die unveränderliche Benutzer-ID ermitteln kann.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Bevor Plex zur Anmeldung verwendet werden kann, muss ein Plex-Server gesucht werden.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "Das vorbereitete Sicherungsverzeichnis enthält einen nicht unterstützten Eintrag.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "Die Anmeldung von recovery-admin wird über die Umgebung verwaltet.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "Der Benutzer recovery-admin wird extern verwaltet und kann nicht für die lokale Anmeldung repariert werden.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "Der Release-Kandidat ist abgelaufen; suche erneut.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Das Token des Release-Kandidaten hat einen leeren Folgengruppen-Bereich.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Ungültige Art des Release-Kandidaten-Tokens.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Dem Token des Release-Kandidaten fehlt die Bereichs-ID der Sammlung.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Dem Token des Release-Kandidaten fehlt die Bereichs-ID der Folge.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Dem Token des Release-Kandidaten fehlt die Bereichs-ID der Folgengruppe.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Dem Token des Release-Kandidaten fehlt die Bereichs-ID des Serienfilms.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Das Token des Release-Kandidaten erfordert einen Quellhinweis.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Das Token des Release-Kandidaten erfordert einen Quelltitel.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "Der Bereich des Release-Kandidaten-Tokens passt nicht zur Anfrage.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Das Subjekt des Release-Kandidaten-Tokens passt nicht zum Akteur.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "Der Titel des Release-Kandidaten-Tokens passt nicht zur Anfrage.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Das Token des Release-Kandidaten hat einen unbekannten Bereich.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "Das Release meldet weniger Seeder als das Minimum für diesen Indexer.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "Der angeforderte Faktor für die Anmeldebestätigung ist nicht verfügbar.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "Der Benutzername recovery-admin ist für die Wiederherstellung der Instanz reserviert.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Eingeschränkte Anmeldetokens können keine Akteursfähigkeiten tragen.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME kollidiert mit einem vorhandenen Benutzernamen; verwende genau dessen gespeicherte Schreibweise.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME muss einen nicht reservierten lokalen Administrator bezeichnen.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "Das ausgewählte Bootstrap-Konto muss bereits ein aktivierter lokaler Vollzugriffs-Administrator sein; verwende bei Aussperrungen die Wiederherstellung.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Der ausgewählte Emby-Benutzer wurde auf dem konfigurierten Server nicht gefunden.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Der ausgewählte Jellyfin-Benutzer wurde auf dem konfigurierten Server nicht gefunden.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "Der ausgewählte Plex-Benutzer wurde im konfigurierten Konto nicht gefunden.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "Die Sitzungsdauer muss zwischen 1 und 365 Tagen liegen.",
  "error.reason.SECURITY_TOKEN_INVALID": "Ungültiges Token.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Das Subjekt des Tokens existiert nicht mehr.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN":
    "Unbekanntes Subjekt des Tokens.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP ist bereits aktiviert.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "Die TOTP-Abfrage ist abgelaufen oder existiert nicht. Melde dich erneut an.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "Die TOTP-Einrichtungs-Challenge ist abgelaufen.",
  "error.reason.SECURITY_USERNAME_REQUIRED":
    "Ein Benutzername ist erforderlich.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS":
    "Dieser Benutzer existiert bereits.",
  "error.reason.SECURITY_USER_NOT_FOUND": "Der Benutzer wurde nicht gefunden.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Ändere dein eigenes Passwort in deinem Profil, nicht in der Benutzerverwaltung.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "Ungültiger v2-Passwort-Hash.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "Die Verbindung der bestätigten externen Identität passte nicht zur angeforderten Verbindung.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "Der Anbieter der bestätigten externen Identität passte nicht zum angeforderten Anbieter.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "Du hast keine Berechtigung für diese Aktion.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Der abgeschlossene Download wurde nicht gefunden.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "Dem Download-Client ist ein Proxy zugewiesen, der deaktiviert ist.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Eine Element-ID des Download-Clients ist erforderlich.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Dieser Download-Client nutzt einen Proxy, den es nicht mehr gibt. Wähle einen anderen Proxy für ihn.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "Du hast keinen Zugriff auf diese Bibliothek.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Ein Wartungsvorgang läuft.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG hat keine Metadaten für diesen Film geliefert.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "Eine Titelidentität ist erforderlich.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "Titel-IDs müssen positiv sein.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "Das Abfrageintervall der Beschaffung muss mindestens 1 Sekunde betragen.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Schwellenwerte der Beschaffung dürfen nicht negativ sein.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "Das Durchlaufintervall der Beschaffung muss mindestens 1 Sekunde betragen.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Anime-spezifische Einstellungen erfordern eine Anime-Bibliothek.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Anime-spezifische Einstellungen erfordern den Bereich Anime.",
  "wanted.standby": "Reserve · {{count}}",
  "wanted.standbyTooltip":
    "{{count}} gespeicherte Kandidaten werden versucht, falls der aktuelle Grab fehlschlägt.",
  "wanted.standbyScopeNote":
    "Zählt Zeilen dieses Bereichs; Staffelpakete werden bei der Ankerepisode der Staffel gezählt.",
  "wanted.loadingStandby": "Gespeicherte Kandidaten werden geladen…",
  "wanted.standbyCandidates": "Reservekandidaten · {{count}}",
  "wanted.downloadStandby": "Herunterladen",
  "wanted.downloadStandbyLabel": "{{name}} herunterladen",
  "wanted.standbyConflictTitle": "Downloads bereits aktiv",
  "wanted.standbyConflictDescription":
    "{{name}} neben diesen Downloads einreihen oder sie abbrechen und stattdessen diesen einreihen.",
  "wanted.standbyQueue": "Einreihen",
  "wanted.standbyQueuedRefreshFailed":
    "Das Release wurde eingereiht, aber die Liste konnte nicht aktualisiert werden. Seite neu laden, um den aktuellen Status zu sehen.",
  "wanted.standbyCancelAndQueue": "Abbrechen und einreihen",
  "wanted.standbyQueuedCancelFailed":
    "Das Release wurde eingereiht, aber {{count}} kollidierende Downloads konnten nicht abgebrochen werden und laufen weiter.",
  "wanted.standbyRank": "Rang {{rank}}",
  "wanted.standbyIndexer": "Indexer",
  "wanted.standbySize": "Größe",
  "wanted.standbySeeders": "Seeder",
  "wanted.standbyScore": "Punktzahl",
  "wanted.standbyAge": "Alter",
  "wanted.seasonPack": "Staffelpaket",
  "wanted.noStandbyCandidates": "keine Reservekandidaten",
  "settings.oauthJellyfinCallbackCopied": "Jellyfin-Callback-URL kopiert.",
  "settings.oauthClientIdCopied": "OAuth-Client-ID kopiert.",
  "status.copyFailedSelected":
    "Kopieren fehlgeschlagen. Der Text ist markiert; Strg+C oder ⌘C drücken.",
  "status.copyFailed":
    "Kopieren fehlgeschlagen: Der Browser hat den Zugriff auf die Zwischenablage verweigert.",
  "pendingImports.conflict.returnToConflicts": "Zurück zu den Ordnerkonflikten",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Diese Ordnerumbenennung würde eine zusätzliche Filmdatei außerhalb des Titelordners zurücklassen. Behalte den Ordnernamen bei oder verschiebe den Titel samt seinen zusätzlichen Dateien, bevor du umbenennst.",
  "pendingImports.conflict.taskMissing":
    "Diese Lösungsaufgabe ist nicht mehr verfügbar. Prüfe unter Aktivität die zugehörigen Speicherort-Vorgänge oder schließe diese Fortschrittsanzeige.",
  "pendingImports.conflict.hideProgress": "Fortschritt ausblenden",
  "pendingImports.conflict.showFiles": "Dateien anzeigen",
  "pendingImports.conflict.sampledFiles":
    "Es wird nur eine Auswahl der Pfade angezeigt; die Zählungen umfassen alle Dateien.",
  "pendingImports.conflict.ownershipHelp":
    "Dieser Titel besitzt bereits {{folder}}. Sieh dir „Alle übernehmen“ oder „Einen behalten“ in der Vorschau an, um seine Ordner zu bereinigen, oder nutze „Zuordnung korrigieren“, wenn dieser Ordner zu einem anderen Titel gehört.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Wähle offene Ordnerkonflikte zum Lösen aus.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Ein ausgewählter Konflikt existiert nicht mehr. Lade die Seite neu.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Dieser Konflikt kann mit diesem Ablauf nicht gelöst werden.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Eine Konfliktdatei oder ein Konfliktordner existiert nicht mehr. Stelle den Zugriff wieder her oder scanne die Bibliothek erneut.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "Ein Konfliktordnerpfad verweist auf eine Datei statt auf ein Verzeichnis.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer hat keine Berechtigung, eine Konfliktdatei oder einen Konfliktordner zu lesen.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "Eine Konfliktdatei oder ein Konfliktordner konnte nicht gelesen werden. Prüfe den Speicherzugriff und aktualisiere die Vorschau.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "Die Konfliktvorschau konnte nicht erstellt werden. Aktualisiere die Vorschau und prüfe die Serverprotokolle, falls es weiterhin fehlschlägt.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} können nicht gelöst werden und werden übersprungen.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Ein Ordner liegt außerhalb der zulässigen Stammordner oder kann nicht sicher angesprochen werden.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "Die Ordnerzuordnung hat sich geändert. Aktualisiere die Vorschau.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "Die zum Lösen dieses Konflikts benötigten Medien fehlen.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Dateien oder Ordnerzuordnung haben sich geändert. Aktualisiere die Vorschau vor dem Anwenden.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Bestätige die aufgeführten endgültigen Löschungen, bevor du fortfährst.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Eine Datei hat sich seit der Vorschau geändert. Aktualisiere die Vorschau.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "Das Papierkorbziel ist nicht verfügbar. Stelle den Zugriff wieder her und versuche es erneut.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "Ein Konfliktordner enthält einen Film, der einen anderen Titel nennt. Verschiebe jeden Film in einen eigenen Ordner und aktualisiere dann die Vorschau.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Dieser Titel ist in Teile aufgeteilt, daher würde das Behalten einer Datei die anderen entfernen. Verwende stattdessen „Alle übernehmen“.",
  "pendingImports.conflict.select": "Konflikt auswählen",
  "pendingImports.conflict.adoptAll": "Alle übernehmen",
  "pendingImports.conflict.keepOne": "Einen behalten",
  "pendingImports.conflict.title": "Ordnerkonflikte lösen",
  "pendingImports.conflict.policy": "Medienrichtlinie",
  "pendingImports.conflict.leftovers": "Verbleibende Dateien",
  "pendingImports.conflict.preserveAll": "Alle Dateien behalten",
  "pendingImports.conflict.mediaOnly": "Nur Mediendateien behalten",
  "pendingImports.conflict.preview": "Vorschau aktualisieren",
  "pendingImports.conflict.sampled":
    "Dies ist eine Stichprobe. Die Zählungen umfassen die gesamte Auswahl.",
  "pendingImports.conflict.titleColumn": "Titel",
  "pendingImports.conflict.primary": "Hauptdatei",
  "pendingImports.conflict.moveBytes": "Zu verschieben",
  "pendingImports.conflict.recycleBytes": "In den Papierkorb",
  "pendingImports.conflict.leftoverFiles": "Verbleibende Dateien",
  "pendingImports.conflict.renamedFiles": "{{count}} umbenannt",
  "pendingImports.conflict.filesBytes": "{{count}} Dateien · {{bytes}}",
  "pendingImports.conflict.apply": "Lösung anwenden",
  "pendingImports.conflict.permanentTitle": "Dateien endgültig löschen?",
  "pendingImports.conflict.permanentDescription":
    "Es ist kein Papierkorb eingerichtet. Die {{count}} Dateien aus der Vorschau ({{bytes}}) werden endgültig gelöscht. Dies kann nicht rückgängig gemacht werden.",
  "pendingImports.conflict.permanentConfirm": "Endgültig löschen",
  "pendingImports.conflict.previewFailed":
    "Für diese Konflikte konnte keine Vorschau erstellt werden. Versuche es erneut.",
  "pendingImports.conflict.applyFailed":
    "Die Konfliktlösung konnte nicht gestartet werden. Aktualisiere die Vorschau und versuche es erneut.",
  "pendingImports.conflict.progress":
    "{{settled}} von {{total}} Konflikten gelöst; {{failed}} fehlgeschlagen.",
  "pendingImports.conflict.completed":
    "Lösung abgeschlossen: {{settled}} von {{total}} gelöst; {{failed}} fehlgeschlagen.",
  "pendingImports.conflict.progressUnavailable":
    "Der Fortschritt ist vorübergehend nicht verfügbar. Die Hintergrundaufgabe kann weiterlaufen; prüfe Aktivität.",
  "pendingImports.conflict.operation": "Vorgang {{id}} anzeigen",
  "pendingImports.conflict.selectPage": "Konflikte auf dieser Seite auswählen",
  "pendingImports.conflict.selected": "{{count}} ausgewählt",
  "pendingImports.conflict.selectedConflicts":
    "{{count}} davon sind Ordnerkonflikte",
  "pendingImports.conflict.resolveSelected": "Ausgewählte lösen",
  "move.operationType.FOLDER_CONSOLIDATION": "Ordnerzusammenführung",
  "move.operationType.FOLDER_KEEP_ONE": "Einen Ordner behalten",
  "settings.copyVerificationTitle": "Kopierprüfung",
  "settings.copyVerificationScope":
    "Gilt für Importe aus Download-Clients sowie für Bibliotheks- und Stammordner-Verschiebungen. „Schnell“ ist die Standardeinstellung. Wähle „Vollständig“, wenn du von einem Datenträger wegziehst, den du löschen willst.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Die Mediendatei konnte nicht überprüft werden und kann daher keine vorhandene Bibliotheksdatei ersetzen.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Diese Wiedergabeliste oder Begleitdatei muss überprüft werden, da sie von anderen Dateien abhängen kann.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Die Mediendatei konnte nicht gelesen werden. Prüfe den Zugriff auf die Quelle und versuche es erneut.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "Die Medienstruktur ist fehlerhaft. Prüfe die Quelldatei vor dem Import.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "Die Mediendatei ist verschlüsselt und konnte nicht überprüft werden.",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Diese Datei ist für den Titel als fehlerhaft markiert und wurde daher nicht importiert.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "Die fehlerhaften Dateien des Titels konnten nicht geprüft werden, daher wartet der Import auf eine Überprüfung.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer kann keine Verbindung zum Metadaten-Gateway herstellen, da Ihre Systemuhr um mehr als 5 Minuten abweicht. Synchronisieren Sie Ihre Systemuhr und starten Sie Scryer neu.",
  "initialAuth.title": "Zugriff auf Scryer einrichten",
  "initialAuth.description":
    "Lege vor dem Fortfahren fest, ob diese Instanz eine Anmeldung erfordert.",
  "initialAuth.choose": "Wie sollen Personen auf Scryer zugreifen?",
  "initialAuth.passwordMode": "Administratorpasswort verlangen",
  "initialAuth.noAuthMode": "Ohne Authentifizierung fortfahren",
  "initialAuth.environment":
    "Deine Startumgebung schränkt den verfügbaren Authentifizierungsmodus ein.",
  "initialAuth.admin":
    "Lege das Passwort für admin fest. Verwende mindestens {{minLength}} Zeichen.",
  "initialAuth.password": "Neues Passwort",
  "initialAuth.confirm": "Passwort bestätigen",
  "initialAuth.mismatch": "Die Passwörter stimmen nicht überein.",
  "initialAuth.acknowledge":
    "Mir ist bewusst, dass jeder, der diese Instanz ohne Authentifizierung erreichen darf, als Administrator handeln kann. Bestehende Netzwerkbeschränkungen gelten weiterhin.",
  "initialAuth.networkHeading": "Wer kann Scryer erreichen?",
  "initialAuth.networkLocal": "Nur dieser Computer",
  "initialAuth.networkLocalBody": "Erreichbar unter localhost.",
  "initialAuth.networkOther": "Andere Computer können mit Scryer kommunizieren",
  "initialAuth.networkOtherBody":
    "Andere Geräte in deinem Netzwerk können Scryer erreichen. Wird nach einem Neustart wirksam.",
  "initialAuth.networkContainer":
    "Der Netzwerkzugriff hängt von den Ports ab, die dein Container veröffentlicht.",
  "initialAuth.networkEnvironment":
    "Diese Installation legt Scryers Adresse mit SCRYER_BIND fest.",
  "initialAuth.noAuthNetworkWarning":
    "Ohne Authentifizierung erhält jeder in deinem Netzwerk, der Scryer erreichen kann, vollen Administratorzugriff, und nicht authentifizierter Zugriff von anderen Computern ist veraltet. Wenn andere Computer Scryer nutzen sollen, wähle stattdessen „Administratorpasswort verlangen“.",
  "initialAuth.restartTitle": "Scryer neu starten",
  "initialAuth.restartBody":
    "Die Einrichtung ist gespeichert. Andere Computer können Scryer nach dem Neustart erreichen.",
  "initialAuth.restartNow": "Jetzt neu starten",
  "initialAuth.restartLater": "Später neu starten",
  "initialAuth.restarting": "Scryer wird neu gestartet…",
  "initialAuth.restartUnreachable":
    "Scryer hat seit 45 Sekunden nicht geantwortet. Prüfe die Serverausgabe und lade diese Seite dann neu.",
  "initialAuth.code": "Einrichtungscode",
  "initialAuth.codeHelp":
    "Den Einmalcode findest du in der Serverkonsole oder in der Container- bzw. Dienstausgabe. Öffne auf dem Desktop logs/console.log im Datenordner von Scryer. Ein Neustart von Scryer ersetzt den Code.",
  "initialAuth.continue": "Passwort speichern und fortfahren",
  "initialAuth.continueWithout":
    "Ohne Authentifizierung bestätigen und fortfahren",
  "initialAuth.saving": "Wird gespeichert…",
  "initialAuth.loadFailed":
    "Der Status der Authentifizierungseinrichtung konnte nicht geladen werden. Versuche es erneut, um fortzufahren.",
  "initialAuth.retry": "Erneut versuchen",
  "initialAuth.saveFailed":
    "Die Authentifizierungseinrichtung konnte nicht gespeichert werden.",
  "initialAuth.required":
    "Schließe die Authentifizierungseinrichtung ab, bevor du fortfährst.",
  "initialAuth.alreadyCompleted":
    "Die Authentifizierungseinrichtung wurde bereits abgeschlossen. Aktualisiere die Seite, um fortzufahren.",
  "initialAuth.replaceRequired":
    "Melde dich mit dem temporären Administratorpasswort an und ersetze es.",
  "initialAuth.invalidCode":
    "Gib den Einrichtungscode aus der Serverkonsole ein oder, auf dem Desktop, aus logs/console.log im Datenordner von Scryer.",
  "initialAuth.rateLimited":
    "Zu viele falsche Einrichtungscodes. Warte eine Minute und versuche es erneut.",
  "initialAuth.modeConflict":
    "Diese Auswahl steht im Widerspruch zur Startumgebung oder zum angegebenen Passwort.",
  "initialAuth.acknowledgeRequired":
    "Bestätige, dass du ohne Authentifizierung fortfahren möchtest.",
  "initialAuth.sessionExpired":
    "Diese temporäre Sitzung ist abgelaufen. Melde dich erneut an, um fortzufahren.",
  "initialAuth.replacementTitle": "Neues Passwort wählen",
  "initialAuth.replacementDescription":
    "Für die Anmeldung wurde ein temporäres Administratorpasswort verwendet. Ersetze es durch ein anderes Passwort, das nur du kennst.",
  "initialAuth.showPasswords": "Passwörter anzeigen",
  "initialAuth.signOut": "Abmelden",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "Das externe Konto konnte nicht verknüpft werden.",
  "error.reason.CATALOG_TAG_INVALID": "Der Titel-Tag ist ungültig.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Gib eine IP-Adresse wie 127.0.0.1 oder 192.168.1.20 ohne Port ein.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "SCRYER_BIND legt Scryers Adresse in dieser Installation fest, daher kann sie hier nicht geändert werden.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Wähle eine Adresse oder den Standard, nicht beides.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer verwendet diese Netzwerkeinstellung bereits, daher ist kein Neustart nötig.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer kann sich hier nicht selbst neu starten. Starte es auf dieselbe Weise neu, wie du es gestartet hast.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "Der Katalog der Verzögerungsprofile ist ungültig.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "Die Richtlinie für vertrauenswürdige Proxys ist ungültig.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "Das Seeding-Profil ist ungültig.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "Der Plugin-Deskriptor ist mit diesem SDK nicht kompatibel.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "Der Plugin-Deskriptor fordert ungültige Host-Berechtigungen an.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "API-Schlüssel werden für WebSocket-Verbindungen nicht unterstützt.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Für nicht authentifizierten WebSocket-Zugriff ist ein Nachweis des Scryer-Webclients erforderlich.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Ein zulässiger Hostname ist ungültig. Gib bis zu 64 Hostnamen ohne Schema, Port oder Pfad ein.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "In dieser Liste fehlt der Hostname, den diese Seite verwendet, daher würde das Speichern diese Seite aussperren. Füge diesen Namen zuerst hinzu.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Füge einen vertrauenswürdigen Proxy hinzu, bevor du weitergeleiteten Adressen nur von vertrauenswürdigen Proxys vertraust.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Scryer wurde über einen Hostnamen erreicht, der nicht in der Liste der zulässigen Hostnamen steht.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "Die Artefakt-URL verweist auf ein privates oder anderweitig verbotenes Ziel.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "Der Artefakt-Host konnte nicht aufgelöst werden.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "Die Indexer-Kategorie passt nicht zum Inhalt des Releases.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Scene-Untertitel werden noch vorbereitet",
  "importHistory.skipReason.ALREADY_IMPORTED": "Bereits importiert",
  "importHistory.skipReason.DUPLICATE_FILE": "Doppelte Datei",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Durch eine Nach-Download-Regel blockiert",
  "importHistory.skipReason.POLICY_MISMATCH":
    "Entspricht nicht der Importrichtlinie",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "Titelidentität konnte nicht ermittelt werden",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "Episode konnte nicht erkannt werden",
  "importHistory.skipReason.NO_VIDEO_FILES": "Keine Videodateien gefunden",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "Download enthält unerwünschte ausführbare Dateien",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "Download läuft noch",
  "importHistory.skipReason.SOURCE_CHANGED":
    "Quelle hat sich nach der Prüfung geändert",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "Quelle ist vorübergehend nicht verfügbar",
  "importHistory.skipReason.DISK_FULL": "Nicht genügend Speicherplatz",
  "importHistory.skipReason.PERMISSION_DENIED": "Zugriff verweigert",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Archivpasswort erforderlich",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Archiv-Entpacker erforderlich",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Zeitüberschreitung beim Entpacken des Archivs",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "Entpacken des Archivs ist blockiert, bis du es erneut versuchst",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "Titelordner erfordert Aufmerksamkeit",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "Der Listenanbieter hat um weniger Anfragen gebeten.",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "Der Listenanbieter war nicht erreichbar.",
  "error.reason.LIST_SOURCE_FAILED":
    "Der Anbieter hat keine lesbare Liste zurückgegeben.",
  "error.fallback.accountSecurityVerificationFailed":
    "Die Überprüfung der Kontosicherheit ist fehlgeschlagen.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Die verbundene App konnte nicht widerrufen werden.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Verbundene Apps konnten nicht geladen werden.",
  "error.fallback.connectionFailed": "Verbindung fehlgeschlagen",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Verbindung erfolgreich, aber die Prowlarr-Erkennung konnte nicht gestartet werden",
  "error.fallback.connectionTestFailed": "Verbindungstest fehlgeschlagen",
  "error.fallback.embyConnectTestFailed": "Emby-Connect-Test fehlgeschlagen",
  "error.fallback.failedToCompleteSetup":
    "Einrichtung konnte nicht abgeschlossen werden",
  "error.fallback.failedToCreateLibrary":
    "Bibliothek konnte nicht erstellt werden",
  "error.fallback.failedToFinalizeImport":
    "Import konnte nicht abgeschlossen werden",
  "error.fallback.failedToLoadImportActivity":
    "Importaktivität konnte nicht geladen werden.",
  "error.fallback.failedToLoadImportProgress":
    "Importfortschritt konnte nicht geladen werden",
  "error.fallback.failedToLoadPreview": "Vorschau konnte nicht geladen werden",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Status der Prowlarr-Erkennung konnte nicht geladen werden",
  "error.fallback.failedToLoadQueue":
    "Warteschlange konnte nicht geladen werden.",
  "error.fallback.failedToLoadWarmupProgress":
    "Fortschritt des Aufwärmens konnte nicht geladen werden",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Prowlarr-Erkennung konnte nicht neu gestartet werden",
  "error.fallback.failedToSave": "Speichern fehlgeschlagen",
  "error.fallback.failedToUpdateFacetVisibility":
    "Die angezeigten Medientypen konnten nicht aktualisiert werden.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Sponsor-Einstellung konnte nicht aktualisiert werden.",
  "error.fallback.importFailed": "Import fehlgeschlagen",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "Das Ergebnis des Erstellens ist unklar. Lade die OAuth-Anwendungen neu, bevor du es erneut versuchst.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Diese OAuth-Anfrage hat einen ungültigen Client oder eine ungültige Weiterleitungs-URI.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Diese Integration konnte nicht autorisiert werden.",
  "error.fallback.unableToCancelImport":
    "Import konnte nicht abgebrochen werden.",
  "error.fallback.unableToCreateAPIKey":
    "API-Schlüssel konnte nicht erstellt werden.",
  "error.fallback.unableToDeleteOAuthApplication":
    "OAuth-Anwendung konnte nicht gelöscht werden.",
  "error.fallback.unableToLoadAPIKeys":
    "API-Schlüssel konnten nicht geladen werden.",
  "error.fallback.unableToLoadOAuthApplications":
    "OAuth-Anwendungen konnten nicht geladen werden.",
  "error.fallback.unableToRevokeAPIKey":
    "API-Schlüssel konnte nicht widerrufen werden.",
  "error.fallback.unableToSaveOAuthApplication":
    "OAuth-Anwendung konnte nicht gespeichert werden.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Eine andere Suche läuft. Warte, bis sie fertig ist, oder brich sie ab, bevor du diese Suche startest.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "Die Weiterleitungen des Download-Artefakts haben ihr Limit ausgeschöpft.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Das Download-Artefakt hat das Weiterleitungslimit überschritten.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "Die Weiterleitung des Download-Artefakts bildete eine Schleife.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Weiterleitungen von Download-Artefakten müssen HTTP(S)- oder Magnet-URLs verwenden.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "Artefakt-Download wird nicht unterstützt: Es ist kein Indexer-Artefaktauflöser angebunden.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "Die automatische Suche erfordert einen Titel.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "Die automatische Suche erfordert einen Titel und kann kein gesuchtes Element auswählen.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "Das Bandbreitenlimit muss null oder größer sein.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "Die kanonische Download-Übermittlung erfordert eine Download-ID.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "Client-ID ist erforderlich.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Verbindungstests werden für diesen Download-Client-Typ nicht unterstützt.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "Das Weiterleitungsziel des Download-Artefakts war ungültig.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "Bei der Weiterleitung des Download-Artefakts fehlte das Ziel.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "Das Release hat kein abrufbares Download-Artefakt.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "Die Download-URL wurde aufgelöst, aber das Ergebnis war keine NZB, keine Magnet-URI und keine Torrent-Datei.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "Die URL des Download-Artefakts ist ungültig.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "Der Download-Client hat keine gültige Basis-URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Ungültiges Konfigurations-JSON des Download-Clients.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Die Konfiguration des Download-Clients wurde nicht gefunden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd braucht einen API-Schlüssel oder einen Benutzernamen und ein Passwort.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "Der Download-Client ist deaktiviert.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Basis-URL kann nicht aus der Konfiguration ermittelt werden – Host ist erforderlich.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "Das Element im Download-Client wurde nicht gefunden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "Der Download-Client wurde nicht gefunden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Für diesen Typ ist kein Download-Client eingerichtet.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Dieser Download-Client-Typ wird nicht unterstützt.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Der Download-Client fehlt oder ist deaktiviert.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Mindestens ein Konfigurationsfeld des Download-Clients muss angegeben werden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "Die URL darf keine eingebetteten Zugangsdaten enthalten.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "Die URL muss einen Host enthalten.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "Ungültige URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "Die URL muss http oder https verwenden.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "Der HTTP-Downloader benötigt einen absoluten Pfad für das Download-Verzeichnis.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "Das Download-Verzeichnis ist kein Verzeichnis.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "Das Download-Verzeichnis ist nicht beschreibbar.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "Der HTTP-Downloader benötigt ein Download-Verzeichnis.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "Das Download-Verzeichnis ist nicht erreichbar.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "Ein Download kann nicht pausiert werden.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "Ein Download kann nicht fortgesetzt werden.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "Die per Proxy weitergeleitete Download-URL passt nicht zum zugewiesenen Indexer-Ursprung.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "Der zugewiesene Proxy des Download-Clients ist deaktiviert.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "Der Download-Proxy wurde nicht gefunden.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "Der ausgewählte Download-Client kommt nicht mehr infrage. Aktualisiere das Routing und versuche es erneut.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "Die Download-Quelle muss eine NZB-URL sein.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Zum Einreihen eines Downloads ist ein Quellhinweis erforderlich.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Die Download-Übermittlung wurde nicht gefunden.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "Ungültiger Episodenwert.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Weiterleitungen von Download-Artefakten müssen HTTP(S)-URLs verwenden.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Dieser Download wurde bereits an den HTTP-Downloader übermittelt.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "Der HTTP-Download wurde nicht gefunden.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "Die Warteschlange des HTTP-Downloaders ist nicht beschreibbar.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "Die Warteschlange des HTTP-Downloaders kann nicht geprüft werden.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Eine Einstellung des HTTP-Downloaders liegt außerhalb ihres zulässigen Bereichs.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Nicht unterstützter Bereich für die ID-Suche.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "Eine Indexer-Artefaktquelle ist erforderlich.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "Die Basis-URL des Indexers ist ungültig.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Zum Aktualisieren der Indexer-Fähigkeiten wird seine Basis-URL benötigt.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "Die Caps-Aktualisierung für den Indexer hat ihren zugewiesenen Proxy nicht erhalten; sie wird nicht direkt gesendet.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Die Indexer-Einstellungen sind ungültig.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "Die Indexer-Konfiguration wurde nicht gefunden.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Ungültiger Cursor für Indexer-Fehler.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "Die Indexer-Zuordnung hat sich geändert. Aktualisiere das Routing und versuche es erneut.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND":
    "Der Indexer wurde nicht gefunden.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Dieser Indexer-Anbieter wird nicht unterstützt.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "Der Proxy ist für diesen Indexer deaktiviert.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "Der Indexer-Proxy wurde nicht gefunden.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "Der Indexer hat ein anderes Element aufgelöst; es wird nicht übermittelt.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "Der Indexer hat eine andere Seite aufgelöst; es wird nicht übermittelt.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "Das Indexer-Routing ist nicht verfügbar.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "Die Indexer-Einstellungen haben sich während der Prüfung geändert. Lade neu und versuche es erneut.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Mindestens ein Feld der Indexer-Konfiguration muss angegeben werden.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Ein Magnet-Link erfordert das Torrent-Protokoll.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "Das Auslösen einer Lebenszyklus-Suche erfordert eine angenommene Empfangsabsicht.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "Das Auslösen einer Lebenszyklus-Suche erfordert eine vorab vergebene Job-Run-ID.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Der zugeordnete Titel wurde nicht gefunden.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "Die passenden Folgen sind pausiert oder werden bereits heruntergeladen. Setze die pausierte Beschaffung fort oder warte, bis der Download fertig ist.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "Das Routing erlaubt keinen aktivierten, kompatiblen Download-Client.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "Die NZBGet-Job-ID ist ungültig.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "Die NZBGet-Einstellung KeepHistory steht auf 0, daher werden fertige Downloads entfernt, bevor Scryer sie importieren kann. Setze KeepHistory in NZBGet auf mindestens 1.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet unterstützt diese Anfragesignatur nicht.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "Die NZBGet-Warteschlangen-ID ist ungültig.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Diese NZBGet-Version ist zu alt. Scryer benötigt NZBGet 12.0 oder neuer.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "Das aufgelöste NZB-Artefakt überschreitet die Größenbeschränkung.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "Die NZB-Download-Nutzlast ist eine Datei; nur unkomprimierte, gzip-, zlib- oder zstd-NZBs können bereitgestellt werden.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "Die komprimierte NZB-Nutzlast konnte nicht entpackt werden.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "Die NZB-Download-Nutzlast sah nicht wie XML aus.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "Das Wurzelelement der NZB-Download-Nutzlast muss <nzb> sein.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Der NZB-XML-Text konnte nicht dekodiert werden.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "Die NZB-Download-Nutzlast enthält Inhalt außerhalb ihres Wurzelelements.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "Die NZB-Download-Nutzlast war kein gültiges XML: unerwartetes Dateiende.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "Der Ausgabename ist kein einfacher Dateiname.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "Job-ID und Ersatzpasswort sind erforderlich.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "Die Beschaffung ist für Inhalte dieses Releases pausiert. Setze sie fort, bevor du suchst.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "Die Beschaffung wurde pausiert, während diese Suche wartete. Setze sie fort, bevor du suchst.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr hat die konfigurierten Zugangsdaten abgelehnt.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "Die Prowlarr-Konfiguration ist ungültig.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Prowlarr-Hauptkonfigurationen dienen nur der Verwaltung; suche über die synchronisierten untergeordneten Indexer.",
  "httpRelease.refusal.detailsUnavailable":
    "Die Details dieses Releases sind nicht mehr verfügbar. Suche erneut, um es zu holen.",
  "httpRelease.refusal.live":
    "Dieses Release ist ein Livestream und kann nicht heruntergeladen werden.",
  "httpRelease.refusal.upcoming":
    "Dieses Release wurde noch nicht veröffentlicht.",
  "httpRelease.refusal.removed": "Dieses Release wurde vom Anbieter entfernt.",
  "httpRelease.refusal.unsupportedTransport":
    "Dieses Release wird nicht in einer Form angeboten, die der HTTP-Downloader abrufen kann.",
  "httpRelease.refusal.separateTracks":
    "Dieses Release gibt es nur als getrennte Audio- und Videospuren, die nicht zusammengeführt werden können.",
  "httpRelease.refusal.noMediaResource":
    "Dieses Release enthält keine Mediendatei zum Herunterladen.",
  "httpRelease.refusal.noSubtitleResource":
    "Für dieses Release werden keine Untertitel in einer gewünschten Sprache angeboten.",
  "httpRelease.refusal.noAudioResource":
    "Keine Medienressource erfüllt die erforderlichen Audiosprachen.",
  "httpRelease.refusal.unsupportedAuth":
    "Diese Ressource erfordert eine Anmeldung beim Anbieter, die der HTTP-Downloader nicht leisten kann.",
  "httpRelease.refusal.unknownContainer":
    "Die heruntergeladene Nutzlast konnte nicht als unterstützter Videocontainer erkannt werden. Die Teildatei wurde behalten.",
  "httpRelease.refusal.destinationExists":
    "Das Ziel existiert bereits. Vorhandene Dateien wurden nicht angerührt.",
  "httpRelease.refusal.publicationFailed":
    "Der Download konnte auf diesem Dateisystem nicht sicher bereitgestellt werden. Die Teildatei wurde behalten.",
  "httpRelease.refusal.recoveryUnverified":
    "Die vorhandene Ausgabe konnte nicht mit diesem Download abgeglichen werden. Sie wurde zur Prüfung behalten.",
  "palette.title": "Farbpalette",
  "palette.description":
    "Wähle ein Erscheinungsbild für dein Konto auf allen Geräten.",
  "palette.scryerDefault": "Scryer-Standard",
  "palette.slate": "Schiefer",
  "palette.ocean": "Ozean",
  "palette.forest": "Wald",
  "palette.plum": "Pflaume",
  "palette.ember": "Glut",
  "palette.graphite": "Graphit",
  "palette.papyrus": "Papyrus",
  "palette.choose": "Farbpalette wählen",
  "palette.saveFailed":
    "Dein Erscheinungsbild konnte nicht gespeichert werden. Deine vorherige Auswahl wurde wiederhergestellt.",
  "titleDelete.refusal.selection": "Titel ohne Duplikate auswählen.",
  "titleDelete.refusal.busy": "Ein Löschvorgang läuft bereits.",
  "titleDelete.refusal.preview": "Löschvorschau aktualisieren und bestätigen.",
  "titleDelete.refusal.confirmation": "Zum Bestätigen DELETE eingeben.",
  "titleDelete.refusal.boundary":
    "Der Titelordner muss innerhalb eines Bibliotheksordners liegen und darf nicht dieser Ordner selbst sein.",
  "titleDelete.refusal.ownership":
    "Die Ordnerzuordnung konnte nicht bestätigt werden. Dateien wurden erhalten.",
  "titleDelete.refusal.layout":
    "Der Ordner oder sein Inhalt kann nicht sicher als einzelner Titel gelöscht werden.",
  "titleDelete.refusal.unavailable":
    "Ein Bibliotheksordner ist nicht erreichbar. Zugriff wiederherstellen und Vorschau erneuern.",
  "titleDelete.refusal.outsideRoots":
    "Der Dateipfad liegt außerhalb aller konfigurierten Bibliotheksordner. Bibliotheksordner oder Titelordner korrigieren und Vorschau erneuern.",
  "queue.attention.downloadPasswordRetry":
    "Eine Passwort-Wiederholung für den Download wartet auf Abgleich. Entferne diesen Download, wenn der Client den Auftrag nicht mehr hat.",
  "titleDelete.refusal.recycle":
    "Der Titel wurde gelöscht, aber einige Papierkorbeinträge konnten nicht entfernt werden.",
  "titleDelete.refusal.retry":
    "Katalogbereinigung fehlgeschlagen. Vor dem erneuten Versuch eine neue Vorschau laden.",
  "settings.downloadClientHttpDownloadDir": "Download-Ordner",
  "settings.downloadClientHttpDownloadDirHelp":
    "Hier werden fertige Dateien und Teildownloads abgelegt, so wie Scryer den Pfad sieht. Scryer führt die Warteschlange dieses Downloaders im Unterordner .scryer-http.",
  "settings.downloadClientHttpMaxConcurrentDownloads":
    "Gleichzeitige Downloads",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Wie viele Releases gleichzeitig geladen werden (1 bis 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Verbindungen pro Host",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Wie viele Downloads gleichzeitig vom selben Server laden dürfen (1 bis 8).",
  "settings.downloadClientHttpBandwidthLimit": "Bandbreitenlimit (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Begrenzt den Download auf diesen Rechner und gilt gemeinsam für alle Downloads dieses Clients. Leer oder 0 bedeutet unbegrenzt.",
  "settings.downloadClientTorboxApiKey": "API-Token",
  "settings.downloadClientTorboxApiKeyHelp": "Das API-Token des TorBox-Kontos.",
  "settings.downloadClientTorboxCachedOnly": "Nur zwischengespeicherte",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Downloads ablehnen, die TorBox nicht bereits im Cache hat.",
  "httpRelease.refusal.filePathInvalid":
    "Eine Datei dieses Downloads hat einen Pfad, der nicht in ihrem Download-Ordner gespeichert werden kann.",
  "httpRelease.refusal.tooManyFiles":
    "Dieser Download hat mehr Dateien, als ein Download enthalten darf.",
  "httpRelease.refusal.linkKeyInvalid":
    "Eine Datei dieses Downloads hat keinen verwendbaren Link-Verweis.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Eine Datei dieses Downloads braucht einen Link, den dieser Downloader nicht beschaffen kann.",
  "httpRelease.refusal.linkRefused":
    "Der Server hat die Download-Links für eine Datei wiederholt abgelehnt.",
  "httpRelease.refusal.linkUnavailable":
    "Für eine Datei wurde kein Download-Link verfügbar.",
  "httpRelease.refusal.diskFull":
    "Beim Herunterladen einer Datei ist auf dem Datenträger der Speicherplatz ausgegangen.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox hat das API-Token abgelehnt.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "Der TorBox-Tarif enthält diese Funktion nicht.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "Das TorBox-Konto hat sein Limit aktiver Downloads erreicht.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "Das TorBox-Konto befindet sich in einer Wartezeit und nimmt noch keine neuen Downloads an.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "Das TorBox-Konto hat sein monatliches Download-Limit erreicht.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "Das stündliche Limit neuer TorBox-Downloads ist erreicht.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Dieser Download ist größer, als der TorBox-Tarif erlaubt.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox hat diesen Download nicht im Cache, und dieser Client nimmt nur zwischengespeicherte Downloads an.",
  "error.reason.TORBOX_INVALID_TORRENT":
    "TorBox konnte den Torrent nicht lesen.",
  "error.reason.TORBOX_INVALID_NZB": "Die NZB konnte nicht gelesen werden.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "Dieser Download ist bereits im TorBox-Konto.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox hat dieses Element nicht.",
  "error.reason.TORBOX_LINK_OFFLINE": "Der TorBox-Download-Link ist offline.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox begrenzt, wie oft es Anfragen annimmt.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox ist nicht verfügbar.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox hat eine Datei dieses Downloads als infiziert markiert.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox bietet eine Datei dieses Downloads nur als ZIP-Archiv an.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Dieser TorBox-Download enthält keine Videodatei.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox meldet, dass dieser Download fehlgeschlagen ist.",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox hat diesen Download nicht mehr.",
  "error.reason.TORBOX_STALLED": "Dieser Download stockt bei TorBox.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "Die Dateinamen dieses TorBox-Downloads können auf diesem System nicht gespeichert werden.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Dieses Release hat keinen Magnet-Link, keine Torrent-Datei und keine NZB, die an TorBox gesendet werden könnte.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox unterstützt diese Aktion für diesen Download nicht.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Dieser TorBox-Client hat keinen solchen Download.",
  "error.reason.TORBOX_TOKEN_REQUIRED": "Der TorBox-Client hat kein API-Token.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "Das TorBox-Konto enthält mehr Einträge, als Scryer beim Prüfen eines neuen Downloads liest. Entferne einige Einträge in TorBox.",
  "settings.publicUrlTitle": "Öffentliche URL",
  "settings.publicUrlHelp":
    "Die Adresse, über die Personen und Dienste Scryer erreichen, etwa https://scryer.example.com. Kontoverknüpfung und OAuth übernehmen eine Änderung sofort; Passkeys erst nach einem Neustart von Scryer.",
  "settings.publicUrlLabel": "Öffentliche URL",
  "settings.publicUrlEnvironmentLocked":
    "Durch SCRYER_PUBLIC_URL festgelegt. Ändere die Umgebungsvariable, um sie zu bearbeiten.",
  "settings.publicUrlInvalid":
    "Die konfigurierte öffentliche URL ist ungültig und wird nicht verwendet: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Gib eine absolute http- oder https-URL ein, etwa https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "Die öffentliche URL muss einen einzelnen Host nennen, keinen Platzhalter.",
  "settings.publicUrlError.credentials":
    "Die öffentliche URL darf keinen Benutzernamen und kein Passwort enthalten.",
  "settings.publicUrlError.query_or_fragment":
    "Die öffentliche URL darf keine Abfrage und kein Fragment enthalten.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer wird im Stammverzeichnis bereitgestellt, daher darf die öffentliche URL keinen Pfad enthalten.",
  "settings.publicUrlError.path_mismatch":
    "Der Pfad der öffentlichen URL muss leer sein oder dem Basispfad von Scryer entsprechen.",
  "settings.publicUrlError.environment_locked":
    "Die öffentliche URL wird durch SCRYER_PUBLIC_URL festgelegt und kann hier nicht geändert werden.",
  "settings.publicUrlError.save_and_reset":
    "Speichere eine öffentliche URL oder lösche sie, nicht beides.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Durch diese Änderung funktionieren registrierte Passkeys nicht mehr. Bestätige sie, um zu speichern.",
  "settings.publicUrlPasskeyRestart":
    "Passkeys übernehmen eine geänderte öffentliche URL nach einem Neustart von Scryer.",
  "settings.publicUrlClear": "Öffentliche URL entfernen",
  "settings.publicUrlSaved": "Öffentliche URL gespeichert.",
  "settings.publicUrlLoadError": "Öffentliche URL konnte nicht geladen werden.",
  "settings.publicUrlSaveError":
    "Öffentliche URL konnte nicht gespeichert werden.",
  "settings.publicUrlEffectiveValues": "Wirksame Werte",
  "settings.publicUrlColumnSetting": "Einstellung",
  "settings.publicUrlColumnValue": "Wert",
  "settings.publicUrlColumnSource": "Quelle",
  "settings.publicUrlEffective": "Öffentliche URL",
  "settings.publicUrlBasePath": "Basispfad",
  "settings.publicUrlBindAddress": "Bind-Adresse",
  "settings.publicUrlBindPending": "Lauschadresse nach dem Neustart",
  "settings.networkGroupTitle": "Netzwerk",
  "settings.networkTitle": "Wer Scryer erreichen kann",
  "settings.networkHelp":
    "Wähle, ob nur dieser Computer oder auch andere Computer in deinem Netzwerk Scryer öffnen können. Änderungen werden nach einem Neustart von Scryer wirksam.",
  "settings.networkAdvanced": "Erweitert",
  "settings.networkCustom": "Eine bestimmte Adresse auf diesem Computer",
  "settings.networkCustomLabel": "IP-Adresse",
  "settings.networkCustomHelp":
    "Gib eine IP-Adresse ein, die zu diesem Computer gehört, etwa seine Adresse in deinem Netzwerk. Scryer behält seinen aktuellen Port.",
  "settings.networkPinnedEnvironment":
    "Diese Steuerelemente sind deaktiviert, weil SCRYER_BIND in der Startkonfiguration von Scryer diese Einstellung überschreibt. Mit cargo xtask serve gestartete Entwicklungsläufe setzen sie automatisch. Ändere die Adresse in deiner Startkonfiguration und starte Scryer neu, oder entferne die Überschreibung, um sie hier zu verwalten.",
  "settings.networkPinnedContainer":
    "Der Netzwerkzugriff wird durch die Ports bestimmt, die dein Container veröffentlicht, und kann daher hier nicht geändert werden.",
  "settings.networkClear": "Standard verwenden",
  "settings.networkSaved": "Netzwerkzugriff gespeichert.",
  "settings.networkLoadError": "Netzwerkzugriff konnte nicht geladen werden.",
  "settings.networkSaveError":
    "Netzwerkzugriff konnte nicht gespeichert werden.",
  "settings.networkPendingSource": "Nach dem Neustart",
  "settings.networkRestartPending":
    "Scryer lauscht nach dem Neustart auf {{address}}.",
  "settings.networkRestartNow": "Jetzt neu starten",
  "settings.networkRestarting": "Scryer wird neu gestartet…",
  "settings.networkRestartUnreachable":
    "Scryer hat seit 45 Sekunden nicht geantwortet. Falls du geändert hast, wer es erreichen kann, öffne es unter seiner neuen Adresse ({{address}}) oder prüfe die Serverausgabe.",
  "settings.networkRestartFailed": "Scryer konnte nicht neu gestartet werden.",
  "settings.networkFallbackTitle":
    "Scryer lauscht auf {{address}} statt auf der konfigurierten Adresse.",
  "settings.networkFallback.unbindable":
    "Scryer konnte {{address}} nicht verwenden und blieb daher nur von diesem Computer aus erreichbar. Prüfe, ob die Adresse zu diesem Computer gehört, und wähle erneut.",
  "settings.networkFallback.storedInvalid":
    "Die gespeicherte Netzwerkadresse ist ungültig, daher hat Scryer seinen Standard verwendet. Wähle erneut, um sie zu ersetzen.",
  "settings.networkFallback.storedUnreadable":
    "Die gespeicherte Netzwerkadresse konnte nicht gelesen werden, daher hat Scryer seinen Standard verwendet. Wähle erneut, um sie zu ersetzen.",
  "settings.publicUrlTrustedProxies": "Vertrauenswürdige Proxys",
  "settings.publicUrlPasskeyRpId": "Passkey-Relying-Party-ID",
  "settings.publicUrlPasskeyRpOrigin": "Passkey-Ursprung",
  "settings.publicUrlNotSet": "Nicht festgelegt",
  "settings.publicUrlSourceEnvironment": "Umgebung",
  "settings.publicUrlSourceSettings": "Gespeicherte Einstellungen",
  "settings.publicUrlSourceDefault": "Standard",
  "settings.publicUrlSourcePublicUrl": "Öffentliche URL",
  "settings.publicUrlPasskeyWarningTitle":
    "Vorhandene Passkeys funktionieren nicht mehr",
  "settings.publicUrlPasskeyWarningChanged":
    "Passkeys sind für {{rpId}} registriert. Nach dem nächsten Neustart wechseln Passkeys zu {{nextRpId}}, und kein vorhandener Passkey kann sich mehr anmelden.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Passkeys sind für {{rpId}} registriert. Diese öffentliche URL kann keine Passkeys tragen (sie benötigen einen https-Domainnamen oder localhost). Nach dem nächsten Neustart werden Passkeys deaktiviert, und kein vorhandener Passkey kann sich mehr anmelden.",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}} Benutzer haben Passkeys. {{passkeyOnly}} davon haben keine Authenticator-App als zweiten Faktor und werden ausgesperrt: Sie können sich erst wieder anmelden, wenn ihre Faktoren zurückgesetzt werden.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer konnte die registrierten Passkeys nicht zählen; gehe davon aus, dass einige Benutzer ausgesperrt werden.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Um den Zugang wiederherzustellen, kann ein Administrator, der sich noch anmelden kann, {{users}} öffnen und für jeden ausgesperrten Benutzer {{reset}} verwenden; oder setze die öffentliche URL zurück und starte Scryer neu; oder starte Scryer mit SCRYER_RECOVERY_ADMIN_PASSWORD, um dich als Wiederherstellungsadministrator anzumelden.",
  "settings.publicUrlPasskeyWarningConfirm": "Trotzdem speichern",
  "settings.pluginSettings": "Plugin-Einstellungen",
  "settings.pluginSettingsLoadFailed":
    "Plugin-Einstellungen konnten nicht geladen werden.",
  "settings.pluginSettingsLoading": "Plugin-Einstellungen werden geladen…",
  "settings.additionalArchivePasswords": "Weitere Passwörter",
  "settings.additionalArchivePasswordsHelp":
    "Ein Passwort pro Zeile. Wird nur versucht, wenn ein Archiv ein Passwort erfordert.",
  "settings.pluginSecretSaved":
    "Ein Wert ist gespeichert. Gib einen Ersatz ein oder lösche ihn.",
  "settings.showEnteredPasswords": "Eingegebene Passwörter anzeigen",
  "settings.hideEnteredPasswords": "Eingegebene Passwörter ausblenden",
  "settings.pluginSettingsSaveFailed":
    "Plugin-Einstellungen konnten nicht gespeichert werden.",
  "settings.regoValidationUnavailable":
    "Prüfung nicht verfügbar. Prüfe deine Verbindung und versuche erneut zu speichern.",
  "settings.regoValidationFailed":
    "Regelprüfung fehlgeschlagen. Fehler anzeigen.",
  "settings.regoFileAvailability":
    "Nur verfügbar, wenn eine importierte Datei mit Medieninformationen bewertet wird. Bei Release-Suchen ist input.file null; prüfe das, bevor du Felder liest.",
  "settings.regoExtraAvailability":
    "Vom Indexer gelieferte Attribute. Die Schlüssel unterscheiden sich je nach Indexer und werden nicht vorgeschlagen.",
  "settings.regoSnippetLabel": "Snippet",
  "settings.regoHelper.blockScore":
    "Gibt die Standard-Sperrstrafe (-10000) zurück. Andere Bewertungseinträge können diese Strafe noch ausgleichen.",
  "settings.regoHelper.sizeGib":
    "Wandelt eine Byte-Anzahl in Gibibyte (GiB) um.",
  "settings.regoHelper.langMatches":
    "Vergleicht einen Sprachcode mit einem anderen Code oder einem unterstützten Sprachalias.",
  "settings.regoHelper.normalizeSource":
    "Normalisiert eine Quellbezeichnung, etwa webdl zu WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Normalisiert eine Codec-Bezeichnung, etwa x265 zu H.265.",
  "settings.regoHelper.lower":
    "Wandelt eine Zeichenkette in Kleinbuchstaben um.",
  "settings.regoHelper.upper":
    "Wandelt eine Zeichenkette in Großbuchstaben um.",
  "settings.regoHelper.count":
    "Zählt die Elemente in einem Array, einer Menge oder einem Objekt oder die Zeichen in einer Zeichenkette.",
  "settings.regoHelper.objectGet":
    "Liest einen Objektschlüssel und gibt den Standardwert zurück, wenn er fehlt. Verwende in Anfrage- und Lebenszyklusregeln eine benannte Eingabeangabe.",
  "settings.regoHelper.startsWith":
    "Gibt zurück, ob eine Zeichenkette mit einem Präfix beginnt.",
  "settings.regoSnippet.scoreEntry":
    "Füge eine benannte Bewertungsanpassung hinzu, wenn eine Release-Bedingung zutrifft.",
  "settings.regoSnippet.tagScore":
    "Füge eine Bewertungsanpassung für ein Titel-Tag hinzu. Ersetze die Platzhalter für Tag und Bewertung.",
  "settings.regoSnippet.nullableField":
    "Prüfe, ob es eine Release-Gruppe gibt, bevor du ihren kleingeschriebenen Namen vergleichst.",
  "settings.regoSnippet.denyRequest":
    "Lehne eine Anfrage ab, wenn ihre Angabe zu Inhalten für Erwachsene zutrifft.",
  "settings.regoSnippet.manualRequest":
    "Verlange eine manuelle Prüfung, wenn die Zahl der jüngsten Genehmigungen einen Schwellenwert erreicht.",
  "settings.regoHelper.daysSince":
    "Ganze Tage zwischen einem RFC3339-Zeitstempel und dem Auswertungszeitpunkt. Nur für Lebenszyklusregeln.",
  "settings.regoSnippet.unmonitorTagged":
    "Hebe die Überwachung eines Elements auf, das ein Tag trägt.",
  "settings.regoSnippet.tagAfterDays":
    "Versieh ein Element mit einem Tag, das vor mehr als einer Anzahl von Tagen hinzugefügt wurde.",
  "settings.regoSnippet.setProfile":
    "Verschiebe große Titel auf ein benanntes Qualitätsprofil.",
  "settings.trustedProxiesTitle":
    "Vertrauenswürdige Proxys für die Ratenbegrenzung",
  "settings.trustedProxiesHelp":
    "Vertraue X-Forwarded-For nur von diesen Proxy-Adressen, wenn Clients für die Ratenbegrenzung erkannt werden. Anmelderegeln, lokaler Zugriff und Ausnahmen von der Ratenbegrenzung ändern sich dadurch nicht. Änderungen gelten sofort.",
  "settings.trustedProxiesAddresses":
    "IPv4-, IPv6- oder CIDR-Adressen (eine pro Zeile oder durch Kommas getrennt)",
  "settings.trustedProxiesEmptyHelp":
    "Eine leere Liste zu speichern bedeutet, keinem Proxy zu vertrauen. Gespeicherte Einstellungen überschreiben SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Quelle: gespeicherte Einstellungen",
  "settings.trustedProxiesEnvironmentSource":
    "Quelle: Umgebung (standardmäßig keine vertrauenswürdigen Proxys)",
  "settings.trustedProxiesReset": "Umgebung/Standard verwenden",
  "settings.trustedProxiesSaved":
    "Richtlinie für vertrauenswürdige Proxys angewendet.",
  "settings.trustedProxiesLoadError":
    "Einstellungen für vertrauenswürdige Proxys konnten nicht geladen werden.",
  "settings.trustedProxiesSaveError":
    "Einstellungen für vertrauenswürdige Proxys konnten nicht gespeichert werden.",
  "mediaInfo.discIntactImport":
    "Das Disc-Image wird als eine Datei importiert. Ordne für Folgen jeden erstellten Titel ausdrücklich zu.",
  "mediaInfo.discReviewRequired": "Disc-Analyse muss geprüft werden",
  "mediaInfo.discImportMovie": "Film importieren",
  "mediaInfo.discSkip": "Überspringen (nicht zugeordnet)",
  "mediaInfo.discAutomaticChoice": "Automatisch der längste Titel",
  "mediaInfo.discNoTitles":
    "Es wurden keine unterstützten Disc-Titel gefunden. Die Quelle bleibt an Ort und Stelle.",
  "scoring.mandatoryRejection": "Pflichtanforderung nicht erfüllt",
  "scoring.finalScoreRejection": "Endpunktzahl abgelehnt",
  "settings.refFnBlockScore":
    "Gibt -10000 als Abzug zurück, den andere Punkte ausgleichen können",
  "settings.refFnSizeGib":
    "Rechnet Byte in GiB um (z. B. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Vergleicht ISO-639-3-Codes mit Aliasen (z. B. ist scryer.lang_matches("jpn", "ja") true)',
  "settings.refFnNormalizeSource":
    'Normalisiert Quellnamen (z. B. wird "webdl" zu "WEB-DL")',
  "settings.refFnNormalizeCodec":
    'Normalisiert Codec-Namen (z. B. wird "h264" zu "H.264")',
  "settings.refSectionSandbox": "Sandbox und Einschränkungen",
  "settings.refSandboxIntro":
    "Alle Benutzerregeln laufen in einem Rego-Evaluator in einer Sandbox mit folgenden Einschränkungen:",
  "settings.refSandboxNoIO":
    "Kein Netzwerk- oder Dateisystemzugriff — Regeln können keine HTTP-Anfragen stellen, keine Dateien lesen und keinerlei I/O ausführen. Standard-OPA-Builtins wie http.send sind nicht verfügbar.",
  "settings.refSandboxPkgIsolation":
    "Paketisolation — jede Regel erhält automatisch ein eigenes Paket und kann keine andere Regel verändern. Eine Regel, die keine Basisregel ist, kann die Ausgabe einer anderen Regel über data.scryer.rules.user.<id> lesen.",
  "settings.refSandboxReadOnly":
    "Schreibgeschützte Eingabe — Regeln können nur das input-Dokument lesen. Sie können weder den Anwendungszustand ändern noch Daten zwischen Auswertungen speichern.",
  "settings.refSandboxOutputRestricted":
    "Ausgabe beschränkt auf score_entry — aus jeder Regel wird nur die score_entry-Map übernommen. Alle anderen Definitionen oder Zuweisungen werden ignoriert.",
  "settings.refSandboxIntegerOnly":
    "Nur ganzzahlige Punktänderungen — Werte in score_entry müssen ganze Zahlen im i32-Bereich sein. Gleitkommazahlen werden bei der Validierung abgelehnt (zum Umwandeln round() oder ceil() verwenden).",
  "settings.refSandboxValidation":
    "Validierung vor dem Speichern — Regeln werden kompiliert und mit synthetischer Eingabe probeweise ausgeführt, bevor sie gespeichert werden können. Ungültige Regeln werden abgelehnt.",
  "settings.refSandboxErrorIsolation":
    "Fehlerisolation — schlägt eine Regel zur Laufzeit fehl, werden alle anderen Regeln normal weiter ausgewertet. Beim Bewerten wird ein Fehler protokolliert, und die Regel trägt 0 bei. Bei der Importprüfung nach dem Download hält ein Fehler in deiner Regel den Import zur Prüfung zurück.",
  "settings.refSectionOutput": "Ausgabeformat von Regeln",
  "settings.refOutputIntro":
    "Regeln müssen eine score_entry-Regel definieren, die eine Map aus Zeichenketten-Schlüsseln (Bewertungscodes) auf ganzzahlige Werte (Punktänderungen) zurückgibt. Positive Werte werten das Release auf, negative werten es ab, und scryer.block_score() trägt einen aufhebbaren Abzug von -10000 bei. Über die Eignung wird nach allen Beiträgen entschieden; Pflichtanforderungen des Profils sperren weiterhin. Dateibasierte Regeln tun vor dem Download naturgemäß nichts, da input.file bis zur Auswertung nach dem Download null ist.",
  "label.ready": "Bereit",
  "label.moreInfo": "Weitere Informationen",
  "label.search": "Suchen",
  "label.autoSearch": "Auto-Suche",
  "label.interactiveSearch": "Interaktive Suche",
  "label.interactive": "Interaktiv",
  "label.searching": "Suche läuft",
  "help.autoSearchTooltip":
    "Automatisch suchen und das neueste passende Release für dieses Element in die Warteschlange stellen.",
  "help.interactiveSearchTooltip":
    "Jetzt suchen und den Release-Picker öffnen, um auszuwählen, was in die Warteschlange gestellt wird.",
  "series.searchSeason": "Staffelpaket suchen",
  "help.seasonSearchTooltip":
    "Indexer nach einem Staffelpaket-Release für diese Staffel durchsuchen.",
  "series.interactiveSearchSeason": "Staffel suchen",
  "help.seasonInteractiveSearchTooltip":
    "Suche jetzt nach dieser ganzen Staffel und wähle aus, welches Release eingereiht wird.",
  "label.refresh": "Aktualisieren",
  "label.refreshing": "Wird aktualisiert…",
  "label.retry": "Erneut versuchen",
  "label.save": "Speichern",
  "label.saving": "Wird gespeichert…",
  "label.loading": "Wird geladen…",
  "label.moveUp": "Nach oben",
  "label.moveDown": "Nach unten",
  "label.update": "Aktualisieren",
  "label.name": "Name",
  "label.load": "Laden",
  "label.edit": "Bearbeiten",
  "label.delete": "Löschen",
  "label.account": "Konto",
  "label.actions": "Aktionen",
  "label.advanced": "Erweitert",
  "label.custom": "Benutzerdefiniert",
  "label.create": "Erstellen",
  "label.cancel": "Abbrechen",
  "folderBrowser.selectPath": "Pfad auswählen",
  "folderBrowser.go": "Los",
  "folderBrowser.descriptionFileOrFolder":
    "Durchsuche Pfade auf dem Scryer-Host und wähle eine Datei oder einen Ordner aus.",
  "folderBrowser.descriptionFile":
    "Durchsuche Pfade auf dem Scryer-Host und wähle eine Datei aus.",
  "folderBrowser.descriptionFolder":
    "Durchsuche Pfade auf dem Scryer-Host und wähle einen Ordner aus.",
  "folderBrowser.loading": "Ordner werden geladen",
  "folderBrowser.emptyFilesAndFolders": "Keine Dateien oder Unterverzeichnisse",
  "folderBrowser.emptyFolders": "Keine Unterverzeichnisse",
  "folderBrowser.error": "Pfad kann nicht durchsucht werden.",
  "folderBrowser.browseRoot": "/ durchsuchen",
  "folderBrowser.selectFolder": "Ordner auswählen",
  "folderBrowser.newFolder": "Neuer Ordner",
  "folderBrowser.newFolderName": "Ordnername",
  "folderBrowser.create": "Erstellen",
  "folderBrowser.newFolderFailed": "Der Ordner konnte nicht erstellt werden.",
  "label.discard": "Änderungen verwerfen",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Gib einen Ordnernamen ein.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Dieser Name ist reserviert und kann nicht für einen Ordner verwendet werden.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Ordnernamen dürfen weder / \\ : * ? " < > | noch Steuerzeichen enthalten.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Ordnernamen dürfen nicht mit einem Punkt enden.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Ordnernamen dürfen nicht mit einem Punkt beginnen, sonst wäre der Ordner versteckt.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "Dieser Name ist für dieses Laufwerk zu lang.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Dieses Laufwerk akzeptiert diesen Namen nicht. Versuche einen einfacheren.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Wähle einen absoluten Ordnerpfad.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "Der aktuelle Ordner existiert nicht mehr oder ist nicht erreichbar.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "Der aktuelle Pfad ist eine Datei, kein Ordner.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Hier gibt es bereits eine Datei oder einen Ordner mit diesem Namen. Manche Laufwerke unterscheiden nicht zwischen Groß- und Kleinschreibung.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer darf hier keine Ordner erstellen. Prüfe die Berechtigungen des Ordners für den Benutzer, unter dem Scryer läuft (PUID und PGID in Docker).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Dieses Laufwerk ist schreibgeschützt. Läuft Scryer in Docker, prüfe, ob das Volume schreibgeschützt (:ro) eingebunden ist.",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "Das Laufwerk ist voll oder das Speicherkontingent ist aufgebraucht.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Dieser Ordner enthält bereits so viele Unterordner, wie sein Laufwerk zulässt.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "An diesem Ort können keine Ordner erstellt werden.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "Das Laufwerk oder die Netzwerkfreigabe antwortet nicht. Prüfe, ob es verbunden und eingebunden ist.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer konnte den Ordner nicht erstellen. Details stehen im Serverprotokoll.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Einträge im Katalogfilter dürfen nicht leer sein.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Wähle eine Mindestbewertung zwischen 0 und 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Wähle gültige Katalog-Tags.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "Das Mindestjahr darf das Höchstjahr nicht überschreiten.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED":
    "Gib einen Konfigurationsschlüssel ein.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Gib eine gültige endliche Zahl ein.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Gib genau einen Konfigurationswert an.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "Der Konfigurationswert liegt außerhalb seines erlaubten Bereichs.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Wähle den benutzerdefinierten Auftrag, der ausgeführt werden soll.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Eine Kennung für einen benutzerdefinierten Auftrag kann nur mit einem benutzerdefinierten Auftrag verwendet werden.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Wähle einen unterstützten Medientyp.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Einträge im Entdecken-Filter dürfen nicht leer sein.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Wähle eine gültige Anzahl von Ergebnissen pro Bereich.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Wähle einen Entdecken-Bereich zum Öffnen.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Wähle eine Mindestbewertung zwischen 0 und 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Wähle eine unterstützte Entdecken-Oberfläche.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "Das Mindestjahr darf das Höchstjahr nicht überschreiten.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "Der Download-Client wurde nicht gefunden.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "Der ausgewählte Download-Client verwendet einen anderen Anbietertyp.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "Die Download-Kennung ist ungültig.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Wähle einen unterstützten Ereignistyp für den Titelverlauf.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Jede Anfrage muss einen eindeutigen Idempotenzschlüssel haben.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "Ein Idempotenzschlüssel ist erforderlich.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "Die ausgewählte Bibliothek hat einen anderen Medientyp.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Jeder Quell-Stammordner kann nur einmal zugeordnet werden.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "Die Zuordnung hat einen inkompatiblen Medientyp.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Ordne jeden Quell-Stammordner zu, bevor du fortfährst.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Verbinde eine Quelle oder füge eine Zuordnung hinzu.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Verbinde dich erneut, um den Quell-Stammordner zu ermitteln, bevor du ihn zuordnest.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "Die Quellzuordnung erfordert einen Quellschlüssel und einen Typ.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "Die Zuordnung passt nicht zur verbundenen Quelle.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "Die Zuordnung verweist auf eine Quelle, die nicht ausgewählt wurde.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Wähle eine Prowlarr-Quelle.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Wähle einen Stammordner der ausgewählten Bibliothek.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Warte, bis die Quellerkennung abgeschlossen ist, bevor du fortfährst.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Verbinde mindestens eine Arr- oder Prowlarr-Quelle.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Gib die Basis-URL der Arr-Instanz ein.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Wähle zwischen 1 und 100 Indexer-Fehlern.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Melde dich mit einer interaktiven Sitzung an, um fortzufahren.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Wähle eine Folgenrichtlinie für eine Serien- oder Anime-Liste.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Wähle gültige kanonische Ausschlüsse.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Wähle die auszuschließende Liste.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Wähle einen Medientyp für diesen Listenfilter.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Wähle eine unterstützte Originalsprache.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Hier können nur öffentliche Listen gefolgt werden.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Verringere die Zahl der Filter für Mindestbewertungen.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Wähle eine Mindestbewertung innerhalb der Skala der Quelle.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Wähle eine Skala für den Bewertungsfilter.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Wähle eine unterstützte Bewertungsquelle.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Gib einen Wert für den Bewertungsfilter ein.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Wähle einen Zielpfad oder einen Stammordner, nicht beides.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Wähle entweder Titel oder einen Bibliotheks-Stammordner.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Wähle einheitliche MFA-Anforderungen für diese Anmeldemethode.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Wähle eine MFA-Anforderung für die Jellyfin-Anmeldung.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "Die Lebenszyklusregel wurde nicht gefunden.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Gib ein gültiges Metadatendatum ein.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Gib eine gültige Metadatenkennung ein.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Der Benachrichtigungskanal wurde nicht gefunden.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Wähle ein unterstütztes Proxy-Protokoll.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Wähle einen unterstützten Proxy-Anbieter.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "Das Anfrage-Timeout muss positiv sein.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Gib eine Qualitätsprofil-Kennung ein.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Gib einen Namen für das Qualitätsprofil ein.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Gib für die Mindestzahl fehlender Folgen eines Pakets mindestens 1 ein.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Gib für Pakete mit mehreren Staffeln einen Prozentsatz von 0 bis 100 ein.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Füge mindestens eine Qualitätsstufe hinzu.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Gib einen gültigen Wert für das Qualitätsprofil ein.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Zusätzliche Release-Daten müssen ein JSON-Objekt sein.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Wähle sowohl eine Staffel als auch eine Folge.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "Eine Suche nach einem Serienfilm darf keine Staffel oder Folge enthalten.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Diese Suche nimmt einen Titel, keinen Freitext. Führe eine Freitextsuche stattdessen als interaktive Suche aus.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Wähle einen Titel, um nach Releases zu suchen.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Wähle eine Reservierungsdauer oder eine unbefristete Reservierung, nicht beides.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Verwende die Titeloptionen, um reservierte Tags zu ändern.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "Die Wiederherstellung ist nur vor Abschluss der Einrichtung verfügbar.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "Die Wiederherstellung ist für diese Installation nicht verfügbar.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Prüfe die Wiederherstellungsdatei erneut, bevor du fortfährst.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "Die hochgeladene Wiederherstellungsdatei ist ungültig.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "Der Upload für die Wiederherstellung wurde nicht gefunden. Prüfe die Datei erneut.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Wähle einen Stammordner.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Wähle ein Element für Folgen- oder Staffelausschlüsse.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Wähle eine gespeicherte Regel oder einen ungespeicherten Matcher, nicht beides.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Wähle eine gespeicherte Regel oder gib einen Entwurf mit seiner Aktion an.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Wähle Titel oder eine Bibliothek, nicht beides.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Wähle Titel oder eine Bibliothek für die Vorschau.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Gib den Regelquelltext ein, um diesen Matcher in der Vorschau zu sehen.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Wähle bei der Auswahl von Elementen Titel aus, ohne eine Bibliotheksauswahl.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Bestätige das Ausführen des Inline-Shell-Skripts.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "Das Skript wurde nicht gefunden.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "Der Skriptpfad muss absolut sein.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Gib einen Pfad zur Skriptdatei ein.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Fülle die für diesen Zeitplan erforderlichen Felder aus.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Erstelle ein neues Skript, um einen anderen Auslöser zu verwenden.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Wähle einen unterstützten Typ für Nachbearbeitungsskripte.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Sieh dir die Untertiteldateien in der Vorschau an und bestätige sie, bevor du sie löschst.",
  "error.reason.INTERFACE_TAG_NOT_FOUND": "Das Titel-Tag wurde nicht gefunden.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID":
    "Gib einen gültigen Zeitstempel ein.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Diese Installation ist für das angeforderte Upgrade nicht geeignet.",
  "error.libraryScanAlreadyRunning": "Ein Bibliotheksscan läuft bereits.",
  "error.externalImportSessionGone":
    "Diese Importsitzung ist abgelaufen. Verbinde dich erneut, um fortzufahren.",
  "error.tagAlreadyExists": "Ein Tag mit diesem Namen existiert bereits.",
  "error.ruleTargetsPerson":
    "Um Felder zum Anfragenden in einer Regel zu verwenden, ist die Berechtigung zur Rechteverwaltung erforderlich.",
  "error.rulePackUpToDate": "Dieses Regelpaket ist bereits aktuell.",
  "error.lifecycleArmCountMismatch":
    "Die Zahl der Kandidaten hat sich geändert. Prüfe und bestätige die aktuelle Zahl erneut.",
  "error.mfaStepUpRequired":
    "Die Bestätigung für die Einstellungen ist abgelaufen. Gib einen Authenticator-Code ein, um fortzufahren.",
  "error.reauthenticationRequired":
    "Bestätige deine Identität, um fortzufahren.",
  "error.rateLimited": "Zu viele Anfragen. Versuche es gleich noch einmal.",
  "error.authenticationRequired": "Melde dich an, um fortzufahren.",
  "error.internal": "Interner Serverfehler",
  "error.internalReference": "Interner Serverfehler. Referenz-ID: {{id}}",
  "error.disconnected": "Verbindung getrennt",
  "label.clear": "Leeren",
  "label.add": "Hinzufügen",
  "label.remove": "Entfernen",
  "label.yes": "Ja",
  "label.no": "Nein",
  "label.filter": "Filter",
  "label.filterOptions": "Optionen filtern",
  "label.noMatchingOptions": "Keine passenden Optionen",
  "label.filters": "Filter",
  "label.enabled": "Aktiviert",
  "label.disabled": "Deaktiviert",
  "label.createEnabled": "Aktiviert erstellen",
  "label.createDisabled": "Deaktiviert erstellen",
  "unit.seconds": "Sekunden",
  "label.enable": "Aktivieren",
  "label.disable": "Deaktivieren",
  "label.version": "Version",
  "label.type": "Typ",
  "label.title": "Titel",
  "label.status": "Status",
  "label.duration": "Dauer",
  "label.output": "Ausgabe",
  "label.testConnection": "Verbindung testen",
  "external.openOn": "Öffnen auf {{site}}",
  "label.unknown": "Unbekannt",
  "label.multiEpisodePack": "Mehrfolgen-Paket",
  "label.multiEpisodePackHint":
    "Dieses Release umfasst mehr als die gesuchte Folge.",
  "label.unchanged": "Unverändert",
  "label.deleting": "Wird gelöscht…",
  "label.default": "Standard",
  "label.language": "Sprache",
  "label.movies": "Filme",
  "label.series": "Serien",
  "label.anime": "Anime",
  "label.unknownType": "Unbekannter Typ",
  "label.yearUnknown": "Jahr unbekannt",
  "label.noArt": "Kein Artwork",
  "label.none": "Keine",
  "color.magenta": "Magenta",
  "color.crab": "Krebsrot",
  "nav.dashboard": "Übersicht",
  "nav.movies": "Filme",
  "nav.series": "Serien",
  "nav.anime": "Anime",
  "nav.discovery": "Entdecken",
  "nav.activity": "Aktivität",
  "nav.calendar": "Kalender",
  "nav.settings": "Einstellungen",
  "nav.library": "Bibliothek",
  "nav.catalog": "Katalog",
  "nav.import": "Import",
  "nav.requests": "Anfragen",
  "requests.empty": "Keine ausstehenden Anfragen für diesen Filter.",
  "requests.emptyMine": "Keine Anfragen für diesen Filter.",
  "requests.mode.admin": "Warteschlange",
  "requests.mode.mine": "Meine",
  "requests.approve": "Genehmigen",
  "requests.approveTitle": "Anfrage genehmigen",
  "requests.approvedQualityProfile": "Genehmigtes Qualitätsprofil",
  "requests.approvedMonitorType": "Genehmigte Überwachung",
  "requests.dismiss": "Verwerfen",
  "requests.reopen": "Wieder öffnen",
  "requests.requesterFilter.label": "Anfragende Person",
  "requests.requesterFilter.all": "Alle Anfragenden",
  "status.requestReopened": "Anfrage für {{name}} wieder geöffnet.",
  "requests.modify": "Ändern",
  "requests.modifyTitle": "Anfrage ändern",
  "requests.saveChanges": "Änderungen speichern",
  "requests.cancelRequest": "Anfrage abbrechen",
  "requests.requesters": "Anfragende",
  "requests.requestedQualityProfile": "Angefragtes Qualitätsprofil",
  "nav.logs": "Protokolle",
  "nav.serviceLogs": "Dienstprotokolle",
  "nav.auditLogs": "Audit-Protokolle",
  "nav.users": "Benutzer",
  "nav.securityAccess": "Sicherheit & Zugriff",
  "nav.mobileTitle": "Scryer-Navigation",
  "nav.mobileDescription": "Primäre Scryer-Navigation",
  "nav.mobileTrigger": "Navigation öffnen",
  "nav.group.overview": "Übersicht",
  "nav.group.catalogs": "Kataloge",
  "nav.group.discover": "Entdecken",
  "nav.group.requests": "Anfragen",
  "nav.group.automation": "Automatisierung",
  "nav.group.integrations": "Integrationen",
  "nav.group.system": "System",
  "nav.group.more": "Mehr",

  "dashboard.commandDescription": "Betriebsübersicht",
  "dashboard.greetingMorning": "Guten Morgen, {{name}}",
  "dashboard.greetingAfternoon": "Guten Tag, {{name}}",
  "dashboard.greetingEvening": "Guten Abend, {{name}}",
  "dashboard.attentionCount": "{{count}} Einträge erfordern Aufmerksamkeit",
  "dashboard.attentionCountOne": "1 Eintrag erfordert Aufmerksamkeit",
  "dashboard.allClear": "Alles läuft sauber.",
  "dashboard.sourceRequests": "Anfragen",
  "dashboard.sourceImports": "Importe",
  "dashboard.sourcePlugins": "Plugins",
  "dashboard.sourceIndexers": "Indexer",
  "dashboard.pluginUpdateCount": "{{count}} Plugin-Updates",
  "dashboard.pluginUpdateCountOne": "1 Plugin-Update",
  "dashboard.pluginBreaking": "Inkompatibel",
  "dashboard.pluginUpdateAll": "Alle aktualisieren",
  "dashboard.pluginManage": "Verwalten",
  "dashboard.statLibrary": "Bibliothek",
  "dashboard.statWindow": "24 Std.",
  "dashboard.metricMovies": "Filme",
  "dashboard.metricSeries": "Serien",
  "dashboard.metricAnime": "Anime",
  "dashboard.metricQueued": "eingereiht",
  "dashboard.metricUpgrades": "Upgrades",
  "dashboard.metricImported": "importiert",
  "dashboard.metricFailed": "fehlgeschlagen",
  "dashboard.deltaHint": "Veränderung gegenüber den vorherigen 24 Stunden",
  "dashboard.manualImports": "Manuelle Importe",
  "dashboard.recentlyImported": "Zuletzt importiert",
  "dashboard.storage": "Speicher",
  "dashboard.activeQueue": "Aktive Warteschlange",
  "dashboard.viewAll": "Alle",
  "dashboard.approveRequest": "{{name}} genehmigen",
  "dashboard.dismissRequest": "{{name}} ablehnen",
  "dashboard.upgradeBadge": "Upgrade",
  "dashboard.newImportBadge": "Neuer Import",
  "dashboard.emptyRequests": "Keine Anfragen offen.",
  "dashboard.emptyImports": "Keine Importe erfordern Aufmerksamkeit.",
  "dashboard.emptyImported": "Bisher wurde nichts importiert.",
  "dashboard.emptyIndexers": "Keine Indexer konfiguriert.",
  "dashboard.emptyClients": "Keine Download-Clients konfiguriert.",
  "dashboard.emptyStorage": "Keine Stammordner konfiguriert.",
  "dashboard.emptyQueue": "Es läuft kein Download.",
  "dashboard.columnIndexer": "Indexer",
  "dashboard.columnSearch": "Suchen",
  "dashboard.columnGrab": "Grabs",
  "dashboard.columnFail": "Fehler",
  "dashboard.columnQuota": "Kontingent",
  "dashboard.columnStatus": "Status",
  "dashboard.columnClient": "Client",
  "dashboard.columnActive": "Aktiv",
  "dashboard.columnQueue": "Warteschlange",
  "dashboard.healthCount": "{{healthy}}/{{total}} in Ordnung",
  "dashboard.erroringCount": "{{count}} mit Fehlern",
  "dashboard.erroringCountOne": "1 mit Fehlern",
  "dashboard.downCount": "{{count}} ausgefallen",
  "dashboard.downCountOne": "1 ausgefallen",
  "dashboard.unmetered": "Ohne Kontingent",
  "dashboard.statusOk": "OK",
  "dashboard.statusError": "Fehler",
  "dashboard.rootCount": "{{count}} Stammordner",
  "dashboard.rootCountOne": "1 Stammordner",
  "dashboard.storageFree": "{{size}} frei",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop meldet für diesen Ordner das Hauptlaufwerk des Mac. Der tatsächlich freie Speicher kann abweichen.",
  "dashboard.storageUnavailable": "Belegung nicht verfügbar",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "{{size}} in dieser Bibliothek",
  "dashboard.storageRootSize": "{{size}} hier",
  "dashboard.storageRingHint":
    "Dieser Ordner belegt {{folder}} % des Laufwerks. Das Laufwerk ist zu {{disk}} % voll.",
  "dashboard.tagLow": "KNAPP",
  "dashboard.tagCrit": "KRIT",
  "dashboard.queueCount": "{{count}} aktiv",
  "dashboard.queueCountOne": "1 aktiv",
  "dashboard.columnType": "Typ",
  "dashboard.requestedBy": "Angefragt von {{names}}",
  "dashboard.panel.stats": "Auf einen Blick",
  "dashboard.panel.statsDescription":
    "Bibliotheksgröße sowie Grabs und Importe der letzten 24 Stunden.",
  "dashboard.panel.requestsDescription":
    "Anfragen, die auf Genehmigung warten, die ältesten zuerst.",
  "dashboard.panel.manualImportsDescription":
    "Downloads, die nicht selbstständig importiert werden konnten.",
  "dashboard.panel.recentlyImportedDescription":
    "Die neuesten Titel und Folgen, die der Bibliothek hinzugefügt wurden.",
  "dashboard.panel.indexersDescription":
    "Zustand der Indexer, Suchen, Grabs und API-Kontingent.",
  "dashboard.panel.downloadClientsDescription":
    "Zustand der Download-Clients und aktuelle Aktivität.",
  "dashboard.panel.storageDescription":
    "Belegter Speicherplatz pro Stammordner.",
  "dashboard.panel.activeQueueDescription":
    "Was gerade heruntergeladen wird und wie lange es noch dauert.",
  "dashboard.recycleBin": "Ausstehende Löschung",
  "dashboard.panel.recycleBinDescription":
    "Dateien im Papierkorb, die in den nächsten 72 Stunden endgültig gelöscht werden, einschließlich überfälliger Elemente.",
  "dashboard.recycleBinEmpty":
    "In den nächsten 72 Stunden sind keine Papierkorb-Elemente zur Löschung fällig.",
  "dashboard.recycleBinWindow": "Nächste 72 Stunden",
  "dashboard.recycleBinDueNow": "Jetzt fällig",
  "dashboard.recycleBinDueIn": "In {{hours}} Std.",
  "dashboard.lifecycleUpcoming": "Anstehende Lebenszyklus-Aktionen",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Aktionen, die aktivierte Lebenszyklusregeln demnächst ausführen, die nächsten zuerst. Füge das Panel mehrfach hinzu, um verschiedene Aktionen zu verfolgen.",
  "dashboard.lifecycleUpcomingEmpty":
    "Für keine aktivierte Lebenszyklusregel steht eine Aktion an.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Für keine aktivierte Lebenszyklusregel steht eine dieser Aktionen an.",
  "dashboard.lifecycleUpcomingOff":
    "Lebenszyklusregeln sind für diese Instanz ausgeschaltet, daher stehen keine Aktionen an.",
  "dashboard.lifecycleUpcomingPaused": "Aktionen pausiert",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Wähle, welche Aktionen dieses Panel verfolgt und wie es heißt.",
  "dashboard.lifecycleUpcomingName": "Panel-Name",
  "dashboard.lifecycleUpcomingAllActions": "Alle Aktionen",
  "dashboard.layout.edit": "Dashboard bearbeiten",
  "dashboard.layout.editing": "Dashboard wird bearbeitet",
  "dashboard.layout.editHint":
    "Ziehe Panels, um sie zu verschieben, und ziehe an einer Kante oder Ecke, um die Größe zu ändern.",
  "dashboard.layout.editHintStacked": "Ziehe Panels, um sie neu anzuordnen.",
  "dashboard.layout.panels": "Panels",
  "dashboard.layout.reset": "Auf Standard zurücksetzen",
  "dashboard.layout.resetConfirmTitle": "Dashboard zurücksetzen?",
  "dashboard.layout.resetConfirmDescription":
    "Jede Bildschirmgröße kehrt zum Standardlayout zurück. Deine gespeicherte Anordnung wird entfernt.",
  "dashboard.layout.unsavedTitle": "Ungespeicherte Dashboard-Änderungen",
  "dashboard.layout.unsavedDescription":
    "Du hast das Dashboard umgestellt, ohne zu speichern. Verlassen und diese Änderungen verwerfen?",
  "dashboard.layout.trayTitle": "Dashboard-Panels",
  "dashboard.layout.trayDescription":
    "Ziehe ein Panel auf das Dashboard oder füge es am Ende hinzu.",
  "dashboard.layout.placed": "Auf dem Dashboard",
  "dashboard.layout.addPanel": "{{name}} hinzufügen",
  "dashboard.layout.dragPanel": "{{name}} auf das Dashboard ziehen",
  "dashboard.layout.movePanel": "{{name}} verschieben",
  "dashboard.layout.removePanel": "{{name}} entfernen",
  "dashboard.layout.configurePanel": "{{name}} konfigurieren",
  "dashboard.layout.applyPanelSettings": "Übernehmen",
  "dashboard.layout.empty":
    "Auf dem Dashboard sind keine Panels. Öffne „Panels“, um welche hinzuzufügen.",
  "dashboard.layout.saved": "Dashboard-Layout gespeichert.",
  "dashboard.layout.saveFailed":
    "Das Dashboard-Layout konnte nicht gespeichert werden.",
  "dashboard.layout.resetDone":
    "Dashboard auf das Standardlayout zurückgesetzt.",
  "dashboard.layout.resetFailed":
    "Das Dashboard-Layout konnte nicht zurückgesetzt werden.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Dieses Layout verwendet eine Spaltenzahl, die der Server nicht akzeptiert.",
  "dashboard.layout.refusal.tooManyPanels":
    "Dieses Layout hat mehr Panels, als der Server erlaubt.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Dieses Layout nennt ein Panel, das der Server nicht kennt.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Dieses Layout platziert dasselbe Panel zweimal.",
  "dashboard.layout.refusal.outsideGrid":
    "Ein Panel in diesem Layout liegt außerhalb des Rasters.",
  "dashboard.layout.refusal.sizeInvalid":
    "Ein Panel in diesem Layout hat keine Breite oder Höhe.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Ein Panel in diesem Layout hat Einstellungen, die der Server nicht speichern kann.",
  "discovery.failedToLoad": "Entdecken konnte nicht geladen werden",
  "discovery.featured": "Empfohlen",
  "discovery.add": "Hinzufügen",
  "discovery.request": "Anfragen",
  "discovery.requested": "Angefragt",
  "discovery.openFilters": "Filter öffnen",
  "discovery.closeFilters": "Filter schließen",
  "discovery.filters": "Filter",
  "discovery.contentType": "Inhaltstyp",
  "discovery.type.movies": "Filme",
  "discovery.type.series": "Serien",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Genres",
  "discovery.selectGenres": "Genres auswählen...",
  "discovery.tags": "Tags",
  "discovery.selectTags": "Tags auswählen...",
  "discovery.emptyTitle": "Noch keine Entdecken-Elemente",
  "discovery.emptyDescription":
    "Entdecken-Feeds erscheinen hier, sobald die Synchronisierung Daten hat.",
  "discovery.clearAll": "Alle löschen",
  "discovery.releaseYear": "Erscheinungsjahr",
  "discovery.studio": "Studio",
  "discovery.section.newOnStreaming": "Neu im Streaming",
  "discovery.section.newOnPhysical": "Neu auf Blu-ray",
  "discovery.section.allTimeFavorites": "Allzeit-Favoriten",
  "discovery.section.rightNow": "Gerade angesagt",
  "discovery.section.fromYourTaste": "Nach deinem Geschmack",
  "settings.profile": "Profil",
  "settings.general": "Allgemein",
  "settings.backups": "Sicherungen",
  "settings.enableFormLogin": "Anmeldung aktivieren",
  "settings.securityLoginSettings": "Anmeldeeinstellungen",
  "settings.securityPasswordMinLength": "Mindestlänge des Passworts",
  "settings.securitySessionDuration": "Anmeldung gültig für",
  "settings.securitySessionDurationInvalid":
    "Die Sitzungsdauer muss eine ganze Zahl von 1 bis 365 Tagen sein.",
  "settings.securityPasswordMinLengthInvalid":
    "Die Mindestlänge des Passworts muss mindestens {{min}} betragen.",
  "settings.openMediaServers": "Medienserver öffnen",
  "settings.securitySkipLocalIps": "Für lokale IPs überspringen",
  "settings.securitySkipLocalIpsHelp":
    "Wenn aktiviert, können Aufrufer aus 10.0.0.0/8, 172.16.0.0/12 oder 192.168.0.0/16 ohne Anmeldung auf Scryer zugreifen.",
  "settings.securityMcpEnabled": "MCP-Server erlauben",
  "settings.securityMcpEnabledHelp":
    "Erlaubt Coding-Agenten, die Skills von Scryer über MCP unter /mcp mit einem API-Schlüssel zu nutzen. Ist es aus, wird jede MCP-Anfrage abgelehnt; API-Schlüssel funktionieren weiterhin mit der GraphQL-API.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED ist gesetzt und bestimmt, ob der MCP-Server antwortet. Die gespeicherte Auswahl gilt, sobald die Variable entfernt ist.",
  "settings.securityLocalTrust": "Vertrauen im lokalen Netzwerk",
  "settings.securityLocalTrustHelp":
    "Der offene Admin-Modus und „Für lokale IPs überspringen“ vertrauen einer Anfrage aufgrund ihrer Herkunftsadresse. Diese Einstellungen schränken dieses Vertrauen ein.",
  "settings.securityLocalTrustProxyWarning":
    "Unsicher hinter einem Reverse Proxy, der keine Client-Adressen weiterleitet. Dann kommt jede Anfrage von der lokalen Adresse des Proxys und überspringt die Anmeldung.",
  "settings.securityAuthlessProxyWarning":
    "Ohne Anmeldung lässt Scryer jeden Aufrufer von einer lokalen Adresse zu. Hinter einem Reverse Proxy, der keine Client-Adressen weiterleitet, kommt jeder Besucher von der lokalen Adresse des Proxys und erhält vollen Zugriff.",
  "settings.securityRestrictLocalTrustToProxies":
    "Weitergeleiteten Adressen nur von vertrauenswürdigen Proxys vertrauen",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Wenn aktiv, gilt ein eingetragener vertrauenswürdiger Proxy nur dann als lokal, wenn er eine lokale Client-Adresse weiterleitet, und Weiterleitungs-Header anderer Aufrufer werden nicht vertraut. Lokale Aufrufer, die sich direkt verbinden, gelten weiterhin als lokal. Erfordert mindestens einen vertrauenswürdigen Proxy.",
  "settings.securityLocalTrustAllowedHosts": "Erlaubte Hostnamen",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Anfragen, denen aufgrund ihrer Adresse vertraut wird, müssen eine IP-Adresse, localhost, den Host der öffentlichen URL oder einen dieser Hostnamen nennen. Das verhindert DNS-Rebinding. Ein Name pro Zeile; leer lassen, um die Prüfung auszuschalten.",
  "settings.securityMfaConfigStepUp":
    "MFA-Bestätigung für Konfigurationsänderungen verlangen",
  "settings.securityMfaConfigStepUpHelp":
    "Wenn aktiviert, erfordern Änderungen an System- und Facettenkonfiguration eine kürzlich erfolgte MFA-Bestätigung.",
  "settings.securityMfaPasswordLogin": "MFA für Passwortanmeldung verlangen",
  "settings.securityMfaPasswordLoginHelp":
    "Wenn aktiviert, erfordert die Anmeldung mit Scryer-Benutzername und Passwort einen Einmalcode. Passkeys bleiben unverändert.",
  "settings.securityTotpJellyfinLogin": "MFA für Jellyfin-Anmeldung verlangen",
  "settings.securityTotpJellyfinLoginHelp":
    "Wenn aktiviert, erfordert die Anmeldung mit durchgereichtem Jellyfin-Passwort den registrierten Scryer-Passkey oder Authenticator-Faktor des Benutzers.",
  "settings.securitySavedPreference": "Gespeicherte Einstellung",
  "settings.securityEffectiveMode": "Wirksamer Laufzeitmodus",
  "settings.securityOverrideTitle": "Bereitstellungsüberschreibung aktiv",
  "settings.securityOverrideDescription":
    "Die Umgebungskonfiguration überschreibt derzeit die gespeicherte Einstellung. Ändere die Bereitstellungskonfiguration und starte Scryer neu, um einen anderen Laufzeitmodus zu erhalten.",
  "settings.securityOverrideReason": "Quelle der Überschreibung: {{override}}",
  "settings.securityModeEnabled": "Formularanmeldung aktiviert",
  "settings.securityModeDisabled": "Offener Admin-Modus",
  "settings.securityConfirmTitle": "Formularanmeldung aktivieren?",
  "settings.securityConfirmDescription":
    "Gib dein Passwort ein, bevor Scryer eine Anmeldung verlangt.",
  "settings.securityConfirmPassword": "Passwort",
  "settings.securityConfirmAction": "Aktivieren",
  "settings.securitySetAdminPasswordTitle": "Admin-Passwort festlegen",
  "settings.securitySetAdminPasswordDescription":
    "Dein Konto hat noch kein Passwort. Wähle jetzt eines, und Scryer aktiviert die Anmeldung damit.",
  "settings.securitySetAdminPasswordAction":
    "Passwort festlegen und aktivieren",
  "settings.securitySetAdminPasswordMinLength": "Mindestens {{count}} Zeichen.",
  "settings.securityPasswordTooShort":
    "Das Passwort muss mindestens {{count}} Zeichen lang sein.",
  "settings.securityDisableConfirmTitle": "Formularanmeldung deaktivieren?",
  "settings.securityDisableConfirmDescription":
    "Scryer kehrt nach dem Neuladen in den offenen Admin-Modus zurück.",
  "settings.securityDisableConfirmAction": "Deaktivieren",
  "settings.securityCredentialsInvalid": "Ungültiges Passwort.",
  "settings.securityCredentialsInsufficient":
    "Dieses Konto kann keine Einstellungen verwalten.",
  "settings.mfaStepUpTitle": "Bestätigen, um Einstellungen zu öffnen",
  "settings.securityAccessControl": "Zugriffskontrolle",
  "profile.apiKeyMfaTitle": "Bestätigen, um einen API-Schlüssel zu erstellen",
  "profile.apiKeyMfaDescription":
    "Gib einen Authenticator- oder Wiederherstellungscode ein, um mit dem Erstellen deines API-Schlüssels fortzufahren.",
  "profile.apiKeyMfaCode": "Authenticator- oder Wiederherstellungscode",
  "settings.mfaStepUpDescription":
    "Gib einen Authenticator-Code ein, bevor du Konfigurationseinstellungen ansiehst oder änderst.",
  "settings.mfaStepUpSubmit": "Weiter",
  "settings.mfaStepUpVerifying": "Wird überprüft...",
  "settings.mfaStepUpVerified": "Zugriff auf die Einstellungen bestätigt.",
  "settings.mfaStepUpFailed":
    "Der Code konnte nicht bestätigt werden. Versuche es erneut.",
  "settings.mfaStepUpRequiredAgain":
    "Die Bestätigung für die Einstellungen ist abgelaufen. Gib einen neuen Authenticator-Code ein, um fortzufahren.",
  "settings.mfaStepUpPolicyLoadFailed":
    "Status der Einstellungsbestätigung konnte nicht geladen werden",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Versuche es erneut, bevor du Konfigurationseinstellungen ansiehst oder änderst.",
  "settings.mfaStepUpPolicyRetry": "Erneut versuchen",
  "settings.securityEnabledSuccess": "Formularanmeldung aktiviert.",
  "settings.securityDisabledSuccess":
    "Formularanmeldung deaktiviert. Wird im offenen Admin-Modus neu geladen …",
  "settings.securityPreferenceSaved": "Sicherheitseinstellung gespeichert.",
  "settings.securityLoadFailed":
    "Sicherheitseinstellungen konnten nicht geladen werden.",
  "settings.securitySaveFailed":
    "Sicherheitseinstellungen konnten nicht gespeichert werden.",
  "settings.externalAuthLoginEnabled": "Anmeldung aktiviert",
  "settings.mediaServerLoginRequiresFormLogin":
    "Aktiviere die Formularanmeldung, bevor du die Anmeldung über Medienserver aktivierst.",
  "settings.openSecuritySettings": "Sicherheitseinstellungen öffnen",
  "settings.externalAuthLinkingEnabled": "Verknüpfung aktiviert",
  "settings.externalAccountInvites": "Einladungen für externe Konten",
  "settings.externalAccountInviteRequired":
    "Wähle einen Benutzer und ein Medienserver-Konto.",
  "settings.externalAccountInviteCreated":
    "Einladung für externes Konto erstellt.",
  "settings.externalAccountInviteFailed":
    "Einladung für externes Konto konnte nicht erstellt werden.",
  "settings.mediaServerUser": "Medienserver-Benutzer",
  "settings.mediaServerUserSearchPlaceholder": "Medienserver-Benutzer suchen",
  "settings.mediaServerUserSearchFailed":
    "Die Suche nach Medienserver-Benutzern ist fehlgeschlagen.",
  "settings.mediaServerUserPickerEmpty":
    "Keine Medienserver-Benutzer gefunden.",
  "settings.mediaServerUserPickerServerEmpty":
    "Auf diesem Server wurden keine Benutzer gefunden.",
  "settings.previousExternalAccountInvites": "Frühere Einladungen",
  "settings.noExternalAccountInvites":
    "Noch keine Einladungen für externe Konten.",
  "settings.externalAccountInviteStatusDisabled": "Deaktiviert",
  "settings.externalAccountInviteStatusLoggedIn": "Angemeldet",
  "settings.externalAccountInviteStatusPending": "Ausstehend",
  "settings.externalAccountInviteStatusActive": "Aktiv",
  "settings.externalAccountInviteProviderUser": "Anbieter-Benutzer",
  "settings.externalAccountInviteCreatedAt": "Erstellt",
  "settings.externalAccountInviteLastLogin": "Letzte Anmeldung",
  "settings.provider": "Anbieter",
  "settings.createInvite": "Einladung erstellen",
  "settings.users": "Benutzer",
  "settings.indexers": "Indexer",
  "settings.indexerSearch": "Indexer-Suche",
  "settings.indexerClients": "Client-Verwaltung",
  "indexerClients.endpoints": "Endpunkte",
  "indexerClients.existing": "Indexer-Clients",
  "indexerClients.none": "Noch keine Indexer-Clients.",
  "indexerClients.key": "Schlüssel",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "Schlüssel für {{name}} erneuern?",
  "indexerClients.revokeConfirmTitle": "Schlüssel für {{name}} widerrufen?",
  "indexerClients.mfaTitle": "Bestätigen, um Indexer-Clients zu ändern",
  "indexerClients.mfaDescription":
    "Gib einen Authenticator- oder Wiederherstellungscode ein, um mit dem Ändern der Indexer-Clients fortzufahren.",
  "indexerClients.secretOnce":
    "Speichere diesen Schlüssel jetzt. Er wird nicht erneut angezeigt.",
  "indexerClients.apiKey": "API-Schlüssel",
  "indexerClients.keyActive": "Schlüssel aktiv",
  "indexerClients.keyRevoked": "Schlüssel widerrufen",
  "indexerClients.lastUsed": "Zuletzt verwendet",
  "indexerClients.never": "Nie",
  "indexerClients.outcome.caps": "Antwort zu Fähigkeiten erstellt",
  "indexerClients.outcome.search": "Suchantwort erstellt",
  "indexerClients.outcome.partial": "Teilweise Suchantwort erstellt",
  "indexerClients.outcome.artifact": "Download abgerufen",
  "indexerClients.outcome.refused": "Anfrage abgelehnt",
  "indexerClients.outcome.unavailable": "Anfrage vorübergehend nicht verfügbar",
  "indexerClients.outcome.failed": "Anfrage fehlgeschlagen",
  "indexerClients.outcome.unknown": "Ergebnis nicht verfügbar",
  "indexerClients.edit": "Client bearbeiten",
  "indexerClients.rotate": "Schlüssel erneuern",
  "indexerClients.revoke": "Schlüssel widerrufen",
  "indexerClients.create": "Client erstellen",
  "indexerClients.name": "Client-Name",
  "indexerClients.protocols": "Erlaubte Protokolle",
  "indexerClients.grants": "Freigegebene Indexer",
  "indexerClients.allCategories": "Alle Kategorien auf diesem Indexer erlauben",
  "indexerClients.grantAll": "Jeden Indexer freigeben",
  "indexerClients.grantIndexer": "Indexer",
  "indexerClients.granted": "Freigegeben",
  "indexerClients.grantAllCategories": "Alle Kategorien",
  "indexerClients.enableRequiresKey":
    "Erneuere den Schlüssel, bevor du diesen Client aktivierst.",
  "indexerClients.error.enableRequiresKey":
    "Der Schlüssel dieses Clients wurde widerrufen. Erneuere den Schlüssel, bevor du ihn aktivierst.",
  "indexerClients.categories": "Erlaubte Kategorien",
  "indexerClients.noCategories":
    "Keine Kategorien ausgewählt: Dieser Indexer liefert dem Client keine Ergebnisse.",
  "indexerClients.save": "Client speichern",
  "indexerClients.keyChangeWarning":
    "Der aktuelle Schlüssel und seine Abruflinks funktionieren sofort nicht mehr. Aktualisiere das Tool mit einem neuen Schlüssel, um den Zugriff wiederherzustellen.",
  "indexerClients.error.session":
    "Melde dich mit deinem Konto an, um Indexer-Clients zu verwalten. Das Überspringen der Anmeldung für lokale IPs gilt nicht für Client-Schlüssel.",
  "indexerClients.error.permissions":
    "Zum Verwalten von Indexer-Clients ist jede Anwendungsberechtigung erforderlich.",
  "indexerClients.error.key":
    "Der Client-Schlüssel ist ungültig, widerrufen oder deaktiviert.",
  "indexerClients.error.unavailable":
    "Die Verwaltung von Indexer-Clients ist nicht verfügbar.",
  "indexerClients.error.missing":
    "Dieser Client existiert nicht mehr. Aktualisiere die Client-Liste.",
  "indexerClients.error.changed":
    "Dieser Client hat sich geändert. Aktualisiere die Client-Liste und öffne ihn erneut, bevor du speicherst.",
  "indexerClients.error.name":
    "Gib einen Client-Namen mit 1 bis 120 Byte ohne Steuerzeichen ein.",
  "indexerClients.error.grant":
    "Wähle vorhandene einzelne Indexer jeweils einmal aus, mit gültigen Kategorieeinschränkungen.",
  "indexerClients.error.revision":
    "Die Revisionskapazität dieses Clients ist erschöpft.",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Veraltet",
  "settings.pluginBlocked": "Gesperrt",
  "settings.pluginBlockedNotRunning": "Läuft nicht",
  "settings.pluginSource": "Quelle",
  "settings.pluginDocs": "Doku",
  "settings.pluginInstallManually": "Manuell installieren",
  "settings.pluginManualUploadTitle": "Lokale Datei hochladen",
  "settings.pluginManualUploadHelp":
    "Lade einen lokalen Plugin-Build hoch, um schnell zu iterieren. Scryer akzeptiert rohe .wasm-Dateien und .wasm.zst-Bundles.",
  "settings.pluginManualUploadSelect": "Plugin-Datei wählen",
  "settings.pluginManualUploadInstall": "Datei prüfen und installieren",
  "settings.pluginManualUploadNoFile": "Keine Plugin-Datei ausgewählt.",
  "settings.pluginManualUploadFormats":
    "Akzeptierte Formate: .wasm und .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Ein manuell hochgeladenes Plugin muss eine .wasm- oder .wasm.zst-Datei sein.",
  "settings.pluginManualUploadConfirmTitle":
    "Lokale Plugin-Datei installieren?",
  "settings.pluginManualUploadConfirmDescription":
    "Du bist dabei, nicht verifizierten lokalen Plugin-Code in Scryer auszuführen. Installiere nur Dateien, die du selbst gebaut hast oder denen du ausdrücklich vertraust.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Mir ist klar, dass dieses Plugin eigenen Code mit den in seinem Manifest deklarierten Berechtigungen ausführt.",
  "settings.pluginManualUploadConfirmAction": "Lokales Plugin installieren",
  "settings.pluginManualRepoTitle": "Installation aus GitHub-Repo",
  "settings.pluginManualRepoHelp":
    "Installiere ein nicht verifiziertes Plugin direkt aus einem GitHub-Plugin-Repository, das das Scryer-Plugin-Katalogformat veröffentlicht.",
  "settings.pluginManualRepoUrl": "GitHub-Plugin-Repo",
  "settings.pluginInspectManual": "Repo prüfen",
  "settings.proxies": "Proxys",
  "settings.proxyUsername": "Benutzername",
  "settings.proxyPassword": "Passwort",
  "settings.proxyCredentialsStored": "Zugangsdaten hinterlegt",
  "settings.proxyCredentialUnchanged": "Unverändert",
  "settings.proxyClearCredentials": "Gespeicherte Zugangsdaten löschen",
  "settings.proxyCredentialsHelp":
    "Zugangsdaten werden verschlüsselt gespeichert und nie wieder angezeigt. Lassen Sie beide Felder leer, wenn der Proxy keine benötigt.",
  "settings.proxyCredentialsStoredHelp":
    "Für diesen Proxy sind Zugangsdaten hinterlegt. Lassen Sie die Felder leer, um sie zu behalten, oder geben Sie neue Werte ein, um sie zu ersetzen.",
  "settings.proxyRemoteDns": "DNS am Proxy auflösen",
  "settings.proxyRemoteDnsHelp":
    "DNS am Proxy aufzulösen entspricht dem socks5h-Verhalten: Der Proxy löst die Ziel-Hostnamen auf, nicht dieser Rechner.",
  "settings.proxiesHelp":
    "Proxys leiten den Verkehr der Indexer und Download-Clients weiter, denen sie zugewiesen sind. Ein Solver beantwortet Browser-Challenges, ein Standard-Proxy ist ein HTTP- oder SOCKS-Hop, und ein Tunnel baut seinen eigenen Transport auf.",
  "settings.proxyFamilySolver": "Löser",
  "settings.proxyFamilyStandard": "Standard",
  "settings.proxyFamilyTunnel": "Tunnel",
  "settings.proxyFamilyOther": "Sonstige",
  "settings.proxyHealth": "Zustand",
  "settings.proxyLastError": "Letzter Fehler",
  "settings.proxyHealthHealthy": "In Ordnung",
  "settings.proxyHealthUnhealthy": "Gestört",
  "settings.proxyEmpty": "Keine Proxys konfiguriert.",
  "settings.proxyTest": "Testen",
  "settings.proxyTestTitle": "{{name}} testen",
  "settings.proxyTestUrl": "Test-URL",
  "settings.proxyTestDescription":
    "Ruft diese URL über den gespeicherten Proxy ab und zeigt die vom Endpunkt gemeldete öffentliche IP.",
  "settings.proxyTestSolverDescription":
    "Lässt den Solver diese URL abrufen und zeigt seine ausgehende IP. Das prüft das Abrufen, aber nicht das Lösen von Challenges oder die Route, die anderer Scryer-Verkehr nimmt.",
  "settings.proxyTestRunning": "Ausgehende Verbindung wird getestet…",
  "settings.proxyTestExitIp": "Ausgangs-IP des Proxys",
  "settings.proxyTestSolverIp": "Ausgangs-IP des Solvers",
  "settings.proxyTestNoIp": "Die Antwort enthielt keine erkennbare IP.",
  "settings.proxyTimeout": "Zeitlimit",
  "settings.proxyCreateNew": "Proxy verbinden",
  "settings.proxyCreate": "Proxy erstellen",
  "settings.proxyUpdate": "Proxy aktualisieren",
  "settings.proxyDeleteConfirmDescription": "Proxy {{name}} löschen?",
  "settings.proxyValidation": "Name und Basis-URL sind erforderlich.",
  "settings.proxyEndpoint": "Endpunkt",
  "settings.proxyEndpointHelp":
    "ssh://host:port. Ohne Angabe wird Port 22 verwendet.",
  "settings.proxyAssignment": "Proxy",
  "settings.proxyDirect": "Direkt (kein Proxy)",
  "settings.proxyMissing": "Fehlender Proxy",
  "settings.proxyMissingHelp": "Der zugewiesene Proxy wurde nicht gefunden.",
  "settings.proxyDisabledHelp": "Der zugewiesene Proxy ist deaktiviert.",
  "settings.proxyDisabledSuffix": "(deaktiviert)",
  "settings.proxyClearPassword": "Gespeichertes Passwort entfernen",
  "settings.proxyTunnelAuthHelp":
    "SSH erfordert einen Benutzernamen und einen privaten Ed25519-Schlüssel. Passwortauthentifizierung wird nicht unterstützt.",
  "settings.proxyPrivateKey": "Privater Schlüssel",
  "settings.proxyPrivateKeyHelp":
    "Es werden ausschließlich Ed25519-Schlüssel unterstützt; erzeugen Sie einen mit `ssh-keygen -t ed25519` und fügen Sie den privaten OpenSSH-Schlüssel hier ein.",
  "settings.proxyPrivateKeyStored": "Privater Schlüssel gesetzt",
  "settings.proxyPrivateKeyUnchanged":
    "Ein privater Schlüssel ist gespeichert. Fügen Sie einen neuen ein, um ihn zu ersetzen.",
  "settings.proxyClearPrivateKey": "Gespeicherten privaten Schlüssel entfernen",
  "settings.proxyPrivateKeyPassphrase": "Schlüssel-Passphrase",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Nur nötig, wenn der private Schlüssel mit einer Passphrase geschützt ist.",
  "settings.proxyHostKey": "Host-Schlüssel",
  "settings.proxyHostKeyPinnedAt": "Angeheftet {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Noch nicht angeheftet. Die erste erfolgreiche Verbindung heftet den Host-Schlüssel des Servers an.",
  "settings.proxyHostKeyReset": "Host-Schlüssel zurücksetzen",
  "settings.proxyHostKeyResetDescription":
    "Den angehefteten Host-Schlüssel verwerfen. Die nächste Verbindung vertraut dem angebotenen Schlüssel und heftet ihn an; tun Sie das nur, wenn sich der Schlüssel des Servers tatsächlich geändert hat.",
  "settings.proxyValidationTunnelUsername":
    "Ein Tunnel benötigt einen Benutzernamen.",
  "settings.proxyValidationTunnelAuth":
    "Ein SSH-Tunnel benötigt einen privaten Ed25519-Schlüssel.",
  "settings.downloadClientProxyHelp":
    "Jede Proxy-Art kann zugewiesen werden. Ein Challenge-Solver hat keine Wirkung auf einen nativen Client, dessen Anfragen nicht von einem Plugin-Gast gestellt werden.",
  "status.proxyCreated": "Proxy erstellt.",
  "status.proxyUpdated": "Proxy aktualisiert.",
  "status.proxyDeleted": "Proxy {{name}} gelöscht.",
  "status.proxyTestPassed": "Proxy-Test erfolgreich.",
  "status.proxyTestFailed": "Proxy-Test fehlgeschlagen.",
  "status.editingProxy": "Proxy {{name}} wird bearbeitet.",
  "status.proxyHostKeyReset":
    "Host-Schlüssel für {{name}} zurückgesetzt. Die nächste Verbindung heftet den Server erneut an.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:port. Port 51820 wird verwendet, wenn Sie ihn weglassen.",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard-Schlüssel sind 32 Bytes Base64, genau so, wie `wg genkey` sie ausgibt (44 Zeichen, die auf `=` enden)",
  "settings.proxyPeerPublicKey": "Öffentlicher Schlüssel der Gegenstelle",
  "settings.proxyPeerPublicKeyHelp":
    "Die `PublicKey`-Zeile aus dem Abschnitt `[Peer]` des Servers. Ein öffentlicher Schlüssel ist öffentlich und wird daher vollständig angezeigt.",
  "settings.proxyPresharedKey": "Vorgeteilter Schlüssel",
  "settings.proxyPresharedKeyHelp":
    "Optional. Die `PresharedKey`-Zeile, falls der Server einen verwendet.",
  "settings.proxyPresharedKeyStored": "Vorgeteilter Schlüssel gesetzt",
  "settings.proxyPresharedKeyUnchanged":
    "Ein vorgeteilter Schlüssel ist gespeichert. Fügen Sie einen neuen ein, um ihn zu ersetzen.",
  "settings.proxyClearPresharedKey":
    "Gespeicherten vorgeteilten Schlüssel löschen",
  "settings.proxyTunnelAddresses": "Adressen",
  "settings.proxyTunnelAddressesHelp":
    "Die `Address`-Zeile aus dem Abschnitt `[Interface]`, zum Beispiel 10.6.0.2/32. Eine pro Zeile oder durch Kommas getrennt.",
  "settings.proxyTunnelDnsServers": "DNS-Server",
  "settings.proxyTunnelDnsServersHelp":
    "Optionale Resolver, die über den Tunnel erreicht werden, einer pro Zeile oder durch Kommas getrennt. Ohne sie müssen Ziele über IP-Adressen angesprochen werden.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Optional, zwischen {{min}} und {{max}}. Leer lassen für den Standardwert {{default}}.",
  "settings.proxyTunnelKeepalive": "Keepalive",
  "settings.proxyTunnelKeepaliveHelp":
    "Optional, in Sekunden. Leer lassen für den Standardwert {{default}}, oder 0 setzen, um Keepalive abzuschalten.",
  "settings.proxyTunnelPublicKey": "Öffentlicher Schlüssel dieses Tunnels",
  "settings.proxyTunnelPublicKeyHelp":
    "Fügen Sie dies als `PublicKey`-Zeile in den Abschnitt `[Peer]` des Servers ein.",
  "settings.proxyTunnelPublicKeyPending":
    "Wird gespeichert, sobald der private Schlüssel hinterlegt ist.",
  "settings.proxyTunnelPublicKeyCopy": "Kopieren",
  "settings.proxyImportConfig": "WireGuard-Konfiguration importieren",
  "settings.proxyImportConfigHelp":
    "Fügen Sie die gesamte Konfiguration Ihres VPN-Anbieters ein oder wählen Sie die .conf-Datei aus; die Felder unten werden daraus gefüllt. Jedes Feld nimmt auch eine einzelne eingefügte Zeile an.",
  "settings.proxyImportConfigApply": "Formular füllen",
  "settings.proxyImportConfigFile": "Datei auswählen",
  "status.proxyImportConfigFilled":
    "Formular aus der WireGuard-Konfiguration gefüllt.",
  "status.proxyImportConfigUnreadable":
    "Das sieht nicht nach einer WireGuard-Konfiguration aus.",
  "status.proxyImportConfigFirstPeer":
    "Sie enthält {{count}} Peers; nur der erste wurde importiert.",
  "status.proxyImportConfigIgnored":
    "{{keys}} ignoriert, da ein Tunnel-Proxy dies nicht verwendet.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard benötigt einen privaten Schlüssel.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard benötigt den öffentlichen Schlüssel der Gegenstelle.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard benötigt mindestens eine Schnittstellenadresse, zum Beispiel 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} sieht nicht wie ein WireGuard-Schlüssel aus: Sie sind 32 Bytes Base64, genau so, wie `wg genkey` sie ausgibt (44 Zeichen, die auf `=` enden).",
  "settings.proxyValidationWireguardMtu":
    "Die Tunnel-MTU muss zwischen {{min}} und {{max}} liegen.",
  "settings.proxyValidationWireguardKeepalive":
    "Keepalive ist eine ganze Zahl von Sekunden; 0 schaltet es ab.",
  "status.proxyTunnelPublicKeyCopied": "Öffentlicher Schlüssel kopiert.",
  "settings.qualityProfiles": "Qualitätsprofile",
  "settings.downloadClients": "Download-Clients",
  "settings.mediaServers": "Medienserver",
  "settings.downloadClientRouting": "Download-Client-Routing",
  "settings.moviesSettings": "Film-Einstellungen",
  "settings.seriesSettings": "Serien-Einstellungen",
  "settings.animeSettings": "Anime-Einstellungen",
  "facetSettings.general": "Allgemein",
  "facetSettings.quality": "Qualität",
  "facetSettings.renaming": "Umbenennung",
  "facetSettings.routing": "Routing",
  "facetSettings.scoringPersona": "Scoring-Persona",
  "facetSettings.scoringPersonaOverrideLabel": "Persona-Überschreibung",
  "facetSettings.scoringPersonaUseDefault": "Profil-Standard verwenden",
  "facetSettings.scoringBehavior": "Scoring-Verhalten",
  "facetSettings.scoringBehaviorHint":
    "Wie Releases bei der Suche bewertet werden. Wird durch die Persona bestimmt. Bearbeite das Qualitätsprofil für feinere Kontrolle.",
  "persona.trait.balanced.source":
    "Quelle: Standard-Präferenzen (BluRay > WEB-DL > WEB-Rip)",
  "persona.trait.balanced.audio": "Audio: ausgewogene Codec-Gewichtung",
  "persona.trait.balanced.x265": "x265: unter 4K bestraft",
  "persona.trait.balanced.size":
    "Dateigröße: übergroße Dateien werden abgewertet",
  "persona.trait.balanced.remux": "Remux: standardmäßig nicht priorisiert",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision und HDR10 belohnt",
  "persona.trait.audiophile.source": "Quelle: BluRay stark bevorzugt",
  "persona.trait.audiophile.audio":
    "Audio: verlustfreie Codecs stark gewichtet (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: unter 4K stark bestraft",
  "persona.trait.audiophile.size": "Dateigröße: größere Dateien bevorzugt",
  "persona.trait.audiophile.remux": "Remux: sehr hoher Bonus",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision stark belohnt",
  "persona.trait.efficient.source": "Quelle: WEB-DL und WEB-Rip bevorzugt",
  "persona.trait.efficient.audio":
    "Audio: verlustbehaftete Codecs akzeptabel (DDP bevorzugt)",
  "persona.trait.efficient.x265": "x265: bei allen Auflösungen belohnt",
  "persona.trait.efficient.size":
    "Dateigröße: kompakte Encodes bevorzugt, übergroße Dateien werden stark abgewertet",
  "persona.trait.efficient.remux": "Remux: nicht priorisiert",
  "persona.trait.efficient.hdr": "HDR: Standard",
  "persona.trait.compatible.source": "Quelle: WEB-DL bevorzugt",
  "persona.trait.compatible.audio":
    "Audio: DDP und AAC für breite Geräteunterstützung priorisiert",
  "persona.trait.compatible.x265": "x265: H.264 gegenüber H.265 bevorzugt",
  "persona.trait.compatible.size":
    "Dateigröße: übergroße Dateien werden abgewertet",
  "persona.trait.compatible.remux": "Remux: nicht priorisiert",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision bestraft (Kompatibilitätsrisiko)",
  "settings.moviesLibrarySettings": "Film-Medieneinstellungen",
  "settings.seriesLibrarySettings": "Serien-Medieneinstellungen",
  "libraryFilter.all": "Alle Bibliotheken",
  "libraryFilter.selectedCount": "{{count}} Bibliotheken",
  "settings.librariesLabel": "Bibliotheken",
  "settings.libraryNameLabel": "Bibliotheksname",
  "settings.libraryNamePlaceholder": "Kinder",
  "settings.libraryNewButton": "Neue Bibliothek",
  "settings.librarySaveAndScanButton": "Speichern & scannen",
  "settings.librarySaveOnlyButton": "Nur speichern",
  "settings.libraryDeleteButton": "Bibliothek löschen",
  "settings.libraryDeleteConfirm":
    "{{name}} löschen? Mediendateien auf dem Datenträger werden nicht entfernt.",
  "settings.libraryRemoveRootsTitle": "Stammordner entfernen",
  "settings.libraryRemoveRootsConfirm":
    "Das Entfernen von {{paths}} entfernt auch jeden Titel darunter aus dem Katalog. Mediendateien auf dem Datenträger werden nicht entfernt.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} Titel)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} Titel)",
  "settings.libraryRootsRemovedTitles":
    "Bibliothek gespeichert. Aus dem Katalog entfernte Titel: {{count}}.",
  "settings.libraryEmpty": "Keine Bibliotheken verfügbar.",
  "settings.libraryCreated": "Bibliothek erstellt.",
  "settings.librarySaved": "Bibliothek gespeichert.",
  "settings.libraryDeleted": "Bibliothek gelöscht.",
  "settings.librarySaveFailed": "Bibliothek konnte nicht gespeichert werden.",
  "settings.libraryDeleteFailed": "Bibliothek konnte nicht gelöscht werden.",
  "settings.libraryDeleteQueued":
    "Die Bibliothek wird gelöscht. Sie bleibt aufgeführt, bis ihre Titel entfernt sind.",
  "settings.libraryDeleteProgressClearing":
    "Titeldatensätze werden geleert: {{processed}} von {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Titel werden entfernt: {{processed}} von {{total}}",
  "settings.librarySettingsLoadFailed":
    "Bibliothekseinstellungen konnten nicht geladen werden.",
  "settings.libraryRequiredAudioLabel": "Erforderliches Audio",
  "settings.libraryEffectiveAudio": "Wirksam: {{value}}",
  "settings.libraryEffectiveValue": "Wirksam: {{value}}",
  "settings.searchLanguages": "Sprachen für die Release-Suche",
  "settings.searchLanguagesHelp":
    "Release-Namen, nach denen zusätzlich gesucht wird, in dieser Reihenfolge. Automatische Suchen greifen ersatzweise darauf zurück; interaktive Suchen probieren alle.",
  "settings.searchAliases": "Eigene Release-Namen",
  "settings.searchAliasesHelp": "Trenne Namen durch Semikolons",
  "settings.libraryMetadataLanguageLabel": "Metadatensprache",
  "settings.libraryEffectiveMetadataLanguage": "Wirksam: {{value}}",
  "settings.librarySeasonFoldersLabel": "Staffelordner",
  "settings.libraryEffectiveSeasonFolders": "Wirksam: {{value}}",
  "settings.libraryInheritGlobal": "Globalen Standard übernehmen",
  "settings.useSeasonFoldersLabel": "Staffelordner verwenden",
  "settings.useSeasonFoldersHelp":
    "Lege Folgendateien in ihrem Staffel- oder Specials-Ordner ab.",
  "settings.libraryQualityProfileLabel": "Qualitätsprofil",
  "settings.libraryRequestQualityProfilesLabel": "Profile für Anfragen",
  "settings.libraryRequestQualityProfilesHelp":
    "Leer lassen, damit Anfragen das Qualitätsprofil der Bibliothek verwenden.",
  "settings.libraryInheritFacet": "Katalogstandard übernehmen",
  "settings.libraryCustomRouting": "Eigenes Bibliotheks-Routing",
  "settings.libraryEffectiveProfile": "Wirksam: {{value}}",
  "settings.libraryScoringPersonaLabel": "Bewertungspersona",
  "settings.libraryEffectivePersona": "Wirksam: {{value}}",
  "settings.rootFoldersLabel": "Stammordner",
  "settings.rootFoldersEmpty":
    "Keine Stammordner konfiguriert. Füge mindestens einen Pfad hinzu.",
  "settings.rootFoldersHelp":
    "Stammordner sind die obersten Verzeichnisse, in denen Medien gespeichert werden. Der markierte Ordner ist der Standard für neue Titel.",
  "settings.rootFolderAdd": "Stammordner hinzufügen",
  "settings.rootFolderEdit": "Stammordner bearbeiten",
  "settings.rootFolderConflict":
    "Dieser Stammordner wird bereits von {{libraries}} verwendet.",
  "settings.rootFolderSetDefault": "Als Standard festlegen",
  "settings.rootFolderInvalid": "Ungültig",
  "settings.rootFolderInvalidTooltip":
    "Scryer konnte diesen Stammordner vom Host aus nicht durchsuchen.",
  "settings.rootFolderValidationUnavailable":
    "Die Prüfung der Stammordner ist vorübergehend nicht verfügbar. Gespeicherte Pfade wurden nicht als ungültig markiert.",
  "settings.unsavedLibraryChangesTitle": "Ungespeicherte Bibliotheksänderungen",
  "settings.unsavedLibraryChangesConfirm":
    "Ungespeicherte Bibliotheksänderungen verwerfen und diese Seite verlassen?",
  "settings.libraryScanTitle": "Bibliothek scannen",
  "settings.libraryScanButton": "Bibliothek scannen",
  "settings.libraryScanRunning": "Bibliothek wird gescannt…",
  "settings.libraryScanSummary":
    "{{imported}} importiert, {{skipped}} übersprungen, {{unmatched}} nicht zugeordnet.",
  "settings.libraryScanFailed": "Bibliotheksscan fehlgeschlagen.",
  "settings.libraryScanCancel": "Abbrechen",
  "settings.libraryScanRunInBackground": "Im Hintergrund ausführen",
  "settings.libraryScanCancelFailed":
    "Der Bibliotheksscan konnte nicht abgebrochen werden.",
  "settings.libraryScanCanceledSummary":
    "Bibliotheksscan abgebrochen. {{imported}} importiert, {{skipped}} übersprungen, {{unmatched}} nicht übereinstimmend.",
  "settings.libraryScanToastTitle": "{{facet}}-Bibliotheksscan",
  "settings.libraryScanDiscovering": "Titel werden erkannt…",
  "settings.libraryScanProgressPending": "Warte auf Erkennung…",
  "settings.libraryScanProgressCalculatingTotal": "Gesamtzahl wird berechnet…",
  "settings.libraryScanProgressScannedCount": "{{count}} gescannt",
  "settings.libraryScanTitleMatch": "Titelabgleich",
  "settings.libraryScanFilesScanned": "Medienanalyse",
  "settings.libraryScanNoTitleMatchNeeded": "Kein Titelabgleich erforderlich",
  "settings.libraryScanNoFilesToScan": "Keine Medienanalyse erforderlich",
  "settings.libraryScanAlreadyRunning":
    "{{facet}} Bibliotheksscan wird bereits ausgeführt.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "{{count}} Titel gefunden · Medien werden analysiert…",
  "settings.libraryScanDoneSubtitle": "Scan abgeschlossen · {{count}} Titel",
  "settings.libraryScanIssuesSubtitle":
    "Mit Problemen abgeschlossen · {{count}} Titel",
  "settings.libraryScanFailedSubtitle": "Scan fehlgeschlagen",
  "settings.libraryScanCanceledSubtitle": "Scan abgebrochen",
  "settings.libraryScanBadgeDone": "Fertig",
  "settings.libraryScanBadgeReview": "Prüfen",
  "settings.libraryScanBadgeFailed": "Fehlgeschlagen",
  "settings.libraryScanBadgeCanceled": "Abgebrochen",
  "settings.libraryScanViewTitles": "{{count}} Titel ansehen",
  "settings.libraryScanReviewUnmatched": "{{count}} nicht zugeordnete prüfen",
  "jobs.title": "Jobs",
  "jobs.schedule": "Zeitplan",
  "jobs.never": "Nie",
  "jobs.runSummaryCompleted": "Abgeschlossen",
  "jobs.runSummaryRunning": "Wird ausgeführt",
  "jobs.recentRuns": "Letzte Ausführungen",
  "jobs.loadingRecentRuns": "Letzte Läufe werden geladen…",
  "jobs.noRunsYet": "Noch keine Ausführungen protokolliert.",
  "jobs.healthCheckIssues": "Probleme bei der Gesundheitsprüfung",
  "jobs.fullHashBackfillFailures": "Dateien, die nicht gehasht werden konnten",
  "jobs.fullHashBackfillFailuresMore":
    "…und {{count}} weitere, nicht aufgeführt",
  "jobs.nextRunPrefix": "Nächste Ausführung: {{value}}",
  "jobs.nothingToDo": "Nichts zu tun, {{value}} geprüft",
  "jobs.startedAt": "Gestartet {{value}}",
  "jobs.completedAt": "Abgeschlossen {{value}}",
  "jobs.failedToTrigger": "Job konnte nicht gestartet werden",
  "jobs.column.name": "Name",
  "jobs.column.schedule": "Zeitplan",
  "jobs.column.nextRun": "Nächste Ausführung",
  "jobs.column.lastRun": "Letzte Ausführung",
  "jobs.column.status": "Status",
  "jobs.action.run": "Ausführen",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Dieser Zeitplan ist nicht mehr gültig, daher wird das Skript nicht danach ausgeführt. Bearbeite das Skript, um einen neuen Zeitplan zu wählen.",
  "jobs.scheduleReason.unknown":
    "Dieser Zeitplan kann nicht ausgewertet werden, daher wird das Skript nicht danach ausgeführt.",
  "jobs.action.runNow": "Jetzt ausführen",
  "jobs.cancelSearchRequested":
    "Abbruch angefordert. Der aktuelle Suchschritt wird beendet, bevor die übrigen Schritte gestoppt werden.",
  "jobs.cancelSearchNotRunning": "Diese Suche läuft nicht mehr.",
  "jobs.cancelSearchFailed": "Die Suche konnte nicht abgebrochen werden.",
  "jobs.action.runArtworkNow": "Jetzt ausführen (Zeitplan übergehen)",
  "jobs.status.idle": "Inaktiv",
  "jobs.status.queued": "In Warteschlange",
  "jobs.status.discovering": "Erkennung läuft",
  "jobs.status.running": "Wird ausgeführt",
  "jobs.status.completed": "Abgeschlossen",
  "jobs.status.warning": "Warnung",
  "jobs.status.failed": "Fehlgeschlagen",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} Download-Arbeitsbereich(e) belegen {{bytes}} Byte an entpackten Archiven",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} Download(s) konnten bei keinem Versuch entpackt werden; wiederhole ihren Import, um es erneut zu versuchen",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "{{unmarked}} Element(e) in den .scry-ex-Ordnern der Bibliotheks-Stammordner stammen nicht von Scryer und bleiben unangetastet",
  "jobs.triggerSource.manual": "Manuell",
  "jobs.triggerSource.scheduledStartup": "Geplanter Start",
  "jobs.triggerSource.scheduledInterval": "Geplantes Intervall",
  "jobs.triggerSource.scheduledDaily": "Täglich geplant",
  "jobs.triggerSource.systemInternal": "Systemintern",
  "jobs.builtin.title": "Auftragsplan",
  "jobs.custom.title": "Deine Aufträge",
  "jobs.custom.description":
    "Skripte, die du nach Zeitplan oder bei Bedarf ausführst.",
  "jobs.custom.add": "Auftrag hinzufügen",
  "jobs.custom.addTitle": "Auftrag hinzufügen",
  "jobs.custom.editTitle": "Auftrag bearbeiten",
  "jobs.custom.editorDescription":
    "Schreibe ein Skript oder verweise auf eines auf dem Datenträger und wähle dann, wann es läuft.",
  "jobs.custom.empty":
    "Noch keine Aufträge. Füge ein Skript hinzu, um es nach Zeitplan auszuführen.",
  "jobs.custom.edit": "Auftrag bearbeiten",
  "jobs.custom.enable": "Auftrag aktivieren",
  "jobs.custom.disable": "Auftrag deaktivieren",
  "jobs.custom.disabled": "Deaktiviert",
  "jobs.custom.delete": "Auftrag löschen",
  "jobs.custom.capturedOutput": "Erfasste Ausgabe",
  "jobs.custom.noOutput": "Noch keine Läufe mit erfasster Ausgabe.",
  "jobs.custom.started": "Gestartet",
  "jobs.custom.duration": "Dauer",
  "jobs.custom.exitCode": "Exit-Code",
  "deletePreview.counting": "Anzahl der zu löschenden Dateien...",
  "deletePreview.error": "Die Löschvorschau kann nicht vorbereitet werden.",
  "deletePreview.folderUnknown":
    "Scryer kann nicht erkennen, welcher Ordner die Dateien dieses Titels enthält, und löscht daher nichts von der Festplatte.",
  "deletePreview.removeFromCatalogOnly": "Nur aus dem Katalog entfernen",
  "deletePreview.files": "Dateien",
  "deletePreview.media": "Medien",
  "deletePreview.subtitles": "Untertitel",
  "deletePreview.images": "Bilder",
  "deletePreview.other": "Andere",
  "deletePreview.folders": "Ordner",
  "deletePreview.samplePaths": "Beispielpfade",
  "deletePreview.confirmPrompt":
    "Geben Sie DELETE ein, um den Löschvorgang zu bestätigen.",
  "deletePreview.linkedFilm.heading":
    "Diese Filmdatei wird mit {{names}} geteilt.",
  "deletePreview.linkedFilm.anotherTitle": "einem anderen Titel",
  "deletePreview.linkedFilm.thisNameOnly": "Nur diesen Namen entfernen",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} behält seinen Namen, und die Datei bleibt auf dem Datenträger.",
  "deletePreview.linkedFilm.bothNames": "Beide Namen entfernen",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Entfernt auch die Filmdatei von {{names}}; der Titel bleibt in der Bibliothek. Die Datei wird vom Datenträger entfernt.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Löscht auch die Filmdatei von {{names}}. Beide Titel bleiben erhalten.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · Dateien: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Sie können den Namen des anderen Titels nicht entfernen, daher kann nur der Name dieses Titels entfernt werden.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} Titel außerhalb dieser Auswahl",
  "title.filmLink.linked":
    "Beide Titel teilen sich eine Datei auf dem Datenträger.",
  "title.filmLink.broken":
    "Diese Titel teilen sich keine Datei auf dem Datenträger mehr.",
  "title.filmLink.none":
    "Jeder Titel hat seine eigene Datei auf dem Datenträger.",
  "title.filmLink.link": "Eine Datei teilen",
  "title.filmLink.unlink": "Teilen beenden",
  "title.filmLink.linkedStatus":
    "Die beiden Titel teilen sich jetzt eine Datei.",
  "title.filmLink.unlinkedStatus":
    "Die beiden Titel teilen sich keine Datei mehr. Beide Namen bleiben bestehen.",
  "title.filmLink.addRefused":
    "Der Film wurde hinzugefügt, aber seine Datei wurde nicht geteilt: {{reason}}",
  "title.filmLink.addHeading": "Eine bereits vorhandene Datei teilen",
  "title.filmLink.addNone": "Keine Datei teilen",
  "title.filmLink.addShareWith": "Die Datei teilen, die {{name}} bereits hat",
  "title.filmLink.addShareHint":
    "Eine Datei auf dem Datenträger bedient beide Titel.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Dieser Film ist nicht der Film, den der Serienfilm nennt.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "Einer dieser Titel ist bereits mit einem anderen Eintrag für diesen Film gekoppelt.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Beide Titel haben bereits eine eigene Datei.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "Ein Titel hat mehr als eine Datei für diesen Film, daher ist unklar, welche geteilt werden soll.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "Die beiden Titel liegen auf verschiedenen Volumes, auf denen sich keine Datei teilen lässt.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "Der Datenträger mit diesen Titeln kann keine Datei unter zwei Namen teilen.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Die geteilte Datei konnte nicht bestätigt werden und wurde daher wieder entfernt.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Eine andere Datei trägt bereits den Namen, den die geteilte Datei bekommen würde.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED":
    "Die Datei konnte nicht geteilt werden.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "Die Datei wurde auf dem Datenträger geteilt, aber ihr Datensatz konnte nicht gespeichert werden. Der neue Name wurde belassen.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "Das Qualitätsprofil des anderen Titels hat diese Datei nicht akzeptiert, daher behielt er seine eigene.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "Die Facette des anderen Titels ist ausgeschaltet, daher blieb seine Datei unverändert.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Ein Titel wurde auf ein anderes Volume verschoben, daher teilen sich die beiden keine Datei mehr.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "Die beiden Namen enthalten nicht mehr dieselbe Datei.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Wähle, ob nur dieser Name oder beide Namen entfernt werden sollen.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Das Entfernen beider Namen erfordert auch die Berechtigung, den anderen Titel zu verwalten.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "Der erste Name wurde entfernt, aber die Datei des anderen Titels wurde behalten.",
  "settings.movieSettingsSaved": "Film-Einstellungen gespeichert.",
  "settings.seriesSettingsSaved": "Serien-Einstellungen gespeichert.",
  "settings.qualityProfileSection": "Qualitätsprofil",
  "settings.qualityProfileGlobalLabel": "Standard-Qualitätsprofil (global)",
  "settings.qualityProfileNameRequired":
    "Qualitätsprofilname ist erforderlich.",
  "settings.qualityProfileNameDuplicate":
    "Namen von Qualitätsprofilen müssen eindeutig sein.",
  "settings.qualityProfileGlobalHelp":
    "Wird verwendet, wenn eine Kategorie dies nicht überschreibt.",
  "settings.qualityProfileOverrideLabel":
    "{{category}} Qualitätsüberschreibung",
  "settings.qualityProfileOverridesLabel":
    "Qualitätsprofil-Überschreibungen nach Kategorie",
  "settings.qualityProfileOverrideHelp":
    "Verwende 'Vererben', um auf den globalen Standard für diese Inhaltskategorie zurückzufallen.",
  "settings.qualityProfileInheritLabel": "Von global erben",
  "settings.qualityProfileInheritNamed": "Von global erben ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "Qualitätsprofil-Katalog ist kein gültiges JSON.",
  "settings.qualityProfileUnknown": 'Unbekannte Qualitätsprofil-ID "{{id}}".',
  "settings.qualitySettingsSaved": "Qualitätseinstellungen gespeichert.",
  "settings.audioLanguagePreferences": "Bevorzugte Audiosprachen",
  "settings.audioLanguagePreferencesInfo":
    "Ordnet Releases nach Audiosprache, ohne welche abzulehnen. Anders als bei erforderlichen Sprachen wird ein Release ohne diese Sprachen trotzdem genommen, wenn es nichts Besseres gibt, und ersetzt, sobald ein besseres auftaucht.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Abweichende Werte für diese Bibliothek. Leer gelassen oder auf Vererben gestellt, gilt die Katalogvorgabe.",
  "settings.audioPreferredLanguages": "Bevorzugte Sprachen",
  "settings.audioPreferredLanguagesHint":
    "In Reihenfolge der Präferenz. Ein Release mit der ersten Sprache steht vor einem, das nur die zweite hat, und so weiter. Eine Datei ohne jede davon bleibt Upgrade-Ziel.",
  "settings.audioPreferredMoveUp": "{{language}} nach oben",
  "settings.audioPreferredMoveDown": "{{language}} nach unten",
  "settings.audioOptionalLanguages": "Optionale Sprachen",
  "settings.audioOptionalLanguagesHint":
    "Schön zu haben. Bei gleicher Qualität gewinnt das Release mit mehr dieser Sprachen.",
  "settings.audioOptionalKeepSearching":
    "Weiter nach optionalen Sprachen suchen",
  "settings.audioOptionalKeepSearchingHint":
    "Ist es an, bleibt eine Datei ohne optionale Sprachen Upgrade-Ziel. Ist es aus, ersetzen solche Releases sie trotzdem, wenn sie gefunden werden, aber es wird nicht gezielt danach gesucht.",
  "settings.downloadClientRoutingSaved": "Download-Client-Routing gespeichert.",
  "settings.downloadClientRoutingSavedFor":
    'Download-Client-Routing für "{{name}}" gespeichert.',
  "settings.delayProfiles": "Verzögerungsprofile",
  "settings.acquisition": "Beschaffung",
  "settings.acquisitionSaved": "Beschaffungseinstellungen gespeichert.",
  "settings.acquisitionIntro":
    "RSS ist der dauerhafte Beschaffungsweg: Jeder gesuchte Eintrag wird einmal pro Indexer aktiv gesucht und danach über RSS überwacht. Das aktive Nachfüllen ist getaktet und endlich.",
  "settings.acquisitionEnabled": "Automatische Beschaffung aktivieren",
  "settings.acquisitionEnabledHelp":
    "Führt die Hintergrund-Beschaffungsschleife aus: Konvergenz-Suchläufe und RSS-Abgleich.",
  "qualityProfile.minUpgradeScoreDelta":
    "Mindest-Punktabstand innerhalb derselben Stufe",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Ein Release derselben Qualitätsstufe muss den Score der aktuellen Datei um mindestens diesen Wert übertreffen.",
  "qualityProfile.minMissingEpisodesForPack":
    "Mindestanzahl fehlender Episoden für ein Paket",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Ein Staffelpaket wird nur gesucht, wenn mindestens so viele Episoden der Staffel fehlen. Standard 2. Bei 1 kann eine automatische Suche nach einer einzelnen fehlenden Episode auch ein Paket nehmen, wodurch bereits vorhandene Episoden heruntergeladen werden können.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Mindestanteil fehlender Episoden für ein Mehrstaffelpaket (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Ein Mehrstaffelpaket wird nur berücksichtigt, wenn mehr als dieser Prozentsatz der Episoden der Serie fehlt. Standard 30. Bei 0 genügt jede fehlende Episode; bei 100 werden nie Mehrstaffelpakete genommen.",
  "settings.acquisitionConvergence": "Konvergenz & Taktung",
  "settings.acquisitionPollIntervalSeconds": "Abfrageintervall (Sekunden)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Wie oft die Download-Clients auf fehlgeschlagene Downloads geprüft werden.",
  "settings.acquisitionWalkIntervalSeconds":
    "Suchdurchlauf-Intervall (Sekunden)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Wie oft die Bibliothek auf fehlende und verbesserbare Medien geprüft und ein Stapel von Titeln durchsucht wird. Das Hinzufügen eines Titels, das Bearbeiten eines Qualitätsprofils und ähnliche Änderungen starten sofort einen Durchlauf. Ein Durchlauf läuft nie häufiger als das Abfrageintervall.",
  "settings.acquisitionWalkIntensity": "Intensität des Suchdurchlaufs",
  "settings.acquisitionWalkIntensityHelp":
    "Wie viel der Maschine der Suchdurchlauf nutzen darf. „Normal“ wechselt von selbst zu „Leise“, sobald mehr als 10.000 Elemente fehlen oder unter ihrem Cutoff liegen, damit eine große Bibliothek im Hintergrund bleibt. „Eifrig“ wechselt nie.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Leise: etwa ein Zehntel der Zeit, ein Titel gleichzeitig",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normal: etwa ein Fünftel der Zeit, zwei Titel gleichzeitig",
  "settings.acquisitionWalkIntensity.EAGER":
    "Eifrig: etwa die Hälfte der Zeit, vier Titel gleichzeitig",
  "settings.acquisitionMaxScopesPerCycle": "Max. geprüfte Einträge pro Zyklus",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Obergrenze der Auswertung je Nachfüllzyklus. Die tatsächliche Anfragerate bestimmen die Indexer-Limits, nicht dieser Wert.",
  "settings.acquisitionReconvergeDays": "Erneut abgleichen nach (Tagen)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 deaktiviert (empfohlen): Konvergierte Einträge werden über RSS überwacht. Nur als Notfall-Nachprüfung aktivieren, wenn ein Feed nachweislich unvollständig ist.",
  "settings.movieAvailability": "Filmverfügbarkeit",
  "settings.libraryMovieAvailabilityDescription":
    "Überschreibe die Verfügbarkeitseinstellungen der Film-Facette für diese Bibliothek. Jeder Film kann weiterhin seine eigene Mindestverfügbarkeit festlegen.",
  "settings.movieAvailabilityFacetDescription":
    "Wann die automatische Suche nach einem Film beginnt. Jede Filmbibliothek kann diese Einstellungen überschreiben, und jeder Film kann seine eigene Mindestverfügbarkeit festlegen.",
  "settings.movieDefaultAvailability": "Standard-Mindestverfügbarkeit",
  "settings.movieDefaultAvailabilityHelp":
    "Gilt für jeden Film, der keine eigene Mindestverfügbarkeit festlegt.",
  "settings.movieReleaseMarket": "Veröffentlichungsmarkt",
  "settings.movieReleaseMarketHelp":
    "Zweibuchstabiger Ländercode nach ISO 3166, mit dem Kino-, Digital- und Datenträgertermine ausgewählt werden.",
  "settings.movieAvailabilityDelay": "Verfügbarkeitsversatz (Tage)",
  "settings.movieAvailabilityDelayHelp":
    "Negative Werte erlauben eine frühe Beschaffung; positive Werte verzögern sie. Null beginnt am Veröffentlichungstag.",
  "settings.movieAvailabilityStatus.available": "Verfügbar",
  "settings.movieAvailabilityStatus.waiting": "Wartet",
  "settings.movieAvailabilityStatus.unknown": "Unbekannt",
  "settings.movieAvailability.known": "Bekanntes Datum",
  "settings.movieAvailability.estimated": "Geschätztes Datum",
  "settings.movieAvailability.reason.available":
    "Der gewählte Schwellenwert ist erreicht.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Die Veröffentlichungstermine sind noch nicht bekannt.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Termine für den gewählten Markt werden aktualisiert.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "Der Kinostart ist unbekannt.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "Der digitale oder physische Veröffentlichungstermin ist unbekannt.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "Der bekannte Heimkino-Termin konnte nicht gelesen werden.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Geschätzt anhand der frühesten digitalen oder physischen Veröffentlichung in einem beliebigen Markt.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Geschätzt 90 Tage nach dem frühesten Kinostart in einem beliebigen Markt.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Geschätzt anhand des frühesten Kinostarts in einem beliebigen Markt.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Geschätzt anhand der frühesten Heimkino-Veröffentlichung in einem beliebigen Markt.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Warten auf den Veröffentlichungstermin.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "Der wirksame Veröffentlichungstermin liegt außerhalb des gültigen Bereichs.",
  "settings.delayProfileExisting": "Vorhandene Verzögerungsprofile",
  "settings.delayProfileNone":
    "Keine Verzögerungsprofile konfiguriert. Releases werden sofort abgerufen.",
  "settings.delayProfileCreate": "Profil erstellen",
  "settings.delayProfileCreateNew": "Neues Verzögerungsprofil erstellen",
  "settings.delayProfileEdit": "Profil bearbeiten",
  "settings.delayProfileConfirmDiscardTitle":
    "Aktuelle Änderungen am Verzögerungsprofil verwerfen?",
  "settings.delayProfileConfirmDiscardDescription":
    "Deine aktuellen Änderungen am Verzögerungsprofil gehen verloren.",
  "settings.delayProfileDeleteConfirm": "Dieses Verzögerungsprofil löschen?",
  "settings.delayProfileNameLabel": "Name",
  "settings.delayProfileNamePlaceholder": "z.B. Auf bessere Qualität warten",
  "settings.delayProfileNameRequired":
    "Verzögerungsprofilname ist erforderlich.",
  "settings.delayProfileUsenetDelay": "Usenet-Verzögerung (Minuten)",
  "settings.delayProfileUsenetDelayHelp":
    "Wie lange Usenet-Releases gehalten werden, bevor sie abgerufen werden. 0 = sofort abrufen.",
  "settings.delayProfileTorrentDelay": "Torrent-Verzögerung (Minuten)",
  "settings.delayProfileTorrentDelayHelp":
    "Wie lange Torrent-Releases gehalten werden, bevor sie abgerufen werden. 0 = sofort abrufen.",
  "settings.delayProfileProtocolModeLabel": "Protokollmodus",
  "settings.delayProfileProtocolModeHelp":
    "Verzögerungen werden ab dem Veröffentlichungszeitpunkt des Indexers gemessen. Das bevorzugte Protokoll entscheidet bei sonst gleichwertigen Releases und steuert die Bypass-Berechtigung.",
  "settings.delayProfileProtocolMode.preferUsenet": "Usenet bevorzugen",
  "settings.delayProfileProtocolMode.preferTorrent": "Torrent bevorzugen",
  "settings.delayProfileProtocolMode.onlyUsenet": "Nur Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Nur Torrent",
  "settings.delayProfileMinAge": "Mindestalter (Minuten)",
  "settings.delayProfileMinAgeHelp":
    "Nur Usenet. Harte Sperre — Releases, die jünger sind, werden unabhängig vom Score zurückgehalten. Verhindert das Abrufen unvollständiger NZBs. 0 = deaktiviert.",
  "settings.delayProfileBypassLabel": "Bypass-Score-Schwelle",
  "settings.delayProfileBypassPlaceholder": "Leer lassen, um nie zu umgehen",
  "settings.delayProfileBypassHelp":
    "Wenn ein Release des bevorzugten Protokolls diesen Score erreicht oder überschreitet, wird es sofort abgerufen, unabhängig von der Verzögerung.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Verzögerung für höchste Qualität umgehen",
  "settings.delayProfileBypassHighestQualityHelp":
    "Das qualitativ beste berechtigte Release sofort abrufen, wenn es das bevorzugte Protokoll verwendet.",
  "settings.delayProfileFacetsLabel": "Gilt für",
  "settings.delayProfileFacetsHelp":
    "Für welche Inhaltstypen dieses Profil gilt. Alles deaktiviert lassen für alle Typen.",
  "settings.delayProfileLibrariesLabel": "Bibliotheken",
  "settings.delayProfileLibrariesHelp":
    "Bibliotheken, für die dieses Profil gilt. Lass alle ausgewählt, damit es für jede Bibliothek gilt. Wird die letzte Bibliothek eines Profils gelöscht, wird das Profil deaktiviert.",
  "settings.delayProfileUnknownLibrary": "Unbekannte Bibliothek",
  "settings.delayProfileAllFacets": "Alle",
  "settings.delayProfileTagsLabel": "Tags",
  "settings.delayProfileTagsPlaceholder":
    "Kommagetrennte Tags (leer = Standard-Auffangprofil)",
  "settings.delayProfileTagsHelp":
    "Titel nach Tag filtern. Leer bedeutet, dass dieses Profil das Standard-Auffangprofil ist.",
  "settings.delayProfilePriorityLabel": "Priorität",
  "settings.delayProfilePriorityHelp":
    "Niedrigere Zahl = höhere Priorität. Das erste passende Profil gewinnt.",
  "settings.delayProfileEnabledLabel": "Aktiviert",
  "settings.delayProfilesSaved": "Verzögerungsprofile gespeichert.",
  "settings.delayProfileSaveError":
    "Fehler beim Speichern der Verzögerungsprofile.",
  "settings.seedingProfiles": "Seeding-Profile",
  "settings.seedingProfileExisting": "Vorhandene Seeding-Profile",
  "settings.seedingProfileNone":
    "Keine Seeding-Profile konfiguriert. Torrents werden ohne Seeding-Ziele von Scryer geholt und folgen den eigenen Limits deines Download-Clients.",
  "settings.seedingProfileCreate": "Profil erstellen",
  "settings.seedingProfileCreateNew": "Neues Seeding-Profil erstellen",
  "settings.seedingProfileEdit": "Profil bearbeiten",
  "settings.seedingProfileConfirmDiscardTitle":
    "Aktuelle Änderungen am Seeding-Profil verwerfen?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Deine aktuellen Änderungen am Seeding-Profil gehen verloren.",
  "settings.seedingProfileDeleteConfirm": "Dieses Seeding-Profil löschen?",
  "settings.seedingProfileNameLabel": "Name",
  "settings.seedingProfileNamePlaceholder":
    "z. B. Privater Tracker — Ratio 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "Leer lassen, um das eigene Limit des Clients zu verwenden",
  "settings.seedingProfileRatioLabel": "Ratio",
  "settings.seedingProfileRatioHelp":
    "Seeding beenden, sobald diese Share-Ratio erreicht ist. Gib 0.00 für keine Seeding-Pflicht ein; berücksichtigte Tracker-Minima können den Wert erhöhen. Leer überlässt es dem eigenen Limit des Download-Clients.",
  "settings.seedingProfileNameRequired":
    "Gib einen Namen für dieses Profil ein.",
  "settings.seedingProfileRatioInvalid":
    "Gib eine Zahl von null oder mehr ein oder lass das Feld leer.",
  "settings.seedingProfileDurationInvalid":
    "Gib eine Dauer wie 90m, 36h, 1d 12h oder 2w ein oder lass das Feld leer.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Gib eine ganze Zahl von 0 oder mehr ein oder lass das Feld leer.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Dauer wie 90m, 36h, 1d 12h oder 2w. Eine einfache Zahl steht für Minuten.",
  "settings.seedingProfileSeedTimeLabel": "Seed-Zeit",
  "settings.seedingProfileMinimumSeedersLabel": "Mindestzahl an Seedern",
  "settings.seedingProfileMinimumSeedersHelp":
    "Releases von einem Indexer mit diesem Profil brauchen mindestens so viele Seeder, um geholt zu werden. Leer lassen, um den Systemstandard zu verwenden; gib 0 ein, um die Prüfung auszuschalten.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Indexer, die keine Seederzahl melden, sind immer zulässig.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Ein Profil, das nur über einen Routing-Eintrag eines Download-Clients zugewiesen ist, wendet sein Minimum nicht an: Die Prüfung läuft, bevor ein Client gewählt wird, und betrachtet daher das Profil des Indexers, dann ein aus Prowlarr importiertes Profil und dann das Standardprofil.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Ein leeres Feld übernimmt die Einstellung „Standard-Mindestzahl an Seedern“, nicht einen aus Prowlarr importierten Wert — wird dieses Profil einem von Prowlarr verwalteten Indexer zugewiesen, ersetzt es das importierte Minimum.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Leer lassen, um den Systemstandard zu verwenden",
  "settings.seedingProfileMinimumSeedersOffBadge": "Seeder-Prüfung aus",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} Seeder",
  "settings.seedingMinimumSeedersFloorLabel": "Standard-Mindestzahl an Seedern",
  "settings.seedingMinimumSeedersFloorHelp":
    "Gilt, wenn kein Seeding-Profil den Indexer abdeckt, von dem ein Release stammt. Gib 0 ein, um überall Releases ohne Seeder zu erlauben.",
  "settings.seedingMinimumSeedersFloorSaved":
    "Standard-Mindestzahl an Seedern gespeichert.",
  "settings.seedingProfileSeedTimeHelp":
    "Seeding beenden, sobald der Torrent so lange geseedet hat. Leer überlässt es dem eigenen Limit des Download-Clients.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission hat kein Limit für die gesamte Seed-Zeit, daher wird dies dort auf das Leerlauflimit abgebildet.",
  "settings.seedingProfileBehaviorColumn": "Verhalten",
  "settings.seedingProfileSeasonPackSummary": "Staffelpakete: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Ignoriert Tracker-Minima",
  "settings.seedingProfileNoneAvailable":
    "Noch keine Profile — erstelle eines unter Einstellungen → Seeding-Profile",
  "settings.seedingProfileSeasonPackAdvanced":
    "Überschreibungen für Staffelpakete (Erweitert)",
  "settings.seedingProfileSeasonPackModeLabel": "Ziele für Staffelpakete",
  "settings.seedingProfileSeasonPackModeHelp":
    "„Übernehmen“ verwendet die obigen Ziele auch für Staffelpakete. „Überschreiben“ wendet stattdessen die Staffelpaket-Ziele an.",
  "settings.seedingProfileSeasonPackInherit": "Übernehmen",
  "settings.seedingProfileSeasonPackOverride": "Überschreiben",
  "settings.seedingProfileSeasonPackRatioLabel": "Ratio für Staffelpakete",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Seed-Zeit für Staffelpakete",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Wird nur im Überschreiben-Modus verwendet. Eine Ratio von 0.00 bedeutet keine Seeding-Pflicht; berücksichtigte Tracker-Minima können sie erhöhen. Ein leeres Feld überlässt dieses Ziel dem Download-Client.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "Tracker-Minima berücksichtigen",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Hebt die ermittelten Ziele auf die Mindest-Ratio und Seed-Zeit an, die ein Release angibt, damit private Tracker keinen Hit-and-Run verzeichnen.",
  "settings.seedingProfilePostImportTrackingLabel": "Nach dem Import",
  "settings.seedingProfilePostImportTrackingHelp":
    "Ob Scryer den Torrent weiter verwaltet, nachdem die Dateien importiert wurden.",
  "settings.seedingProfilePostImportTrackingPark":
    "Weiter verwalten, bis die Ziele erreicht sind",
  "settings.seedingProfilePostImportTrackingHandOff":
    "An den Download-Client übergeben",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Übergeben",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "Nach dem Import verwaltet Scryer diesen Torrent nicht mehr: Der Eintrag bleibt im Client, wird nie automatisch entfernt und verlässt die Warteschlange. Seeding-Ziele und die Aktion bei Zielerreichung gelten nicht mehr — die eigenen Limits deines Clients übernehmen. Dateien werden weiterhin per Hardlink oder Kopie importiert, während der Torrent seedet.",
  "settings.seedingProfileGoalMetActionLabel": "Wenn das Ziel erreicht ist",
  "settings.seedingProfileGoalMetActionHelp":
    "Was mit dem Torrent passiert, sobald sein Seeding-Ziel erreicht ist.",
  "settings.seedingProfileGoalMetRemoveEntry": "Eintrag entfernen",
  "settings.seedingProfileGoalMetStopSeeding": "Seeding beenden",
  "settings.seedingProfileGoalMetKeep": "Weiter seeden",
  "settings.seedingProfileNeverRemoveLabel": "Nie entfernen",
  "settings.seedingProfileNeverRemoveHelp":
    "Verhindert jedes automatische Entfernen von Torrents, die mit diesem Profil geholt wurden, auch nach Erreichen des Ziels. Du musst sie selbst entfernen.",
  "settings.seedingProfileNeverRemoveBadge": "Wird nie entfernt",
  "settings.seedingProfileDefaultTitle": "Standard-Seeding-Profil",
  "settings.seedingProfileDefaultLabel":
    "Gilt, wenn nichts Spezifischeres zutrifft",
  "settings.seedingProfileDefaultHelp":
    "Wird für Torrent-Grabs verwendet, wenn weder der Indexer noch der Routing-Eintrag des Download-Clients ein Profil nennt.",
  "settings.seedingProfileDefaultNone":
    "Kein Standard — die eigenen Limits des Clients verwenden",
  "settings.seedingProfileDefaultBadge": "Standard",
  "settings.seedingProfileMissing": "Fehlendes Profil „{{id}}“",
  "settings.seedingProfileSaved": "Seeding-Profil gespeichert.",
  "settings.seedingProfileSaveError":
    "Das Seeding-Profil konnte nicht gespeichert werden.",
  "settings.seedingProfileDeleted": "Seeding-Profil gelöscht.",
  "settings.seedingProfileDeleteError":
    "Das Seeding-Profil konnte nicht gelöscht werden.",
  "settings.seedingProfileDefaultSaved": "Standard-Seeding-Profil gespeichert.",
  "settings.seedingProfileProwlarrManaged": "Von Prowlarr verwaltet",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Von Prowlarr verwaltet · mindestens {{count}} Seeder",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Von Prowlarr verwaltet · mindestens 1 Seeder",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Von Prowlarr verwaltet · Seeder-Prüfung aus",
  "settings.seedingProfileInherit": "Standard übernehmen",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Standard übernehmen · Prowlarr-Minimum {{count}} Seeder",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Standard übernehmen · Prowlarr-Minimum 1 Seeder",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Standard übernehmen · Prowlarr-Seeder-Prüfung aus",
  "settings.seedingProfileRoutingInherit": "Globalen Standard übernehmen",
  "settings.seedingProfileColumn": "Seeding-Profil",
  "settings.seedingProfileIndexerLabel": "Seeding-Profil für {{name}}",
  "settings.seedingProfileRoutingLabel": "Seeding-Profil für {{name}}",
  "settings.seedingProfileNotApplicable": "Nur Torrent-Indexer",
  "status.indexerSeedingProfileSaving": "Seeding-Profil wird gespeichert…",
  "status.indexerSeedingProfileSaved":
    "Seeding-Profil für „{{name}}“ gespeichert.",
  "settings.mediaServersSection": "Medienserver-Verbindungen",
  "settings.mediaServerCreate": "Medienserver speichern",
  "settings.mediaServerCreateNew": "Neuen Medienserver verbinden",
  "settings.mediaServerUpdate": "Medienserver aktualisieren",
  "settings.mediaServerConfirmDiscardTitle":
    "Aktuelle Änderungen am Medienserver verwerfen?",
  "settings.mediaServerConfirmDiscardDescription":
    "Deine aktuellen Änderungen am Medienserver gehen verloren.",
  "settings.mediaServerAuthCapabilities": "Berechtigungen",
  "settings.mediaServerAutoAddEnabled":
    "Neue bestätigte Benutzer automatisch hinzufügen",
  "settings.mediaServerRefreshOffer":
    "Die Bibliothek dieses Servers aktualisieren, wenn Scryer Medien importiert, umbenennt, löscht oder verschiebt",
  "settings.mediaServerRefreshOfferHelp":
    "Abonniert für diese Verbindung unter Benachrichtigungen: {{events}}. Du kannst das dort ändern oder entfernen.",
  "settings.mediaServerRefreshPluginMissing":
    "Die Bibliotheksaktualisierung nach Importen benötigt das Benachrichtigungs-Plugin dieses Servers, das nicht installiert ist. Zum Installieren öffne",
  "settings.mediaServerPathMappings": "Pfadzuordnungen",
  "settings.mediaServerPathMappingsHelp":
    "Jede Regel wird als Serverpfad => Scryer-Pfad gespeichert.",
  "settings.mediaServerValidation": "Name und Basis-URL sind erforderlich.",
  "settings.noMediaServersFound": "Keine Medienserver-Verbindungen gefunden.",
  "settings.capabilities": "Fähigkeiten",
  "settings.credentials": "Zugangsdaten",
  "settings.watchHistory": "Wiedergabeverlauf",
  "settings.watchHistoryNotRead": "Noch nicht gelesen",
  "settings.watchHistoryLastFullRead": "Zuletzt vollständig gelesen {{time}}",
  "settings.watchHistoryIncomplete": "Letzter Lesevorgang unvollständig",
  "settings.watchHistoryIncompleteHelp":
    "Lebenszyklusregeln behandeln den Wiedergabeverlauf als unbekannt, bis jeder aktivierte Medienserver vollständig gelesen wurde. Grund: {{reason}}",
  "settings.watchHistorySignalCount":
    "{{count}} gesehene Elemente von {{accounts}} verknüpften Konten",
  "settings.watchHistoryDisabled": "Wird nicht gelesen, solange deaktiviert",
  "settings.watchHistoryStale": "Veraltet",
  "settings.watchHistoryStaleHelp":
    "Lebenszyklusregeln behandeln den Wiedergabeverlauf als unbekannt, bis jeder aktivierte Medienserver kürzlich vollständig gelesen wurde.",
  "settings.watchSyncReason.credentialMissing":
    "Für diese Verbindung ist kein API-Schlüssel gespeichert.",
  "settings.watchSyncReason.providerUnsupported":
    "Dieser Medienservertyp unterstützt das Lesen des Wiedergabeverlaufs nicht.",
  "settings.watchSyncReason.baseUrlInvalid":
    "Die Basis-URL der Verbindung ist keine nutzbare Adresse.",
  "settings.watchSyncReason.plexServerNotSelected":
    "Für diese Verbindung ist kein Plex-Server ausgewählt.",
  "settings.watchSyncReason.plexServerUnreachable":
    "Der ausgewählte Plex-Server ist im Konto nicht aufgeführt oder nennt keine Adresse, unter der er erreichbar ist.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "Ein verknüpftes Plex-Konto hat eine ID, die der Server nicht nachschlagen kann.",
  "settings.watchSyncReason.participantIdMissing":
    "Ein verknüpftes Konto hat keine Medienserver-Benutzer-ID.",
  "settings.watchSyncReason.accessDenied":
    "Der Medienserver hat den Zugriff verweigert.",
  "settings.watchSyncReason.requestRejected":
    "Der Medienserver hat die Anfrage abgelehnt.",
  "settings.watchSyncReason.requestFailed":
    "Der Medienserver konnte nicht erreicht werden.",
  "settings.watchSyncReason.responseUnreadable":
    "Der Medienserver hat eine Antwort gesendet, die Scryer nicht lesen konnte.",
  "settings.watchSyncReason.itemsUnreadable":
    "Einige gesehene Elemente konnten nicht gelesen werden.",
  "settings.watchSyncReason.pagingNotHonoured":
    "Der Medienserver hat seinen Wiedergabeverlauf nicht wie angefordert seitenweise geliefert.",
  "settings.watchSyncReason.filterNotHonoured":
    "Der Medienserver hat ungesehene Elemente geliefert, obwohl gesehene angefordert wurden.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Einige gesehene Filme konnten keinem Bibliothekstitel zugeordnet werden.",
  "settings.watchSyncReason.unplacedFavorites":
    "Einige Favoriten konnten keinen Bibliotheksmedien zugeordnet werden, daher gelten die Favoriten dieses Kontos nicht als bekannt.",
  "settings.watchSyncReason.storeFailed":
    "Scryer konnte den gelesenen Wiedergabeverlauf nicht speichern.",
  "settings.watchSyncReason.sourceUnavailable":
    "Das Lesen des Wiedergabeverlaufs ist in diesem Build nicht verfügbar.",
  "settings.apiKeyConfigured": "API-Schlüssel gespeichert",
  "settings.apiKeyMissing": "API-Schlüssel fehlt",
  "settings.plexServerSelected": "Plex-Server ausgewählt",
  "settings.plexServerMissing": "Plex-Server nicht ausgewählt",
  "settings.discoverPlexServers": "Mit Plex anmelden, um Server zu finden",
  "settings.plexServer": "Plex-Server",
  "settings.plexServerDiscoveryEmpty":
    "Plex hat keine zugänglichen Server geliefert.",
  "settings.plexServerDiscoveryRequired":
    "Melde dich mit Plex an und wähle einen Server, bevor du Plex-Anmeldung, Verknüpfung oder automatisches Hinzufügen aktivierst.",
  "settings.setupViaApiKey": "Einrichtung per API-Schlüssel",
  "settings.loginAsAdmin": "Als Admin anmelden",
  "settings.clearSavedApiKey": "Gespeicherten API-Schlüssel löschen",
  "settings.adminUsername": "Admin-Benutzername",
  "settings.adminPassword": "Admin-Passwort",
  "settings.downloadClientCreate": "Download-Client speichern",
  "settings.downloadClientCreateNew": "Download-Client verbinden",
  "settings.downloadClientUpdate": "Download-Client aktualisieren",
  "settings.downloadClientConfirmDiscardTitle":
    "Aktuelle Änderungen am Download-Client verwerfen?",
  "settings.downloadClientConfirmDiscardDescription":
    "Deine aktuellen Änderungen am Download-Client gehen verloren.",
  "settings.downloadClientUseSsl": "SSL verwenden",
  "settings.downloadClientUrlBase": "URL-Basis",
  "settings.downloadClientUrlPreview": "Berechnete Basis-URL",
  "settings.downloadClientCategory": "Kategorie",
  "settings.downloadClientRecentPriority": "Priorität aktuelle Warteschlange",
  "settings.downloadClientOlderPriority": "Priorität ältere Warteschlange",
  "settings.downloadClientPriorityForce": "Erzwingen",
  "settings.downloadClientPriorityVeryHigh": "Sehr hoch",
  "settings.downloadClientPriorityHigh": "Hoch",
  "settings.downloadClientPriorityNormal": "Normal",
  "settings.downloadClientPriorityLow": "Niedrig",
  "settings.downloadClientPriorityVeryLow": "Sehr niedrig",
  "settings.downloadClientPriority": "Priorität",
  "settings.downloadClientRemoveCompleted": "Abgeschlossene entfernen",
  "settings.downloadClientRemoveFailed": "Fehlgeschlagene entfernen",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "„Fehlgeschlagene entfernen“ gilt für Downloads, die im Client fehlgeschlagen sind. Ein Torrent, dessen Import Scryer abgelehnt hat, wird immer wie ein importierter behandelt: Er seedet bis zu seinem Ziel, dann entfernt ihn der Client.",
  "settings.downloadClientUseSslInfo":
    "SSL/TLS beim Verbinden mit diesem Download-Client verwenden.",
  "settings.downloadClientRemotePathMappings": "Remote-Pfadzuordnungen",
  "settings.downloadClientRemotePathMappingsHelp":
    "Ordnet vom Download-Client in seinem Container oder Host gemeldete Pfade lokalen Pfaden zu, die Scryer lesen kann. Eine Regel pro Zeile als REMOTE => LOCAL eingeben.",
  "settings.downloadClientFilesystemPathMapping":
    "Dateisystem-Pfadzuordnung (erweitert)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Remote-Pfadzuordnungen werden selten benötigt. Verwende sie nur, wenn Scryer und dieser Download-Client denselben Download-Ordner unter verschiedenen Dateisystempfaden sehen.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Remote-Pfad",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Vom Download-Client gemeldeter Pfad.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Lokaler Pfad",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Pfad, den Scryer auf diesem Rechner verwenden soll.",
  "settings.downloadClientRemotePathMappingsAdd": "Zuordnung hinzufügen",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Noch keine Pfadzuordnungen konfiguriert. Füge nur eine hinzu, wenn Scryer den vom Download-Client gemeldeten Pfad nicht lesen kann.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Beispiel",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Der Remote-Pfad ist erforderlich, wenn eine Zuordnungszeile vorhanden ist.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Der lokale Pfad ist erforderlich, wenn eine Zuordnungszeile vorhanden ist.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Der lokale Pfad muss ein absoluter Pfad sein.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Der Remote-Pfad doppelt eine andere Zuordnung in diesem Client.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd unterstützt entweder einen API-Schlüssel oder Benutzername/Passwort. Für Decypharr ist das typischerweise Host :8282, URL-Basis /sabnzbd, Benutzername = deine Arr-URL, Passwort = dein Arr-Token.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "Für NzbDav: Richte SAB-kompatible abgeschlossene Downloads auf den eingehängten Pfad completed-symlinks, stelle sicher, dass Scryer diesen Einhängepunkt lokal lesen kann, und füge Remote-Pfadzuordnungen hinzu, wenn NzbDav einen anderen sichtbaren Pfad meldet.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For Decypharr-backed qBittorrent, use your Arr URL as the username and your Arr token as the password.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Completed-download import only works from paths Scryer can read locally. Mount Decypharr or NzbDav output paths into Scryer and add remote path mappings when the reported paths differ.",
  "settings.downloadClientNamePlaceholder": "Mein Download-Client",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "z.B. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Status",
  "settings.downloadClientLastError": "Fehler",
  "settings.downloadClientLastSeen": "Gesehen {{time}}",
  "settings.downloadClientNoActivity": "Keine Aktivität",
  "settings.downloadClientRoutingScope":
    "Download-Client-Metadaten für {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Global aktiviert",
  "settings.downloadClientRoutingEnabled": "Aktiviert",
  "settings.noDownloadClientsFound": "Keine Download-Clients gefunden.",
  "settings.indexerRoutingScope": "Indexer-Metadaten für {{scope}}",
  "settings.indexerRoutingCategories": "Kategorien",
  "settings.indexerRoutingGloballyEnabled": "Global aktiviert",
  "settings.indexerRoutingEnabled": "Aktiviert",
  "settings.indexerRoutingCategoriesPlaceholder": "Kategorien auswählen",
  "settings.indexerRoutingNoIndexers": "Keine Indexer gefunden.",
  "settings.indexerRoutingCustomCategories": "Eigene Codes",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "Numerische ID aus den Indexer-Caps",
  "settings.indexerRoutingCustomCategoryAdd": "Hinzufügen",
  "settings.indexerRoutingIndexerCategories": "Auch auf diesem Indexer",
  "settings.indexerCategorySeries": "Serien",
  "settings.indexerCategoryMovies": "Filme",
  "settings.indexerCategoryOther": "Sonstige",
  "settings.indexerCategoryForeign": "Ausländisch",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Sport",
  "settings.indexerCategoryAnime": "Anime",
  "settings.indexerCategoryDocumentary": "Dokumentation",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Verschiedenes",
  "indexerCategory.labelCategory": "Kategorie",
  "settings.downloadClientValidation": "Name und Host sind erforderlich.",
  "settings.downloadClientBaseUrlRequired":
    "Ein gültiger Host und Port sind erforderlich.",
  "settings.folderTemplateLabel": "Ordnervorlage",
  "settings.folderTemplatePlaceholder": "Platzhalter",
  "settings.folderTemplateRequired": "Eine Ordnervorlage ist erforderlich.",
  "settings.seasonFolderTemplateLabel": "Vorlage für Staffelordner",
  "settings.seasonFolderTemplatePlaceholder": "Staffel {season}",
  "settings.seasonFolderTemplateRequired":
    "Eine Vorlage für Staffelordner ist erforderlich.",
  "settings.specialsFolderTemplateLabel": "Vorlage für Specials-Ordner",
  "settings.specialsFolderTemplatePlaceholder": "Specials",
  "settings.specialsFolderTemplateRequired":
    "Eine Vorlage für Specials-Ordner ist erforderlich.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Die Vorlage für Staffelordner muss {season} enthalten.",
  "settings.seasonFolderValidationUnknownToken":
    "Vorlagen für Staffelordner unterstützen {season}, Titel, Jahr und Tokens für externe IDs. Ungültiges Token: {{token}}",
  "settings.folderRenameSectionTitle": "Ordner umbenennen",
  "settings.renameTemplateLabel": "Umbenennungsvorlage",
  "settings.renameTemplateNoExtensionTitle": "Ohne {ext} speichern?",
  "settings.renameTemplateNoExtensionDescription":
    "Diese Umbenennungsvorlage hat kein {ext}-Token. Scryer hängt die Endung jeder Datei an das Ende des Namens an.",
  "settings.renameTemplateNoExtensionConfirm": "Trotzdem speichern",
  "settings.renameTemplatePlaceholder": "Platzhalter",
  "settings.renameTemplateRequired": "Umbenennungsvorlage ist erforderlich.",
  "settings.renameCollisionPolicyLabel": "Kollisionsrichtlinie",
  "settings.renameCollisionPolicySkip": "Überspringen",
  "settings.renameCollisionPolicyError": "Fehler",
  "settings.renameCollisionPolicyReplaceIfBetter": "Ersetzen wenn besser",
  "settings.renameMissingMetadataPolicyLabel":
    "Richtlinie für fehlende Metadaten",
  "settings.renameMissingMetadataPolicyFallbackTitle": "Auf Titel zurückfallen",
  "settings.renameMissingMetadataPolicySkip": "Überspringen",
  "settings.renameSectionTitle": "Dateiumbenennnung",
  "settings.renameReferenceTitle": "Referenz",
  "settings.renameReferenceTokens": "Tokens",
  "settings.renameReferenceFunctions": "Funktionen",
  "settings.renameReferenceFiles": "Dateien",
  "settings.renameReferenceFolders": "Ordner",
  "settings.renameLiteralBracesLabel": "Wörtliche geschweifte Klammern",
  "settings.renameFunctionTruncateTitle": "Länge",
  "settings.renameFunctionOptionalGroupTitle": "Optionale Gruppe",
  "settings.renameOptionalGroupDescription":
    "Gibt die Gruppe nur aus, wenn ihr Wächter-Token einen Wert hat. Optionale Gruppen können nicht verschachtelt werden.",
  "settings.renameFunctionWhitespaceTitle": "Leerraum",
  "settings.renameFunctionWhitespaceDescription":
    "Verwende einen Leerzeichenfilter, um das Trennzeichen für Token-Text zu wählen.",
  "settings.renameFunctionPaddingTitle": "Zahlenauffüllung",
  "settings.renameFunctionChainTitle": "Verkettung",
  "settings.renameFunctionBracesTitle": "Geschweifte Klammern",
  "settings.renameTruncateFilterLabel":
    "Begrenzt ein Token auf die ersten N Zeichen.",
  "settings.renameNumberPaddingLabel":
    "Füllt numerische Tokens auf N Ziffern auf.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Ersetzt Leerraum durch Unterstriche.",
  "settings.renameSpaceDotFilterLabel": "Ersetzt Leerraum durch Punkte.",
  "settings.renameSpaceDashFilterLabel": "Ersetzt Leerraum durch Bindestriche.",
  "settings.renameSpaceRemoveFilterLabel":
    "Entfernt Leerraum aus dem Token-Wert.",
  "settings.renameFilterChainLabel": "Wendet Filter von links nach rechts an.",
  "settings.renameTokenTitle": "Titelname",
  "settings.renameTokenYear": "Erscheinungsjahr",
  "settings.renameTokenTitleWithYear":
    "Titelname gefolgt vom Jahr, das nur angehängt wird, wenn der Name nicht bereits damit endet",
  "settings.renameTokenTitleWithoutYear": "Titelname ohne ein Jahr am Ende",
  "settings.renameTokenTitleWithArticle":
    "Titel, bei dem ein führender Artikel anhand seiner Metadatensprache ans Ende verschoben wird",
  "settings.renameTokenTitleFirstCharacter":
    "Erster Buchstabe oder erste Ziffer nach sprachabhängiger Artikelsortierung; behält nicht-lateinische Zeichen bei und greift ersatzweise auf _ zurück",
  "rename.namingLanguage": "Benennungssprache: {{language}}",
  "rename.organizingFolderChanges":
    "Titel, deren Ordnungsordner sich ändert: {{count}}",
  "settings.renameTokenQuality": "Qualität (z.B. 1080p)",
  "settings.renameTokenEdition": "Ausgabe (z.B. Director's Cut)",
  "settings.renameTokenImdbId": "IMDb-ID",
  "settings.renameTokenTmdbId": "TMDb-ID",
  "settings.renameTokenTvdbId": "TVDb-ID",
  "settings.renameTokenAnidbId": "AniDB-ID",
  "settings.renameTokenMalId": "MAL-ID",
  "settings.renameTokenAnilistId": "AniList-ID",
  "settings.renameTokenSource": "Quelle (z.B. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange": "Dynamikumfang (z.B. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Release-Revision (Proper/REPACK)",
  "settings.renameTokenIs3d": "3D-Kennzeichen",
  "settings.renameTokenVideoCodec": "Video-Codec (z.B. x265)",
  "settings.renameTokenAudioCodec": "Audio-Codec (z.B. DTS)",
  "settings.renameTokenAudioChannels": "Audiokanäle (z.B. 5.1)",
  "settings.renameTokenAudioLanguages":
    "Sprachen der Audiospuren (z.B. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Video-Bittiefe (z.B. 10)",
  "settings.renameTokenSeason": "Staffelnummer",
  "settings.renameTokenSeasonOrder": "Staffelreihenfolge (narrative Position)",
  "settings.renameTokenSeasonName": "Staffelname bei Community-Nummerierung",
  "settings.renameTokenEpisode": "Episodennummer",
  "settings.renameTokenAbsoluteEpisode": "Absolute Episodennummer",
  "settings.renameTokenEpisodeTitle": "Episodentitel",
  "settings.renameTokenGroup": "Release-Gruppe",
  "settings.renameTokenExt": "Dateierweiterung",
  "settings.renameValidationUnmatchedOpen":
    "Nicht geschlossene öffnende Klammer '{'",
  "settings.renameValidationUnmatchedClose":
    "Nicht geöffnete schließende Klammer '}'",
  "settings.renameValidationUnknownToken": "Unbekanntes Token: {{token}}",
  "settings.renameValidationInvalidPadding":
    "Die Zahlenauffüllung muss eine ASCII-Ganzzahl von 0 bis 240 sein: {{padding}}",
  "settings.renameValidationInvalidFilter":
    "Ungültiger Token-Filter: {{filter}}",
  "settings.folderValidationUnknownToken":
    "Ordnervorlagen unterstützen {title}, {year} und externe ID-Token. Ungültiges Token: {{token}}",
  "settings.folderValidationEmpty": "Die Ordnervorlage darf nicht leer sein",
  "settings.folderValidationLeafTitleToken":
    "Der letzte Ordner in der Vorlage muss ein Titel-Token oder ein Token für eine externe ID enthalten",
  "settings.folderValidationIllegalCharacter":
    "Die Ordnervorlage enthält ein im Dateisystem unzulässiges Zeichen: {{character}}",
  "settings.renameValidationEmpty": "Umbenennungsvorlage darf nicht leer sein",
  "settings.renameValidationInvalidOptionalGroup": "Ungültige optionale Gruppe",
  "settings.renameValidationNestedOptionalGroup":
    "Optionale Gruppen können nicht verschachtelt werden",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Optionale Gruppen unterstützen keine Ersatzzweige",
  "settings.mediaSettingsSaved": "Medien-Einstellungen gespeichert.",
  "rename.previewButton": "Umbenennung Vorschau",
  "rename.previewing": "Vorschau…",
  "rename.applyButton": "Umbenennung anwenden",
  "rename.applying": "Wird angewendet…",
  "rename.currentPath": "Aktuell",
  "rename.proposedPath": "Vorgeschlagen",
  "rename.planSummary":
    "{{total}} Element(e), {{renamable}} umbenennbar, {{noop}} unverändert, {{conflicts}} Konflikte, {{errors}} Fehler",
  "rename.noRenamableFiles": "Keine Dateien müssen umbenannt werden.",
  "rename.blockedFiles":
    "{{count}} Datei(en) können nicht umbenannt werden und verhindern das Umbenennen dieses Titels.",
  "rename.sampleNote":
    "Die ersten {{shown}} von {{renamable}} umzubenennenden Dateien werden angezeigt.",
  "settings.sectionTitle": "Einstellungen • {{section}}",
  "settings.generalText": "Allgemeine Anwendungseinstellungen.",
  "settings.verificationDepthHelp":
    "Wie gründlich Scryer eine kopierte Datei prüft, bevor die Quelle angetastet wird.",
  "settings.verificationDepthLabel": "Prüftiefe",
  "settings.verificationDepthFull": "Vollständiges Zurücklesen",
  "settings.verificationDepthFullHelp":
    "Liest die Kopie vollständig zurück und vergleicht sie mit der während des Kopierens erzeugten Prüfsumme.",
  "settings.verificationDepthQuick": "Schnelle Prüfung (Standard)",
  "settings.verificationDepthQuickHelp":
    "Vergleicht die Dateigröße sowie stichprobenartig Anfang und Ende der Datei. Schneller, aber eine schwächere Garantie.",
  "settings.verificationDepthSaved": "Prüftiefe gespeichert.",
  "settings.uiSaved": "Anzeigeeinstellungen gespeichert.",
  "settings.generalPlaceholder":
    "Sprache und andere globale Einstellungen konfigurieren.",
  "settings.dateTimeFormatLabel": "Datums- und Zeitformat",
  "settings.dateTimeFormatLocale": "Regionaler Standard",
  "settings.dateTimeFormatIso24h": "JJJJ-MM-TT, 24-Stunden-Format",
  "settings.dateTimeFormatHelp":
    "Legt fest, wie Datum und Uhrzeit in der Oberfläche angezeigt werden.",
  "settings.historyRetentionTitle": "Aufbewahrung des Verlaufs",
  "settings.historyRetentionHelp":
    "Dadurch bleiben der benutzerseitige Verlauf und die Audit-Spur von Scryer erhalten. Änderungen werden beim nächsten Housekeeping-Lauf wirksam.",
  "settings.historyRetentionExternalHelp":
    "Die betriebliche Bereinigung für temporäre Akquisitionsdaten läuft weiterhin, und dies steuert nicht den Verlauf, der von SABnzbd, NZBGet oder Weaver aufbewahrt wird.",
  "settings.featuresHeader": "Funktionen",
  "settings.apiExplorerLabel": "API-Explorer aktivieren",
  "settings.apiExplorerHelp":
    "Fügt dem API-Navigationspunkt GraphiQL für Benutzer mit „Systemeinstellungen verwalten“ hinzu. Anfragen laufen mit den Bibliotheksberechtigungen des API-Schlüssels oder von OAuth.",
  "apiExplorer.accessMode": "Zugriff als",
  "apiExplorer.renameTab": "Tab umbenennen",
  "apiExplorer.tabName": "Tab-Name",
  "apiExplorer.apiKey": "API-Schlüssel",
  "apiExplorer.oauth": "OAuth-App",
  "apiExplorer.apiKeyHelp":
    "Deine App- und Bibliotheksberechtigungen, ohne interaktiven Kontozugriff. Subscriptions sind nicht verfügbar.",
  "apiExplorer.oauthHelp":
    "Nur deine Bibliotheksberechtigungen. App-Einstellungen und Kontovorgänge sind nicht verfügbar.",
  "apiExplorer.sessionHelp":
    "Verwendet deine aktuelle Sitzung. Keine Zugangsdaten oder Client-Einrichtung erforderlich.",
  "settings.experimentalFeaturesLabel": "Experimentelle Funktionen aktivieren",
  "settings.experimentalFeaturesHelp":
    "Zeigt Funktionen, die für alle auf dieser Instanz noch fertiggestellt werden: das Verschieben von Titeln zwischen Bibliotheken und Stammverzeichnissen sowie Lebenszyklusregeln.",
  "settings.personalizedDiscoveryLabel": "Personalisierte Entdeckung",
  "settings.personalizedDiscoveryHelp":
    "Sendet eine Zusammenfassung Ihrer Bibliothek an das Metadaten-Gateway, damit die Entdeckung Titel auf Basis Ihres Bestands empfehlen kann. Deaktivieren Sie dies, um die Entdeckung auf öffentliche Feeds zu beschränken.",
  "settings.disabledFacetsLabel": "Medientypen",
  "settings.disabledFacetsHelp":
    "Schaltet einen Medientyp für alle aus. Er verschwindet aus Navigation, Entdecken, Suche und Auswahlen, und seine Suchen, Scans und Aktualisierungen stoppen. Titel, die du bereits hast, bleiben erreichbar.",
  "settings.disabledFacetsLastEnabled":
    "Mindestens ein Medientyp muss eingeschaltet bleiben.",
  "settings.srrdbFilenameRecoveryLabel":
    "Verschleierte Dateinamen über srrdb.com wiederherstellen",
  "settings.srrdbFilenameRecoveryHelp":
    "Wenn ein automatischer Import aus SABnzbd oder NZBGet Videodateien mit verschleierten Namen enthält, sendet Scryer die CRC-32-Prüfsumme und die Größe jeder Datei an srrdb.com, einen Drittanbieterdienst, um den ursprünglichen Dateinamen nachzuschlagen. Sonst wird nichts über Ihre Bibliothek oder die Datei gesendet. Dateien auf der Festplatte werden niemals umbenannt.",
  "discovery.personalizedDisabled":
    "Die personalisierte Entdeckung ist für diese Instanz deaktiviert.",
  "discovery.browseBy.action": "Action",
  "discovery.browseBy.adventure": "Abenteuer",
  "discovery.browseBy.comedy": "Komödie",
  "discovery.browseBy.crime": "Krimi",
  "discovery.browseBy.documentary": "Dokumentationen",
  "discovery.browseBy.drama": "Drama",
  "discovery.browseBy.family": "Familie",
  "discovery.browseBy.fantasy": "Fantasy",
  "discovery.browseBy.history": "Historie",
  "discovery.browseBy.horror": "Horror",
  "discovery.browseBy.mystery": "Mystery",
  "discovery.browseBy.romance": "Romantik",
  "discovery.browseBy.science-fiction": "Science-Fiction",
  "discovery.browseBy.thriller": "Thriller",
  "discovery.browseBy.war": "Krieg",
  "discovery.browseBy.western": "Western",
  "discovery.browseBy.sports": "Sport",
  "discovery.browseBy.supernatural": "Übernatürliches",
  "discovery.browseBy.coming-of-age": "Coming-of-Age",
  "discovery.browseBy.found-family": "Wahlfamilie",
  "discovery.browseBy.revenge": "Rache",
  "discovery.browseBy.heist": "Heist",
  "discovery.browseBy.time-travel": "Zeitreisen",
  "discovery.browseBy.dystopia": "Dystopie",
  "discovery.browseBy.cyberpunk": "Cyberpunk",
  "discovery.browseBy.superhero": "Superhelden",
  "discovery.browseBy.vampire": "Vampire",
  "discovery.browseBy.zombie": "Zombies",
  "discovery.browseBy.survival": "Survival",
  "discovery.browseBy.space": "Weltraum",
  "discovery.browseBy.detective": "Detektive",
  "discovery.browseBy.organized-crime": "Organisiertes Verbrechen",
  "discovery.browseBy.period-drama": "Historiendramen",
  "discovery.browseBy.psychological": "Psycho",
  "discovery.browseBy.mythology": "Mythologie",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Kampfkunst",
  "discovery.browseBy.music": "Musik",
  "discovery.browseBy.workplace": "Arbeitsplatz",
  "discovery.browseBy.medical": "Medizin",
  "discovery.browseBy.military": "Militär",
  "discovery.browseBy.spy": "Spionage",
  "discovery.browseBy.royal-politics": "Intrigen bei Hofe",
  "discovery.browseBy.first-love": "Erste Liebe",
  "discovery.browseBy.forbidden-love": "Verbotene Liebe",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Samurai",
  "discovery.browseBy.magical-girl": "Magical Girls",
  "discovery.browseBy.genreHeading": "Nach Genre stöbern",
  "discovery.browseBy.themeHeading": "Nach Thema stöbern",
  "discovery.browseBy.titleCount": "{{count}} Titel",
  "discovery.railScroll.right": "{{heading}}: nach rechts scrollen",
  "discovery.railScroll.left": "{{heading}}: nach links scrollen",
  "discovery.section.seeAll": "Alle ansehen",
  "discovery.section.seeAllLabel": "Alle ansehen: {{section}}",
  "discovery.section.backToDiscovery": "Zurück zu Entdecken",
  "discovery.section.titleCount": "{{count}} Titel",
  "discovery.section.sortLabel": "Sortieren nach",
  "discovery.section.sort.relevance": "Relevanz",
  "discovery.section.sort.popularity": "Beliebtheit",
  "discovery.section.sort.rating": "Bewertung",
  "discovery.section.sort.releaseDate": "Erscheinungsdatum",
  "discovery.section.sort.title": "Titel",
  "discovery.section.hideOwned": "Vorhandene ausblenden",
  "discovery.section.hideRequested": "Angefragte ausblenden",
  "discovery.section.empty": "Keine Titel passen zu diesen Filtern.",
  "discovery.section.loadMore": "Mehr laden",
  "discovery.section.preferenceSaveFailed":
    "Die Rastereinstellung konnte nicht gespeichert werden.",
  "discovery.section.fromYourWatchlist": "Von Ihrer Merkliste",
  "discovery.section.almostComplete": "Fast vollständig",
  "discovery.section.nextAnimeSeason": "Nächste Anime-Season",
  "discovery.section.popularInAnime": "Beliebt bei Anime",
  "discovery.section.thisSeasonInAnime": "Diese Anime-Season",
  "discovery.section.comingSoonMovies": "Demnächst: Filme",
  "discovery.section.comingSoonSeries": "Demnächst: Serien",
  "discovery.section.topRatedForYou": "Bestbewertet für dich",
  "discovery.section.topRated": "Bestbewertet",
  "discovery.section.recommended": "Empfohlen",
  "discovery.notInterested": "Kein Interesse",
  "discovery.hiddenTitles": "Ausgeblendete Titel",
  "discovery.showHidden": "Ausgeblendete anzeigen",
  "discovery.updatePending": "Aktualisierung ausstehend",
  "discovery.updatePendingHint":
    "Neue Änderungen an der Bibliothek erscheinen nach der nächsten Synchronisierung.",
  "discovery.rail.becauseYouLike.action": "Weil Sie Action mögen",
  "discovery.rail.becauseYouLike.adventure": "Weil Sie Abenteuer mögen",
  "discovery.rail.becauseYouLike.comedy": "Weil Sie Komödien mögen",
  "discovery.rail.becauseYouLike.crime": "Weil Sie Krimis mögen",
  "discovery.rail.becauseYouLike.documentary": "Weil Sie Dokumentationen mögen",
  "discovery.rail.becauseYouLike.drama": "Weil Sie Dramen mögen",
  "discovery.rail.becauseYouLike.family": "Weil Sie Familienunterhaltung mögen",
  "discovery.rail.becauseYouLike.fantasy": "Weil Sie Fantasy mögen",
  "discovery.rail.becauseYouLike.history": "Weil Sie Geschichte mögen",
  "discovery.rail.becauseYouLike.horror": "Weil Sie Horror mögen",
  "discovery.rail.becauseYouLike.mystery": "Weil Sie Mystery mögen",
  "discovery.rail.becauseYouLike.romance": "Weil Sie Romantik mögen",
  "discovery.rail.becauseYouLike.science-fiction":
    "Weil Sie Science-Fiction mögen",
  "discovery.rail.becauseYouLike.thriller": "Weil Sie Thriller mögen",
  "discovery.rail.becauseYouLike.war": "Weil Sie Kriegsgeschichten mögen",
  "discovery.rail.becauseYouLike.western": "Weil Sie Western mögen",
  "discovery.rail.becauseYouLike.sports": "Weil Sie Sportgeschichten mögen",
  "discovery.rail.becauseYouLike.supernatural":
    "Weil Sie Übernatürliches mögen",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Weil Sie Coming-of-Age-Geschichten mögen",
  "discovery.rail.becauseYouLike.found-family": "Weil Sie Wahlfamilien mögen",
  "discovery.rail.becauseYouLike.revenge": "Weil Sie Rachegeschichten mögen",
  "discovery.rail.becauseYouLike.heist": "Weil Sie Raubzüge mögen",
  "discovery.rail.becauseYouLike.time-travel": "Weil Sie Zeitreisen mögen",
  "discovery.rail.becauseYouLike.dystopia": "Weil Sie Dystopien mögen",
  "discovery.rail.becauseYouLike.cyberpunk": "Weil Sie Cyberpunk mögen",
  "discovery.rail.becauseYouLike.superhero": "Weil Sie Superhelden mögen",
  "discovery.rail.becauseYouLike.vampire": "Weil Sie Vampire mögen",
  "discovery.rail.becauseYouLike.zombie": "Weil Sie Zombies mögen",
  "discovery.rail.becauseYouLike.survival":
    "Weil Sie Überlebensgeschichten mögen",
  "discovery.rail.becauseYouLike.space": "Weil Sie Weltraumabenteuer mögen",
  "discovery.rail.becauseYouLike.detective":
    "Weil Sie Detektivgeschichten mögen",
  "discovery.rail.becauseYouLike.organized-crime":
    "Weil Sie organisiertes Verbrechen mögen",
  "discovery.rail.becauseYouLike.period-drama":
    "Weil Sie Historiendramen mögen",
  "discovery.rail.becauseYouLike.psychological":
    "Weil Sie psychologische Geschichten mögen",
  "discovery.rail.becauseYouLike.mythology": "Weil Sie Mythologie mögen",
  "discovery.rail.becauseYouLike.isekai": "Weil Sie Isekai mögen",
  "discovery.rail.becauseYouLike.mecha": "Weil Sie Mecha mögen",
  "discovery.rail.becauseYouLike.martial-arts": "Weil Sie Kampfkunst mögen",
  "discovery.rail.becauseYouLike.music": "Weil Sie Musikgeschichten mögen",
  "discovery.rail.becauseYouLike.workplace":
    "Weil Sie Geschichten aus dem Berufsleben mögen",
  "discovery.rail.becauseYouLike.medical": "Weil Sie Arztdramen mögen",
  "discovery.rail.becauseYouLike.military": "Weil Sie Militärgeschichten mögen",
  "discovery.rail.becauseYouLike.spy": "Weil Sie Spionagegeschichten mögen",
  "discovery.rail.becauseYouLike.royal-politics": "Weil Sie Hofintrigen mögen",
  "discovery.rail.becauseYouLike.first-love":
    "Weil Sie Geschichten über die erste Liebe mögen",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Weil Sie verbotene Liebe mögen",
  "discovery.rail.becauseYouLike.lgbtq": "Weil Sie LGBTQ+-Geschichten mögen",
  "discovery.rail.becauseYouLike.samurai": "Weil Sie Samurai mögen",
  "discovery.rail.becauseYouLike.magical-girl": "Weil Sie Magical Girls mögen",
  "settings.keepHistoryForever": "Verlauf dauerhaft aufbewahren",
  "settings.historyRetentionDaysHeader": "Verlauf aufbewahren für",
  "settings.historyRetentionDaysSuffix": "Tage",
  "settings.securitySessionDurationSuffix": "Tage",
  "settings.generalSaved": "Allgemeine Einstellungen gespeichert.",
  "settings.historyRetentionValidation":
    "Die Anzahl der Tage für die Verlaufsaufbewahrung muss mindestens 1 sein, sofern der Verlauf nicht dauerhaft aufbewahrt wird.",
  "settings.imageCacheTitle": "Bildcache",
  "settings.imageCacheMaxSizeLabel": "Größe des Bildcaches",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES ist aktiv. Sein Wert ist wirksam; das gespeicherte Limit gilt, sobald die Überschreibung durch die Umgebung entfernt ist.",
  "settings.imageCacheMaxSizeValidation":
    "Die maximale Größe des Bildcaches muss mindestens 1 MiB betragen.",
  "settings.clearImageCache": "Bildcache leeren",
  "settings.clearingImageCache": "Bildcache wird geleert…",
  "settings.imageCacheClearQueued": "Zurücksetzen des Bildcaches eingereiht.",
  "settings.pluginHttpTrustTitle":
    "Vertrauenswürdige HTTPS-Zertifikate für Plugins",
  "settings.pluginHttpTrustAdvancedLabel": "Erweiterte Funktion",
  "settings.pluginHttpTrustStoredCount": "{{count}} gespeichert",
  "settings.pluginHttpTrustDescription":
    "Erweitere das Vertrauen für ausgehendes HTTPS von WASM-Plugins um zusätzliche private oder selbst verwaltete Zertifizierungsstellen.",
  "settings.pluginHttpTrustWarningTitle":
    "Nur verwenden, wenn du der Zertifizierungsstelle vertraust",
  "settings.pluginHttpTrustWarningBody":
    "Diese Zertifikate erweitern das HTTPS-Vertrauen für ausgehende Plugin-Anfragen. Lade nur Dateien von Zertifizierungsstellen hoch, die du kontrollierst oder denen du ausdrücklich vertraust.",
  "settings.pluginHttpTrustUploadButton":
    "Vertrauenswürdige Zertifikate hochladen",
  "settings.pluginHttpTrustClearButton": "Alle löschen",
  "settings.pluginHttpTrustEmpty":
    "Keine zusätzlichen vertrauenswürdigen Zertifikate hochgeladen.",
  "settings.pluginHttpTrustEntryLabel": "Vertrauenswürdiges Zertifikat",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "Die hochgeladene Datei enthielt keinen PEM-Zertifikatsblock und kein DER-Zertifikat.",
  "settings.pluginHttpTrustUploadTrailingText":
    "Die hochgeladene PEM-Datei enthielt unerwarteten Text, der kein Zertifikat ist.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Das hochgeladene Zertifikat konnte nicht gelesen werden.",
  "settings.pluginHttpTrustUploadReadError":
    "Die hochgeladene Zertifikatsdatei konnte nicht verarbeitet werden.",
  "settings.languageChangeTitle": "Sprache ändern",
  "settings.languageChangeWarning":
    "Wenn Sie zu {{language}} wechseln, werden die Metadaten für alle Titel in Ihrer Bibliothek (Namen, Beschreibungen, Sortiertitel) in der neuen Sprache erneut heruntergeladen. Dies kann je nach Größe Ihrer Bibliothek mehrere Minuten dauern. Die Schnittstelle wird sich sofort ändern.",
  "settings.languageChangeConfirm": "Sprache ändern",
  "settings.metadataRehydrationStarted":
    "Metadaten-Rehydrierung gestartet. Die Titel werden im Hintergrund aktualisiert.",
  "settings.metadataLanguageMismatch":
    "Titel und Beschreibungen werden in dieser Sprache abgerufen: {{current}}.",
  "settings.metadataLanguageApply": "{{language}} für Metadaten verwenden",
  "theme.label": "Design",
  "theme.light": "Hell",
  "theme.dark": "Dunkel",
  "theme.system": "System",
  "search.globalPlaceholder": "Filme, Serien, Anime, Einstellungen suchen…",
  "search.globalPlaceholderNoLibrary":
    "Filme, Serien, Anime, Einstellungen und Aktionen suchen…",
  "search.overlayPlaceholder":
    "Filme, Serien, Anime, deine Bibliothek und Navigation suchen…",
  "search.overlayPlaceholderNoLibrary":
    "Filme, Serien, Anime, Einstellungen und Aktionen suchen…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Strg+K",
  "search.title": "Globale Suche",
  "search.subtitle":
    "Filme, Serien, Anime, deine Bibliothek und Navigation durchsuchen.",
  "search.subtitleNoLibrary":
    "Filme, Serien, Anime, Einstellungen und Aktionen durchsuchen.",
  "search.subtitleWithQuery": "Ergebnisse für „{{query}}“",
  "search.statusLoading": "Suche nach „{{query}}“…",
  "search.statusResultOne": "1 Ergebnis für „{{query}}“",
  "search.statusResultOther": "{{count}} Ergebnisse für „{{query}}“",
  "search.statusNoResults": "Keine Treffer für „{{query}}“",
  "search.tabAll": "Alle",
  "search.tabLibrary": "In Bibliothek",
  "search.inLibrary": "In Bibliothek",
  "search.actionsAndSettings": "Aktionen & Einstellungen",
  "search.alreadyInCollection": "bereits in deiner Sammlung",
  "search.resultCountOne": "1 Ergebnis",
  "search.resultCountOther": "{{count}} Ergebnisse",
  "search.monitored": "Überwacht",
  "search.unmonitored": "Nicht überwacht",
  "search.view": "Ansehen",
  "search.viewAll": "Alle anzeigen",
  "search.add": "Hinzufügen",
  "search.addToAnotherLibrary": "Zu einer weiteren Bibliothek hinzufügen",
  "search.requestForAnotherLibrary": "Für eine weitere Bibliothek anfragen",
  "search.chooseLibraryToView":
    "Bibliothek wählen, in der {{name}} angezeigt wird",
  "search.footerTip":
    "Nicht gefunden? Versuche einen anderen Begriff oder prüfe deine Indexer.",
  "search.searchTips": "Suchtipps",
  "search.tipTitles":
    "Suche nach Film-, Serien- oder Anime-Titel, Katalog, Einstellungsbereich oder Aktionsname.",
  "search.tipTitlesNoLibrary":
    "Suche nach Film-, Serien- oder Anime-Titel, Einstellungsbereich oder Aktionsname.",
  "search.tipTabs":
    "Nutze Tabs, um Ergebnisse auf Bibliothek, Navigation oder einen Katalogtyp einzugrenzen.",
  "search.tipTabsNoLibrary":
    "Nutze Tabs, um Ergebnisse auf Navigation oder einen Katalogtyp einzugrenzen.",
  "search.tipIndexers":
    "Nutze einen breiteren Begriff, bevor du Indexer für Titel prüfst, die nicht in den Metadaten erscheinen.",
  "search.noMatchesFor": "Keine Treffer für „{{query}}“",
  "search.emptyHint":
    "Versuche einen anderen Film, eine Serie, einen Anime, Katalognamen, Einstellungsbereich oder eine Aktion.",
  "search.emptyHintNoLibrary":
    "Versuche einen anderen Film, eine Serie, einen Anime, Einstellungsbereich oder eine Aktion.",
  "search.minimumQueryTitle": "Weitertippen",
  "search.minimumQueryHint":
    "Gib mindestens 2 Zeichen ein, um Bibliothek und Metadaten zu durchsuchen.",
  "search.minimumQueryHintNoLibrary":
    "Gib mindestens 2 Zeichen ein, um Metadaten zu durchsuchen.",
  "search.noCatalogMatches": "Noch keine Treffer im verwalteten Katalog.",
  "search.noMetadataMatches": "Noch keine Metadaten-Treffer in diesem Bereich.",
  "search.alreadyCataloged": "Bereits im Katalog",
  "search.cataloged": "Katalogisiert",
  "search.unavailable": "Nicht verfügbar",
  "search.configureAdd": "Hinzufüge-Optionen konfigurieren",
  "search.request": "Anfragen",
  "search.requesting": "Wird angefragt…",
  "search.addConfigLibrary": "Bibliothek",
  "search.addConfigQualityProfile": "Qualitätsprofil",
  "search.addConfigRootFolder": "Stammordner",
  "search.addConfigSeasonFolder": "Staffelordner",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Es ist noch kein Veröffentlichungstermin bekannt. Automatische Suchen warten, bis einer bekannt ist.",
  "search.addConfigMonitorType": "Überwachungstyp",
  "search.addConfigNoQualityProfiles": "Keine Qualitätsprofile konfiguriert.",
  "search.seasonFolder.enabled": "Aktiviert",
  "search.seasonFolder.disabled": "Deaktiviert",
  "search.monitorType.monitored": "Überwacht",
  "search.monitorType.unmonitored": "Nicht überwacht",
  "search.monitorType.futureEpisodes": "Zukünftige Episoden",
  "search.monitorType.missingAndFutureEpisodes":
    "Fehlende + zukünftige Episoden",
  "search.monitorType.allEpisodes": "Alle Episoden",
  "search.monitorType.firstSeason": "Erste Staffel",
  "search.monitorType.pilot": "Pilotfolge",
  "search.monitorType.allSeasonPilots": "Erste Folge jeder Staffel",
  "search.monitorType.none": "Keine",
  "search.monitorType.advanced": "Erweitert",
  "monitorSelection.seasons": "Staffeln",
  "monitorSelection.seriesMovies": "Serienfilme",
  "monitorSelection.specials": "Specials",
  "monitorSelection.season": "Staffel {{number}}",
  "monitorSelection.seasonNamed": "Staffel {{number}}: {{name}}",
  "monitorSelection.selectAll": "Alle auswählen",
  "monitorSelection.clear": "Leeren",
  "monitorSelection.retry": "Erneut versuchen",
  "monitorSelection.loading": "Staffeln werden geladen…",
  "monitorSelection.loadFailed":
    "Die Staffeln dieses Titels konnten nicht geladen werden.",
  "monitorSelection.noSeasons":
    "Für diesen Titel wurden keine Staffeln geliefert.",
  "monitorSelection.unavailable":
    "Die erweiterte Überwachung benötigt eine TVDB-Zuordnung, die dieses Ergebnis nicht hat.",
  "monitorSelection.emptyHint":
    "Wähle mindestens eine Staffel oder einen Serienfilm.",
  "monitorSelection.summaryPrefix": "Angefragt: {{selection}}",
  "monitorSelection.summaryMovies": "Filme: {{movies}}",
  "search.adding": "Wird hinzugefügt…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Series",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Metadatensuche",

  "toast.catalogAdded": "Zum Katalog hinzugefügt",
  "toast.catalogAddedAutoSearch": "Automatische Suche eingereiht.",
  "toast.releaseGrabbed": "Release geholt",
  "toast.titleImported": "Titel importiert",
  "toast.viewInCatalog": "Im Katalog anzeigen",
  "toast.viewInActivity": "In Aktivität anzeigen",

  "label.back": "Zurück",
  "label.close": "Schließen",
  "label.copy": "Kopieren",
  "label.copied": "Kopiert",
  "label.dismiss": "Ausblenden",
  "pwa.offline":
    "Du bist offline. Einige Funktionen sind möglicherweise nicht verfügbar.",
  "pwa.installApp": "Scryer installieren",
  "pwa.iosInstallHint":
    'Tippe auf das Teilen-Symbol und wähle "Zum Home-Bildschirm" zum Installieren.',
  "smgUpgrade.deprecatedTitle": "Scryer-Update empfohlen",
  "smgUpgrade.deprecatedBody":
    "Der Support für diese Scryer-Version endet bald. Aktualisiere bald, um Scryer weiter zu nutzen.",
  "smgUpgrade.blockedTitle": "Scryer-Update erforderlich",
  "smgUpgrade.blockedBody":
    "Diese Scryer-Version wird nicht mehr unterstützt. Aktualisiere jetzt, um Scryer weiter zu nutzen.",
  "smgUpgrade.minimumVersion": "Mindestens unterstützte Version: {{version}}",
  "smgUpgrade.deadline": "Supportende: {{date}}",
  "smgUpdate.title": "Scryer-Update verfügbar",
  "smgUpdate.body":
    "Du verwendest {{current}}. Die neueste Version ist {{latest}}.",
  "smgUpdate.releaseNotes": "Versionshinweise",
  "title.addAndQueue": "Hinzufügen und in Warteschlange",
  "title.addToCatalog": "Zum Katalog hinzufügen",
  "title.name": "Titelname",
  "title.namePlaceholder": "TVDB nach Titel durchsuchen",
  "title.facet": "Typ",
  "title.manageMovies": "Filme verwalten",
  "title.manageSeries": "Serien verwalten",
  "title.manageAnime": "Anime verwalten",
  "title.monitored": "Überwacht",
  "title.unmonitored": "Nicht überwacht",
  "title.ended": "Beendet",
  "title.continuing": "Fortsetzung",
  "title.upcoming": "Bevorstehende",
  "title.backToFacet": "Zurück zu {{facet}}",
  "title.notFound": "Titel nicht gefunden.",
  "title.noPoster": "Kein Poster",
  "title.addedAt": "Hinzugefügt {{date}}",
  "title.monitorAction": "Überwachen",
  "title.unmonitorAction": "Nicht mehr überwachen",
  "title.renameAction": "Umbenennen",
  "title.moveAction": "Verschieben",
  "title.filterPlaceholder": "Verwaltete Titel filtern",
  "title.loading": "Keine Daten geladen",
  "title.noManaged": "Keine Titel für diesen Bereich gefunden.",
  "title.statusTemplate": "{{count}} Titel geladen.",
  "title.contextPanelTitle": "Titeldetails",
  "title.contextTitleList": "Titelliste",
  "title.contextListDisclosure": "Liste",
  "title.showTitleList": "Liste anzeigen",
  "title.sortBy": "Sortieren nach",
  "title.sortAscending": "Aufsteigend",
  "title.sortDescending": "Absteigend",
  "title.sameFilmAsSeriesMovie":
    "Wird auch als Serienfilm von {{titles}} verfolgt.",
  "title.sameFilmAsMovieTitle": "Wird auch als Film verfolgt: {{titles}}.",
  "title.sameFilmBeforeAdd":
    "Wird bereits als Serienfilm von {{titles}} verfolgt.",
  "title.sameFilmMarker": "Wird auch als Film verfolgt",
  "title.hideTitleList": "Liste ausblenden",
  "title.contextForYouTitle": "Aus deiner Bibliothek empfohlen",
  "title.contextForYouTop": "Top",
  "title.contextPopular": "Beliebt",
  "title.contextForYouTopMoviesThisWeek": "Top-Filme dieser Woche",
  "title.contextForYouTopSeriesThisWeek": "Top-Serien dieser Woche",
  "title.contextForYouTopAnimeThisWeek": "Top-Anime dieser Woche",
  "title.contextForYouGenre": "Weil du {{genre}} magst",
  "title.contextForYouTag": "Weil du {{tag}} magst",
  "title.contextForYouAcclaimed": "Gefeiert – nicht in deiner Bibliothek",
  "title.contextForYouCompleteCollection": "Vervollständige die Sammlung",
  "title.contextForYouReasonTop": "Starke Übereinstimmung mit der Bibliothek",
  "title.contextForYouReasonWeekly": "Wöchentliches Bibliothekssignal",
  "title.contextForYouReasonGenre": "Passt zu deinem {{genre}}-Regal",
  "title.contextForYouReasonTag": "Passt zu deinem {{tag}}-Regal",
  "title.contextForYouReasonAcclaimed":
    "Sehr gut bewertet und nicht in deiner Bibliothek",
  "title.contextForYouReasonCollection": "Teil einer Sammlung, die du hast",
  "title.contextForYouEmptyTitle": "Noch keine Empfehlungen",
  "title.contextForYouEmptyBody":
    "Füge Titel hinzu oder scanne sie, um diese Bibliotheksansicht aufzubauen.",
  "title.topBilledCast": "Hauptbesetzung",
  "title.dubCast": "Synchronbesetzung",
  "title.dubCastLanguage": "Sprache",
  "title.contextMoreLikeThis": "Ähnliche Titel",
  "title.contextBlockedReleases": "Gesperrte Releases",
  "title.clearBlockedRelease": "{{releaseName}} von der Sperrliste entfernen",
  "title.clearBlockedReleaseHint":
    "Entferne dieses Release von der Sperrliste, damit es wieder geholt werden kann",
  "title.markedBadFile": "Als fehlerhaft markiert",
  "title.badFileEntry": "Fehlerhafte Datei ({{size}})",
  "title.unmarkBadFile":
    "Markierung als fehlerhaft für {{releaseName}} aufheben",
  "title.unmarkBadFileAction": "Markierung als fehlerhaft aufheben",
  "title.unmarkBadFileHint":
    "Hebe die Markierung dieser Datei auf, damit derselbe Inhalt wieder importiert werden kann.",
  "title.contextAdded": "Hinzugefügt",
  "title.columns": "Spalten",
  "title.toggleColumns": "Spalten ein-/ausblenden",
  "title.table.groupCore": "Grundlegend",
  "title.table.groupRatings": "Bewertungen",
  "title.table.groupMedia": "Medien",
  "title.table.groupOperational": "Betrieb",
  "title.table.facet": "Typ",
  "title.table.library": "Bibliothek",
  "title.table.monitored": "Überwacht",
  "title.table.qualityTier": "Qualität",
  "title.table.profile": "Profil",
  "title.table.episodes": "Folgen",
  "title.table.year": "Jahr",
  "title.table.runtime": "Laufzeit",
  "title.table.avgRuntime": "Ø Laufzeit",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} Folgen",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} Folgen (gesamt: {{total}})",
  "title.table.status": "Status",
  "title.table.root": "Stammordner",
  "title.table.popularity": "Beliebtheit",
  "title.table.resolution": "Auflösung",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Audio-Codec",
  "title.table.size": "Größe",
  "title.viewModeToggle": "Ansichtsmodus",
  "title.viewModeCompact": "Kompakt",
  "title.viewModePosterTable": "Liste",
  "title.viewModePoster": "Posteransicht",
  "title.viewModeGraph": "Graphansicht",
  "libraryGraph.regionLabel": "Bibliotheksgraph",
  "libraryGraph.resetView": "Graph einpassen",
  "libraryGraph.clustersLabel": "Cluster",
  "libraryGraph.clusterAroundTitle": "Rund um {{title}}",
  "libraryGraph.unplaced": "Nicht zugeordnete Titel",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}} Titel)",
  "libraryGraph.linkedBy": "Verbunden durch",
  "libraryGraph.empty":
    "Keiner der Titel in dieser Ansicht ist bereits im Bibliotheksgraphen.",
  "libraryGraph.edgeKind.semantic": "Ähnlich",
  "libraryGraph.edgeKind.sequel": "Fortsetzung",
  "libraryGraph.edgeKind.prequel": "Vorgeschichte",
  "libraryGraph.edgeKind.coWatch": "Oft zusammen geschaut",
  "libraryGraph.edgeKind.relation": "Verwandt",
  "libraryGraph.edgeKind.affinity": "Gemeinsames Interesse: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Gemeinsames Interesse",
  "libraryGraph.edgeKind.other": "Verbunden",
  "libraryGraph.edgeKind.recommendation": "Empfohlen",
  "libraryGraph.notBuilt": "Der Bibliotheksgraph wurde noch nicht erstellt.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Dieser Titel kann nicht weiter erkundet werden.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Dieser Titel passt nicht zum Medientyp dieser Bibliothek und kann hier nicht erkundet werden.",
  "libraryGraph.moreLikeThisEmpty": "Noch nichts Ähnliches gefunden.",
  "libraryGraph.backToOverview": "Zurück zur Übersicht",
  "libraryGraph.findingMoreLikeThis": "Suche ähnliche Titel…",
  "libraryGraph.reason.recommendedBy": "Empfohlen auf {{sources}}",
  "libraryGraph.reason.similarOn": "Ähnlich auf {{sources}}",
  "libraryGraph.reason.shares": "Gemeinsam: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Empfehlungsgruppen",
  "libraryGraph.notInLibrary": "Nicht in deiner Bibliothek",
  "libraryGraph.inLibrary": "In deiner Bibliothek",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, nicht in deiner Bibliothek",
  "libraryGraph.trailLabel": "Erkundet",
  "libraryGraph.canvasLabel":
    "Bibliotheksgraph. Mit den Pfeiltasten wechselst du zwischen Titeln eines Clusters, mit Enter öffnest du einen.",
  "title.bulkSelectionCount": "{{count}} ausgewählt",
  "title.bulkSelectionPanelTitle": "Mehrfachauswahl",
  "title.bulkEditTitle": "Ausgewählte Titel bearbeiten",
  "title.bulkEditDescription":
    "Änderungen auf {{count}} ausgewählte Titel anwenden.",
  "title.bulkDeleteTitle": "Ausgewählte Titel löschen",
  "title.bulkDeleteDescription":
    "{{count}} ausgewählte Titel aus dem Katalog entfernen.",
  "title.bulkRenameTitle": "Ausgewählte Titel umbenennen",
  "title.bulkRenameDescription":
    "Umbenennungen für {{count}} ausgewählte Titel in der Vorschau ansehen und anwenden.",
  "title.selectTitle": "{{name}} auswählen",
  "title.selectAllTitles": "Alle sichtbaren Titel auswählen",
  "title.seasonMonitored": "Staffel überwacht",
  "title.episodeMonitored": "Episode überwacht",
  "title.seriesMovieMonitored": "Serienfilm überwacht",
  "title.deleteFilesOnDisk": "Dateien auf der Festplatte löschen",
  "title.seasonsAndEpisodes": "Staffeln und Folgen",
  "title.noTrackedSeasons":
    "Für diese Serie werden noch keine Staffeln überwacht.",
  "title.fetchingData": "Daten werden geladen",
  "title.files": "Dateien",
  "title.noFilesTracked": "Keine Dateien erfasst.",
  "title.noFilesTrackedHint":
    "Führe einen Bibliotheksscan aus, um Dateien auf dem Datenträger zu erkennen.",
  "title.configureRootFoldersHint":
    "Konfiguriere deine Root-Datenordner in den Bereichseinstellungen, bevor du diese Bibliothek scannst.",
  "title.invalidRootFoldersTitle":
    "Ein oder mehrere Stammordner sind ungültig.",
  "title.invalidRootFoldersHint":
    "Korrigiere die konfigurierten Stammordner in den Facetteneinstellungen, bevor du einen Bibliotheksscan ausführst.",
  "title.configureRootFoldersButton": "Root-Datenordner konfigurieren",
  "title.descriptionUnavailable": "Keine Beschreibung verfügbar.",
  "title.canon": "Kanon",
  "title.mixed": "Gemischt",
  "title.specials": "Spezialfolgen",
  "title.seasonNumber": "Staffel {{number}}",
  "title.episodeRange": "Folgen {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} Folge",
  "title.episodeCountOther": "{{count}} Folgen",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} Releases · {{indexerCount}} Indexer durchsucht",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} Releases · {{done}}/{{total}} Indexer",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} Releases · {{searched}}/{{total}} Indexer durchsucht",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} Indexer fehlgeschlagen: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} Indexer übersprungen: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} Indexer nur teilweise durchsucht, über ihrem Abfragebudget: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: kann in {{seconds}} s erneut abgefragt werden",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "{{count}} Usenet-Release(s) ausgeblendet, kein aktivierter Usenet-Download-Client: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "{{count}} Torrent-Release(s) ausgeblendet, kein aktivierter Torrent-Download-Client: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "{{count}} Direktdownload-Release(s) ausgeblendet, kein aktivierter HTTP-Download-Client: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "{{count}} Usenet-Release(s) ausgeblendet, das Plugin eines aktivierten Download-Clients ist nicht geladen: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "{{count}} Torrent-Release(s) ausgeblendet, das Plugin eines aktivierten Download-Clients ist nicht geladen: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "{{count}} Direktdownload-Release(s) ausgeblendet, das Plugin eines aktivierten Download-Clients ist nicht geladen: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "{{count}} Release(s) ausgeblendet, kein aktivierter Download-Client nimmt sie an: {{names}}",
  "title.noReleasesFound": "Keine Releases für {{name}} gefunden.",
  "title.searchNeedsDownloadClientTitle":
    "Suche erfordert einen Download-Client",
  "title.searchNeedsDownloadClientDescription":
    "Konfiguriere mindestens einen Download-Client, bevor du auf dieser Titelseite Suche oder interaktive Suche verwendest.",
  "title.searchNeedsDownloadClientAction": "Download-Clients öffnen",
  "title.qualityProfile": "Qualitätsprofil",
  "title.rootFolder": "Stammordner",
  "title.catalogFilters.allRootFolders": "Alle Stammordner",
  "title.catalogFilters.selectedCount": "{{count}} ausgewählt",
  "title.catalogFilters.minimumYear": "Frühestes Erscheinungsjahr",
  "title.catalogFilters.maximumYear": "Spätestes Erscheinungsjahr",
  "title.catalogFilters.loadError":
    "Filteroptionen konnten nicht aktualisiert werden.",
  "title.catalogFilters.retry": "Filteroptionen erneut laden",
  "title.defaultRootFolder": "Standard ({{path}})",
  "title.inheritDefault": "Standard erben",
  "title.inheritQualityProfile": "Erben ({{name}})",
  "title.monitoredSection": "{{facet}} überwacht",
  "title.searchReleasesAction": "Releases suchen",
  "title.queueLatest": "Neuestes abrufen",
  "search.addConfigRequiredAudio": "Erforderliche Audiosprache",
  "search.addConfigPreferredAudio": "Bevorzugte Audiosprache",
  "search.addConfigAudioChoose": "Sprachen wählen",
  "search.addConfigAudioRequireNone": "Keine verlangen",
  "search.addConfigInheritLibrary": "Von Bibliothek übernehmen",
  "title.preferredAudioLanguages": "Bevorzugte Audiosprachen",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Diese Audiosprache kennt Scryer nicht.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Automatische Sicherungen erfordern einen Sicherungsschlüssel.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "Der Schlüssel für automatische Backups kann nicht gelöscht werden, solange automatische Backups eingeschaltet sind. Schalte automatische Backups zuerst aus.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "Der Schlüssel für automatische Sicherungen kann nicht in derselben Anfrage ersetzt und gelöscht werden.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "Der Schlüssel für automatische Sicherungen muss mindestens 8 Zeichen ohne Leerraum haben.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "Der Sicherungspfad muss ein Verzeichnis sein.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "Der Sicherungspfad ist nicht beschreibbar.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Dieses Qualitätsprofil kann nicht entfernt werden, da es der globale Standard ist.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Dieses Qualitätsprofil kann nicht entfernt werden, da eine Bibliothek es für Anfragen erlaubt.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Dieses Qualitätsprofil kann nicht entfernt werden, da eine Bibliothek es verwendet.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Dieses Qualitätsprofil kann nicht entfernt werden, da es das konfigurierte Profil für einen Medientyp ist.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Dieses Qualitätsprofil kann nicht entfernt werden, da ausstehende Medienanfragen es verwenden.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Dieses Qualitätsprofil kann nicht entfernt werden, da Titel es verwenden.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Vertrauenswürdige Proxys können nicht gleichzeitig gespeichert und zurückgesetzt werden.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Die Spalten der Katalogansicht müssen zur gespeicherten Geräteklasse und Facette passen.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "Das Bündel vertrauenswürdiger Zertifikate enthielt kein lesbares X.509-Zertifikat.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Ändere das Passwort des Standard-Admins, bevor du die Formularanmeldung aktivierst.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Richte eine aktivierte Anmeldung für einen Vollzugriffs-Administrator ein, bevor du die Formularanmeldung aktivierst.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Die Obergrenze für Bereiche pro Abgleichzyklus muss mindestens 1 betragen.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Für diesen Medientyp gibt es keine Standardbibliothek.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "Die Standardverfügbarkeit für Filme muss announced, in_cinemas oder released sein.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "Eine Verzögerungsprofil-ID ist erforderlich.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Ein Verzögerungsprofil nennt eine unbekannte Bibliothek.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Das Verzögerungsprofil wurde nicht gefunden.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Jeder Routing-Eintrag für Download-Clients muss einen Download-Client nennen.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Jeder Eintrag für ein vertrauenswürdiges Zertifikat muss genau ein X.509-Zertifikat enthalten.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Das Sicherungsverzeichnis konnte nicht erstellt werden.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Nachfolgender PEM-Inhalt des vertrauenswürdigen Zertifikats konnte nicht gelesen werden.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Der PEM-Block des vertrauenswürdigen Zertifikats konnte nicht gelesen werden.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Die Testdatei im Sicherungspfad konnte nicht entfernt werden.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "Die Formularanmeldung kann nicht ausgeschaltet werden, solange SCRYER_DISABLE_DEFAULT_ADMIN true ist, da der Betrieb ohne Anmeldung das Standard-Admin-Konto verwendet; entferne zuerst diese Einstellung und starte neu.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "Die Aufbewahrung des Verlaufs muss mindestens 1 Tag betragen.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "Die maximale Größe des Bildcaches muss mindestens 1 MiB betragen.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Jeder Routing-Eintrag für Indexer muss einen Indexer nennen.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "Die Sprache muss ein Sprachcode aus höchstens 16 Buchstaben, Ziffern oder Bindestrichen sein.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "Du hast keinen Zugriff auf diese Bibliothek.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND":
    "Die Bibliothek wurde nicht gefunden.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "Ein Limit ist erforderlich und muss größer als null sein.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "Mindestens eine Änderung an den Medieneinstellungen ist erforderlich.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "Die Metadatensprache muss eine von eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces oder rus sein.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "„Specials und OVAs überwachen“ ist nur für Anime-Bibliotheken verfügbar.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Die Einstellungen der Filmtabelle dürfen keine Folgenspalte enthalten.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Einstellungen zur Filmverfügbarkeit erfordern eine Filmbibliothek.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Einstellungen zur Filmverfügbarkeit erfordern den Bereich Film.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "Der Veröffentlichungsmarkt für Filme muss ein zweibuchstabiger Ländercode nach ISO 3166 sein.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "Der Interpreter muss ein absoluter Pfad oder ein Befehlsname ohne Pfadtrennzeichen sein.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "Die Farbe muss eine Hex-Farbe im Format #RRGGBB sein.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "Die Mindestlänge für Passwörter muss mindestens 8 betragen.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "Die Berechtigungsgruppe ist ungültig: Ihre numerische Gruppen-ID liegt außerhalb des gültigen Bereichs.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Wähle eine Persona, wenn diese Einstellung nicht von global erbt.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "„.plexmatch beim Import schreiben“ ist nur für Serien und Anime verfügbar.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "„.plexmatch beim Import schreiben“ ist nur für Serien- und Anime-Bibliotheken verfügbar.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED":
    "Ein Qualitätsprofil ist erforderlich.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Wähle ein Qualitätsprofil, wenn diese Einstellung nicht von global erbt.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Zwei Qualitätsprofil-IDs unterscheiden sich nur in der Groß-/Kleinschreibung.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Diese Qualitätsprofil-ID ist mehrdeutig, da sich Profil-IDs nur in der Groß-/Kleinschreibung unterscheiden.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "Eine Qualitätsprofil-ID ist erforderlich.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Das Qualitätsprofil wurde nicht gefunden.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "Das Qualitätsprofil ist unbekannt.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "Der Papierkorbpfad ist unsicher oder überschneidet sich mit verwalteten Medien.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "Die Aufbewahrung im Papierkorb muss zwischen 1 und 3650 Tagen liegen.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Ein Qualitätsprofil für Anfragen ist unbekannt.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "Die Rückfallgrenze für den erneuten Abgleich darf nicht negativ sein.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Ein Stammordnerpfad ist erforderlich.",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "Mindestens ein Stammordner ist erforderlich.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Staffelordner gelten nur für Serien- und Anime-Bibliotheken.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Vorlagen für Staffelordner werden nur für Serien und Anime unterstützt.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "Die Sitzungsdauer muss zwischen 1 und 365 Tagen liegen.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "Dieser Einstellungswert ist ungültig. Eine Berechtigungsmaske ist eine 3- oder 4-stellige Oktalzahl.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "Eine Quelle ist erforderlich.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Die Prozentwerte für die Mindestbewertung von Untertiteln müssen zwischen 0 und 100 liegen.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "Das Suchintervall für Untertitel muss mindestens 1 Stunde betragen.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "Der maximale Versatz der Untertitelsynchronisierung darf nicht negativ sein.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Die Prozentwerte für Schwellen der Untertitelsynchronisierung müssen zwischen 0 und 100 liegen.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "Die Spaltenreihenfolge der Tabelle muss größer oder gleich 0 sein.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Eine Tabellenspalte wird nicht unterstützt.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "Die Aktualisierung des Titelbild-Caches läuft bereits.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "Das Bündel vertrauenswürdiger Zertifikate muss PEM-kodierte X.509-Zertifikate enthalten.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "Das Bündel vertrauenswürdiger Zertifikate darf nur PEM-Blöcke mit X.509-Zertifikaten enthalten.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Mindestens ein Medientyp muss sichtbar bleiben.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Mindestens ein Medientyp muss eingeschaltet bleiben.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Dieser Medientyp ist für diese Instanz ausgeschaltet.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "Die Spalteneinstellungen einer Tabelle führen dieselbe Spalte mehrfach auf.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "Du hast keine Berechtigung, Qualitätsprofile anzusehen.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "Du hast keine Berechtigung, die Papierkorb-Einstellungen anzusehen.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "Du hast keine Berechtigung, die Überprüfungseinstellungen anzusehen.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "Das Archiv-Plugin unterstützt dieses Untertitel-Archivformat nicht.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "Die Ausgabe des Archiv-Plugins hat das Ausgabeverzeichnis verlassen.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "Das Untertitelarchiv enthielt keine unterstützte Untertiteldatei.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "Die Datei ist zu klein für den Untertitel-Dateihash.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND":
    "Die Mediendatei wurde nicht gefunden.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Es sind keine aktivierten Untertitelanbieter konfiguriert.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Die Untertitel-Begleitdatei darf kein symbolischer Link sein.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "Das Untertitelarchiv enthält zu viele Dateien.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "Das Untertitelarchiv enthält mehrere gleich bewertete Untertiteldateien.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Die Untertitel-Artefakte enthalten zu viele Dateien.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "Das Untertitel-Artefakt überschreitet die Verschachtelungs- oder Eingabegrenzen.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "Das Untertitel-Artefakt wird beim Entpacken größer als die Grenze von 128 MiB.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Nicht unterstütztes Format des Untertitel-Artefakts.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Nicht unterstütztes Untertitelformat.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Ungültiger Sprachcode für Untertitel.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Kein installiertes Untertitel-Plugin unterstützt diesen Anbietertyp.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Mindestens ein Konfigurationsfeld des Untertitelanbieters muss angegeben werden.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Die Einstellungen des Untertitelanbieters müssen ein gültiges JSON-Objekt sein.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "Der Konfigurationsname des Untertitelanbieters darf nicht leer sein.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Die Konfiguration des Untertitelanbieters wurde nicht gefunden.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Dieser Untertitelanbieter ist nicht eingerichtet.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Der Typ des Untertitelanbieters darf nicht leer sein.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "Die Untertitel-Begleitdatei hat sich während der Inhaltsprüfung geändert.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Die Untertitel-Begleitdatei überschreitet die Größengrenze für die Inhaltsprüfung.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Die Untertitel-Begleitdatei muss eine reguläre Datei sein.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "Der Titel wurde nicht gefunden.",
  "error.reason.TITLE_NOT_FOUND": "Der Titel konnte nicht gefunden werden.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "Die Lebenszyklus-Suche erfordert eine akzeptierte Quittung für ihren Beschaffungsauftrag.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "Die manuelle Bereinigung erfordert Titel und Facette.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "Der Download wartet auf den Abgleich des erneuten Versuchs.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "Die Download-Bindung hat sich während des erneuten Versuchs geändert; ein Abgleich ist erforderlich.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Dieser Download hat noch keine stabile Identität; seine Quellen bleiben zurückgehalten.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "Der erneute Download-Versuch besitzt diesen Auftrag nicht mehr.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Die Download-Übermittlung wurde nicht gefunden.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "Der Import wurde nicht gefunden.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "Der Import hat sich während der Freigabeanforderung geändert; aktualisiere die Warteschlange.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "Der Download für den erneuten Importversuch wurde nicht gefunden.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Dieser Download wird noch importiert; gib seine Quellen frei, sobald das abgeschlossen ist.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Ein anderer Import dieses Downloads hält seine Quellen; aktualisiere die Warteschlange.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND":
    "Der Vorgang wurde nicht gefunden.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "Der erneute Versuch mit Passwort wartet auf den Abgleich; die Bindung bleibt erhalten.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "Die Antwort auf den erneuten Versuch gehört zu einem anderen Download; ein Abgleich ist erforderlich.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "Die Antwort auf den erneuten Versuch widerspricht dem beobachteten Fortschritt; ein Abgleich ist erforderlich.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "Die Quellbereinigung besitzt diesen Download bereits.",
  "error.ruleUnknownInputPath":
    "Unbekannter Regel-Eingabepfad: {{path}}. Wähle ein dokumentiertes Feld.",
  "error.ruleDynamicInputPath":
    "Dieser Regel-Eingabepfad kann nicht statisch aufgelöst werden: {{path}}. Nenne das Feld direkt.",
  "error.rulePackageRequired":
    "Die Regel muss ihr zugewiesenes Paket deklarieren.",
  "error.ruleInputImportUnsupported":
    "Verweise direkt auf die Regeleingabe, statt sie unter einem anderen Namen zu importieren.",
  "error.ruleActionValueNotLiteral":
    "Weise diesem Kopf ein einfaches Literal zu: eine Zeichenkette in Anführungszeichen, eine ganze Zahl für set_lease_days oder eine Liste von Zeichenketten in Anführungszeichen für Tag- und Audiosprach-Köpfe.",
  "error.ruleActionValueInvalid":
    "Der Wert dieses Kopfes ist ungültig: Ein Name darf nicht leer sein, Tags müssen gültige Tag-Bezeichnungen sein, eine Reservierung liegt zwischen 0 und 3650 Tagen, und Überwachungs- und Sprachwerte müssen von Scryer angeboten werden.",
  "error.ruleActionUnknownQualityProfile":
    "Kein Qualitätsprofil hat diesen Namen, daher kann die Regel es nicht anwenden.",
  "error.ruleActionUndefinedTag":
    "Dieses Tag ist unter Einstellungen › Tags nicht definiert und wird daher beim Anwenden der Regel verworfen.",
  "settings.regoSnippet.shapeRequest":
    "Lege die Reservierung fest, die eine Genehmigung schreibt, wenn eine Bedingung zutrifft.",
  "settings.regoSnippet.tagRequest":
    "Versieh den angefragten Titel mit einem Tag, wenn eine Bedingung zutrifft.",
  "error.ruleHostHelperRedefined":
    "days_since wird von Scryer bereitgestellt und kann nicht neu definiert werden. Gib deiner eigenen Hilfsfunktion einen anderen Namen.",
  "error.ruleUnreferencedRule":
    "Diese Regel ist keine Aktion, und nichts anderes im Quelltext verwendet sie. Prüfe die Schreibweise, falls sie eine Aktion sein sollte.",
  "error.ruleMatchRequired":
    "Definiere für diesen Lebenszyklus-Matcher eine boolesche match-Regel.",
  "error.ruleVoteRequired":
    "Definiere für diese Anfrageregel eine Stimme (approve, deny oder manual), einen Wert, der die Genehmigung gestaltet, oder add_tags.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Wähle eine Aktion oder eine Aktionsfolge, nicht beides.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Wähle eine Aktion oder eine Aktionsfolge.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Verwende eine Aktionsfolgen-Eingabe, um eine Folge zu erstellen.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "Die Schemaversion der Aktionsfolge darf nicht negativ sein.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Ein Schritt zum Aufheben der Überwachung akzeptiert nur die Option für untergeordnete Elemente.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Wähle, ob der Schritt zum Aufheben der Überwachung untergeordnete Elemente einschließt.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Ein Qualitätsprofil-Schritt akzeptiert nur ein Zielprofil.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Wähle ein Ziel-Qualitätsprofil für den Schritt.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Ein Suchschritt akzeptiert nur eine Suchbedingung.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Wähle eine Suchbedingung für den Schritt.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Ein Tag-Schritt akzeptiert nur Tags.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "Wähle Tags für den Schritt.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Dieser Aktionsschritt akzeptiert keine Parameter.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Wähle eine Reservierungsdauer für die Vorschau oder eine unbefristete Reservierung, nicht beides.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Wähle die Verfügbarkeit „angekündigt“, „im Kino“ oder „veröffentlicht“.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "Die Mindestverfügbarkeit kann nur für einen Film festgelegt werden.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Staffelordner können nur für Serien oder Anime festgelegt werden.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "Die Release-Nummerierung kann nur für Serien oder Anime festgelegt werden.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "Die Bibliotheksnummerierung kann nur für Serien oder Anime festgelegt werden.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "Die erweiterte Überwachung kann nur für Serien oder Anime festgelegt werden.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Wähle für die erweiterte Überwachung mindestens eine Staffel oder einen Serienfilm.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Verwende die erweiterte Überwachung, um Staffeln oder Serienfilme auszuwählen.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Wähle eine unterstützte Metadatensprache.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Wähle höchstens 32 Suchoptionen.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Suchaliasse müssen zwischen 1 und 200 Zeichen ohne Steuerzeichen enthalten.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Wähle einen konfigurierten Bibliotheks-Stammordner.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Wähle einen Stammordner der Bibliothek des Titels.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "Die Bibliothek des Titels ist nicht verfügbar.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Wähle eine unterstützte Suchsprache.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "Die Konfiguration muss gültiges JSON sein.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "Die Benachrichtigungskonfiguration muss gültiges JSON sein.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Aktiviere die Formularanmeldung, bevor du die Anmeldung über Medienserver aktivierst.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Verwende für diesen Vorgang eine OAuth-Sitzung.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING":
    "Das Verzeichnis existiert nicht.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "Das Verzeichnis kann nicht gelesen werden.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "Das Verzeichnis kann nicht geöffnet werden.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "Die Definition der Lebenszyklus-Aktion ist ungültig.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "Das Beispiel für die Anfrageregel ist ungültig.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "Die automatische Suche erfordert einen Titel und optional eine Staffel, ohne Filter für Gesucht.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Wähle einen absoluten Verzeichnispfad.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Wähle ein Verzeichnis.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Die Audiosprache einer Route kennt Scryer nicht.",
  "lists.refusal.syncCapInvalid":
    "Die Höchstzahl an Titeln pro Synchronisierung muss mindestens 1 sein.",
  "lists.refusal.disabled":
    "Diese Liste ist ausgeschaltet. Schalte sie ein, um sie zu synchronisieren.",
  "lists.refusal.exclusionIdsRequired":
    "Ein Ausschluss braucht mindestens eine ID.",
  "lists.refusal.exclusionTitleRequired": "Ein Ausschluss braucht einen Titel.",
  "lists.refusal.accountRequired": "Wähle ein verbundenes Konto.",
  "lists.refusal.accountReconnectRequired":
    "Verbinde dieses Konto erneut, um es weiter zu nutzen.",
  "lists.refusal.accountProviderMismatch":
    "Dieses Konto gehört zu einem anderen Anbieter.",
  "lists.refusal.accountIdentityMissing":
    "Der Anbieter hat nicht angegeben, wessen Konto das ist. Verbinde es erneut.",
  "lists.refusal.accountIdentityUnverified":
    "Das Konto konnte nicht verifiziert werden. Verbinde es erneut.",
  "lists.refusal.accountLinkingUnsupported":
    "Dieser Anbieter unterstützt das Verbinden eines Kontos nicht.",
  "lists.refusal.accountLinkOriginInvalid":
    "Die Kontoverknüpfung kann nicht von dieser Adresse aus starten.",
  "lists.refusal.accountLinksTooMany":
    "Zu viele Kontoverbindungen warten auf ihren Abschluss. Schließe eine ab oder warte, bis sie abläuft, und verbinde dann erneut.",
  "lists.refusal.accountLinkResultInvalid":
    "Die Antwort des Anbieters war nicht verwendbar. Starte die Verbindung erneut.",
  "lists.refusal.accountLinkIssuerInvalid":
    "Die Antwort kam nicht vom Anbieter. Starte die Verbindung erneut.",
  "lists.refusal.accountKeyUnsupported":
    "Die Konten dieses Anbieters werden nicht mit einem Schlüssel verbunden.",
  "lists.refusal.accountKeyRequired":
    "Dieser Anbieter verbindet sich mit deinem eigenen Schlüssel, und das installierte Anbieter-Plugin fragt nicht danach. Ein Administrator muss das Plugin aktualisieren.",
  "lists.refusal.accountKeyInvalid":
    "Das sieht nicht wie ein Schlüssel aus. Füge ihn als eine Zeile ohne Leerzeichen ein.",
  "lists.refusal.accountKeyRejected":
    "Der Anbieter hat diesen Schlüssel nicht akzeptiert. Prüfe, ob du ihn vollständig kopiert hast, und versuche es dann erneut.",
  "lists.refusal.accountAuthUnavailable":
    "Kontoverbindungen sind auf diesem Server nicht verfügbar.",
  "lists.refusal.accountAuthAccessDenied":
    "Der Anbieter hat keinen Zugriff gewährt. Verbinde erneut und genehmige die Anfrage.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "Der Anbieter hat die Genehmigung nicht akzeptiert. Starte die Verbindung erneut.",
  "lists.refusal.accountAuthBusy":
    "Scryer bearbeitet gerade zu viele Kontoverbindungen. Versuche es gleich noch einmal.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Scryers Anmeldedienst konnte diesen Server nicht bestätigen. Versuche es in ein paar Minuten erneut. Passiert das weiterhin, sollte ein Administrator prüfen, ob die Uhr des Servers stimmt und ob er das Internet erreichen kann.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "Die eigene App dieses Servers für den Anbieter hat eine Rückrufadresse, die nicht zu der Adresse passt, unter der Scryer geöffnet wird. Ein Administrator muss sie in den Einstellungen des Anbieters korrigieren.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "Die Antwort des Anbieters war nicht verwendbar. Starte die Verbindung erneut.",
  "lists.refusal.accountAuthInvalidRequest":
    "Die Verbindungsanfrage war nicht verwendbar. Starte die Verbindung erneut.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Dieser Anbieter ist noch nicht für Kontoverbindungen eingerichtet. Ein Administrator muss die Einrichtung des Anbieters abschließen.",
  "lists.refusal.accountAuthProviderRejected":
    "Der Anbieter hat die Verbindung abgelehnt. Starte die Verbindung erneut.",
  "lists.refusal.accountAuthProviderUnavailable":
    "Der Anbieter antwortet gerade nicht. Versuche es später erneut.",
  "lists.refusal.accountAuthRateLimited":
    "Der Anbieter hat Scryer gebeten, langsamer zu machen. Warte eine Minute und versuche es dann erneut.",
  "lists.refusal.accountAuthReconnectRequired":
    "Der Anbieter akzeptiert diese Anmeldung nicht mehr. Starte die Verbindung erneut.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Scryers Anmeldedienst antwortet gerade nicht. Versuche es später erneut.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Dieser Server konnte den Anbieter nicht erreichen. Prüfe seine Internetverbindung und versuche es dann erneut.",
  "lists.refusal.accountAuthUnsupported":
    "Die Konten dieses Anbieters können nicht auf diese Weise verbunden werden.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Dieser Anbieter nimmt keine eigene App an. Ein Administrator muss sie aus den Einstellungen des Anbieters entfernen.",
  "lists.refusal.providerAppUnsupported":
    "Dieser Anbieter nimmt keine eigene App an.",
  "lists.refusal.providerAppRedirectInvalid":
    "Die Weiterleitungs-URI ist keine gültige URL.",
  "lists.refusal.providerAppIncomplete":
    "Eine Anbieter-App braucht eine Client-ID, ein Secret, wo der Anbieter eines verlangt, und eine gültige Konto-Rückruf-URI.",
  "requests.requestedAudioLanguages": "Angefragte Audiosprachen",
  "requests.requestedRequiredAudio": "Erforderlich: {{languages}}",
  "requests.requestedPreferredAudio": "Bevorzugt: {{languages}}",
  "requests.requestedMonitorType": "Angefragte Überwachung",
  "requests.libraryDefaultProfile": "Bibliotheksstandard",
  "requests.updated": "Aktualisiert",
  "requests.status.pending": "Ausstehend",
  "requests.status.approved": "Genehmigt",
  "requests.status.canceled": "Abgebrochen",
  "status.requestApproved": "{{name}} genehmigt.",
  "status.requestApprovedSearchFailed":
    "{{name}} genehmigt, aber die Suche nach Gesuchtem wurde nicht eingereiht: {{error}}",
  "status.requestDismissed": "Anfrage für {{name}} verworfen.",
  "status.requestUpdated": "Anfrage für {{name}} aktualisiert.",
  "status.requestCanceled": "Anfrage für {{name}} abgebrochen.",
  "title.requiredAudioLanguages": "Erforderliche Audiosprachen",
  "title.originalAudioLanguagePerTitle": "Originalsprache (pro Titel)",
  "title.requiredAudioLanguagesFacetInfo":
    "Diese Sprachen werden bei der Releaseauswahl und Importvalidierung für diesen Aspekt erzwungen.",
  "title.fixMatchHeading": "Metadatenübereinstimmung korrigieren",
  "title.fixMatchAction": "Übereinstimmung korrigieren",
  "title.fixMatchDescriptionMovie":
    "Repariere die TVDB-Zuordnung dieses Films. Lokaler Titel und Ordnerbenennung bleiben gleich.",
  "title.fixMatchDescriptionSeries":
    "Reparieren Sie die TVDB-Übereinstimmung für diesen Titel. Lokale Titel- und Ordnernamen bleiben gleich.",
  "title.fixMatchDialogTitle": "Übereinstimmung korrigieren",
  "title.fixMatchDialogDescription":
    "Reparieren Sie die TVDB-Übereinstimmung für {{name}}. Der lokale Titel und der Ordnername bleiben gleich. Serien und Anime werden Staffeln und Episoden intern neu aufbauen.",
  "title.fixMatchUnnamed": "diesen Titel",
  "title.fixMatchSearchPlaceholder": "Suchen Sie nach TVDB-Titeln",
  "title.fixMatchCurrentTvdbId": "Aktuelle TVDB-ID",
  "title.fixMatchCurrentTvdbNone": "keiner",
  "title.fixMatchSearching": "Metadaten werden durchsucht…",
  "title.fixMatchNoResults": "Keine Metadaten-Übereinstimmungen gefunden.",
  "title.fixMatchSelected": "Ausgewählt",
  "title.fixMatchChoose": "Wählen",
  "title.fixMatchApplying": "Übereinstimmung wird repariert…",
  "title.fixMatchApply": "Übereinstimmung anwenden",
  "title.fixMatchSearchFailed": "Metadaten konnten nicht durchsucht werden.",
  "title.fixMatchApplyFailed":
    "Titelübereinstimmung konnte nicht behoben werden.",
  "title.changeFolderHeading": "Ordner ändern",
  "title.changeFolderDescription":
    "Korrigieren Sie, welchen vorhandenen Ordner dieser Titel besitzt. Es werden keine Dateien verschoben.",
  "title.changeFolderAction": "Ordner ändern",
  "title.changeFolderDialogTitle": "Ordner ändern",
  "title.changeFolderDialogDescription":
    "Wählen Sie den Ordner, der zu {{name}} gehört. Scryer weist die Zuordnung neu zu und scannt den Ordner erneut; es werden keine Dateien verschoben.",
  "title.changeFolderLibrary": "Bibliothek",
  "title.changeFolderCurrentFolder": "Aktueller Ordner",
  "title.changeFolderCurrentFolderUnknown":
    "Wird angezeigt, sobald Sie einen Ordner auswählen",
  "title.changeFolderCurrentRoot": "Aktuelles Stammverzeichnis",
  "title.changeFolderCurrentRootUnknown": "Unbekannt",
  "title.changeFolderRootLabel": "Stammverzeichnis",
  "title.changeFolderRootScopeHelp":
    "Es können nur Ordner innerhalb der Stammverzeichnisse der Bibliothek dieses Titels ausgewählt werden.",
  "title.changeFolderNoRoots":
    "Die Bibliothek dieses Titels hat keine Stammverzeichnisse zum Durchsuchen.",
  "title.changeFolderBrowseLoading": "Ordner werden geladen…",
  "title.changeFolderBrowseEmpty": "Hier gibt es keine Unterordner.",
  "title.changeFolderBrowseFailed": "Ordner konnten nicht aufgelistet werden.",
  "title.changeFolderUp": "Eine Ebene höher",
  "title.changeFolderOpen": "Öffnen",
  "title.changeFolderSelectPrompt":
    "Wählen Sie einen Ordner aus, um die Änderung in der Vorschau zu sehen.",
  "title.changeFolderPreviewLoading": "Ausgewählter Ordner wird geprüft…",
  "title.changeFolderPreviewFailed":
    "Vorschau der Ordneränderung fehlgeschlagen.",
  "title.changeFolderSelectedFolder": "Ausgewählter Ordner",
  "title.changeFolderOwnershipUnowned": "Kein Titel besitzt diesen Ordner.",
  "title.changeFolderOwnershipThisTitle":
    "Dieser Titel besitzt diesen Ordner bereits.",
  "title.changeFolderOwnershipAnother": "{{name}} besitzt diesen Ordner.",
  "title.changeFolderNoOpHelp":
    "Es wird nichts übermittelt. Wählen Sie einen anderen Ordner oder schließen Sie diesen Dialog.",
  "title.changeFolderTrackedMediaCurrent":
    "Erfasste Medien im aktuellen Ordner: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Erfasste Medien im ausgewählten Ordner: {{count}}",
  "title.changeFolderNoFilesMoved":
    "Es werden keine Dateien verschoben. Nur die Ordnerzuordnung und die daraus abgeleiteten Medienverknüpfungen ändern sich.",
  "title.changeFolderConflictHeading":
    "Dieser Ordner gehört bereits zu einem anderen Titel",
  "title.changeFolderChooseResolution":
    "Wählen Sie „Ordner tauschen“ oder „Ordner übernehmen“, um fortzufahren.",
  "title.changeFolderSwapAction": "Ordner tauschen",
  "title.changeFolderSwapExplanation":
    "{{owner}} übernimmt den aktuellen Ordner dieses Titels und dieser Titel übernimmt {{folder}}. Beide Titel werden erneut gescannt.",
  "title.changeFolderTakeOverAction": "Ordner übernehmen",
  "title.changeFolderTakeOverExplanation":
    "Dieser Titel übernimmt {{folder}}. {{owner}} bleibt ohne Ordner zurück, gilt als nicht zugeordnet und muss unter „Ausstehende Importe“ repariert werden.",
  "title.changeFolderConfirm": "Ordner ändern",
  "title.changeFolderApplying": "Ordner wird geändert…",
  "title.changeFolderApplyFailed":
    "Die Ordnerzuordnung konnte nicht geändert werden.",
  "title.changeFolderOutcomeAssigned": "{{name}} besitzt jetzt {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "{{name}} und {{other}} haben ihre Ordner getauscht.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} besaß diesen Ordner bereits; nichts wurde geändert.",
  "title.changeFolderDetachedMedia":
    "{{count}} Medienverknüpfungen wurden gelöst.",
  "title.changeFolderScanSummary":
    "Scan: {{scanned}} gescannt • {{matched}} zugeordnet • {{imported}} importiert • {{unmatched}} ohne Zuordnung",
  "title.changeFolderDisplacedNote":
    "{{name}} hat {{folder}} verloren und ist jetzt nicht zugeordnet. Reparieren Sie den Titel unter „Ausstehende Importe“, wo er mit dem Grund „Ordnerzuordnung vom Benutzer geändert“ erscheint.",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Ordnerzuordnung vom Benutzer geändert",
  "pendingImports.folderOwnershipChangedHelp":
    "Dieser Ordner wurde einem anderen Titel zugewiesen, daher hat dieser Titel keinen Ordner mehr. Öffnen Sie den Titel und weisen Sie ihm über „Ordner ändern“ den richtigen Ordner zu, oder blenden Sie diesen Eintrag mit „Ignorieren“ aus.",
  "pendingImports.ownershipConflictHelp":
    "Dieser Titel ist {{folder}} zugewiesen. Verschiebe die Dateien dieses Ordners dorthin oder lösche den doppelten Ordner und scanne dann erneut.",
  "pendingImports.bindEpisodes": "Folgen zuordnen",
  "pendingImports.bindPreviewLoadFailed":
    "Vorschau der Zuordnung konnte nicht geladen werden",
  "pendingImports.bindFailed":
    "Ausstehender Import konnte nicht zugeordnet werden.",
  "pendingImports.selectAtLeastOneEpisode": "Wähle mindestens eine Folge.",
  "pendingImports.loadingEpisodeBindings":
    "Folgenzuordnungen werden geladen...",
  "pendingImports.parsedHints": "Erkannte Hinweise:",
  "pendingImports.parsedHintSeason": "Staffel {{season}}",
  "pendingImports.parsedHintEpisodes": "• Folgen {{episodes}}",
  "pendingImports.parsedHintAbsolute": "• absolut {{absolute}}",
  "pendingImports.useSuggested": "Vorschlag verwenden",
  "pendingImports.specials": "Specials",
  "pendingImports.seasonNumber": "Staffel {{number}}",
  "pendingImports.selectSeason": "Staffel auswählen",
  "pendingImports.bindSelectedEpisodes": "Ausgewählte Folgen zuordnen",
  "pendingImports.episodeNumberLabel": "Folge {{number}}",
  "pendingImports.title": "Ausstehende Importe",
  "pendingImports.description":
    "Lösen Sie nicht übereinstimmende Elemente auf der Festplatte für {{facet}} auf, indem Sie die richtige Metadatenübereinstimmung auswählen.",
  "pendingImports.unresolvedCountOne": "1 ungeklärt",
  "pendingImports.unresolvedCountOther": "{{count}} ungeklärt",
  "pendingImports.loading": "Ausstehende Importe werden geladen…",
  "pendingImports.loadFailed":
    "Ausstehende Importe konnten nicht geladen werden.",
  "pendingImports.empty": "Für diese Facette sind keine Importe ausstehend.",
  "pendingImports.path": "Pfad",
  "pendingImports.searchPlaceholder": "Suchen Sie nach Metadatentiteln",
  "pendingImports.searchYearLabel": "Jahr",
  "pendingImports.searchYearPlaceholder": "Jahr",
  "pendingImports.searchYearClear": "Jahr löschen",
  "pendingImports.searchYearHint":
    "Das Jahr stammt aus dem Scan. Lösche es, um die Suche zu erweitern, wenn das Jahr im Dateinamen falsch ist.",
  "pendingImports.searching": "Metadaten werden durchsucht…",
  "pendingImports.searchFailed": "Metadaten konnten nicht durchsucht werden.",
  "pendingImports.searchRequestFailed":
    "Metadatensuche fehlgeschlagen: {{error}}",
  "pendingImports.noSearchResults":
    "Keine Metadaten-Übereinstimmungen gefunden.",
  "pendingImports.searchAction": "Suchen und abgleichen",
  "pendingImports.match": "Zuordnen",
  "pendingImports.alreadyInLibrary": "Bereits in dieser Bibliothek",
  "pendingImports.attachToExistingTitle": "Vorhandenem Titel zuordnen",
  "pendingImports.attachSuccess": "Ausstehenden Import {{name}} zugeordnet.",
  "pendingImports.ignoredSection": "Ignorierte Importe",
  "pendingImports.ignore": "Ignorieren",
  "pendingImports.ignoreConfirmTitle": "Import ignorieren?",
  "pendingImports.selectItem": "{{name}} auswählen",
  "pendingImports.selectAll": "Alle Importe auswählen",
  "pendingImports.bulkIgnoreConfirmTitle": "Ausgewählte Importe ignorieren?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "{{count}} ausgewählte Importe zu „Ignorierte Importe“ verschieben?",
  "pendingImports.bulkIgnoreResult":
    "{{ignored}} Importe ignoriert; {{failed}} fehlgeschlagen.",
  "pendingImports.ignoreSuccess": "Import für {{name}} ignoriert.",
  "pendingImports.ignoreFailed":
    "Ausstehender Import konnte nicht ignoriert werden.",
  "pendingImports.resolveSuccess": "Ausstehender Import für {{name}} behoben.",
  "pendingImports.resolveFailed":
    "Ausstehender Import konnte nicht aufgelöst werden.",
  "pendingImports.prev": "Vorherige",
  "pendingImports.next": "Nächste",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Bibliothek:",
  "pendingImports.knownTitle": "Bekannter Titel:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "Titelordner muss wiederhergestellt werden",
  "pendingImports.invalidOwnershipHelp":
    "Dieser Titel beansprucht fälschlicherweise einen Bibliotheks-Stammordner oder dessen übergeordneten Ordner. Prüfe die Wiederherstellung des Titelordners unter Aktivität. Die Originaldateien bleiben erhalten; verschiebe keine Dateien in den erfassten Stammordner.",
  "pendingImports.reason.title_already_owns_another_folder":
    "Titel besitzt bereits einen anderen Ordner",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "Die Metadatensuche konnte die externe ID dieses Ordners nicht auflösen; der nächste Scan versucht es erneut",
  "tvdb.searchResults": "TVDB-Suchergebnisse",
  "tvdb.searchPrompt": "TVDB durchsuchen – gib oben einen Titel ein.",
  "tvdb.searchByTvdb": "TVDB durchsuchen",
  "nzb.searchResultsFor": "NZB-Ergebnisse für {{name}}",
  "nzb.audioLanguagePreferred": "Bevorzugte Sprache",
  "nzb.audioLanguagePreferredRank": "Bevorzugte Sprache #{{rank}}",
  "nzb.audioLanguageNotPreferred": "Keine bevorzugte Sprache",
  "nzb.audioLanguageOptionalHits": "+{{count}} optional",
  "nzb.audioLanguageHint":
    "Wie dieses Release bei den Audiosprach-Präferenzen abschneidet",
  "nzb.noResultsYet": "Noch keine Release-Treffer.",
  "nzb.currentFile": "Aktuelle Datei",
  "nzb.searchFailed": "Release-Suche fehlgeschlagen.",
  "nzb.queue": "Warteschlange",
  "nzb.movieAvailabilityWarning": "Die automatische Suche wartet: {{reason}}",
  "nzb.queueAdditionalFile": "Als zusätzliche Datei",
  "nzb.noConsideredResults":
    "Keine Releases haben das Qualitätsprofil bestanden.",
  "nzb.showScoringLog": "Scoring-Log anzeigen",
  "nzb.hideScoringLog": "Scoring-Log ausblenden",
  "nzb.score": "Punktzahl",
  "nzb.recommended": "Empfohlen",
  "nzb.size": "Größe",
  "nzb.scoringLog": "Scoring-Log",
  "nzb.total": "Gesamt",
  "media.posterAlt": "{{name}} Poster",
  "activity.filterBarLabel": "Filter für Download-Aktivität",
  "activity.import": "Import",
  "activity.activity": "Aktivität",
  "media.posterCountdown.leavingToday": "Wird heute entfernt",
  "media.posterCountdown.leavingTomorrow": "Wird morgen entfernt",
  "media.posterCountdown.leavingInDays": "Wird in {{count}} Tagen entfernt",
  "media.posterCountdown.leavingInDays.one": "Wird in {{count}} Tag entfernt",
  "activity.history": "Verlauf",
  "activity.importFilter.pending": "Ausstehend",
  "activity.importFilter.blocked": "Blockiert",
  "activity.importFilter.failed": "Fehlgeschlagen",
  "activity.activityFilter.downloading": "Lädt herunter",
  "activity.activityFilter.queued": "In Warteschlange",
  "activity.activityFilter.paused": "Pausiert",
  "activity.activityFilter.postProcessing": "Nachbearbeitung",
  "activity.activityFilter.seeding": "Seeding",
  "activity.activityFilter.warning": "Warnung",
  "activity.historyFilter.all": "Alle",
  "activity.scryerSubmitted": "Von Scryer gesendet",
  "activity.selectAllImportItems": "Alle Importelemente auswählen",
  "activity.selectImportItem": "Importelement auswählen",
  "activity.selectedImportCount": "{{count}} ausgewählt",
  "activity.importEmpty": "Keine Importelemente.",
  "activity.activityEmpty": "Keine aktiven Downloads.",
  "activity.queueStale":
    "Die Warteschlangendaten sind veraltet; die letzte erfolgreiche Aktualisierung wird angezeigt.",
  "queue.title": "Titel",
  "queue.client": "Client",
  "queue.status": "Status",
  "queue.source": "Quelle",
  "queue.progress": "Fortschritt",
  "queue.size": "Größe",
  "queue.state.queued": "In Warteschlange",
  "queue.state.downloading": "Wird heruntergeladen",
  "queue.state.verifying": "Wird verifiziert",
  "queue.state.repairing": "Wird repariert",
  "queue.state.extracting": "Wird entpackt",
  "queue.state.postProcessing": "Nachbearbeitung",
  "queue.state.paused": "Pausiert",
  "queue.state.completed": "Abgeschlossen",
  "queue.state.importedSeeding": "Importiert · Seeding",
  "queue.state.importing": "Wird importiert",
  "queue.state.importPending": "Import ausstehend",
  "queue.state.waitingForDiskSpace": "Wartet auf Speicherplatz",
  "activity.refreshTimedOut": "Zeitüberschreitung bei der Aktualisierung",
  "activity.refreshBehind":
    "Die Aktualisierung der Warteschlange hat den neuesten Stand nicht erreicht. Versuche es erneut.",
  "activity.retry": "Erneut versuchen",
  "activity.loadMore": "Mehr laden",
  "activity.staleData":
    "Das letzte erfolgreiche Ergebnis wird angezeigt. Aktualisierung fehlgeschlagen.",
  "activity.countUnknown":
    "Die Zahl der Importe, die Aufmerksamkeit brauchen, ist noch nicht verfügbar",
  "activity.runningJobs": "Lang laufende Aufträge: {{count}}",
  "activity.countStale":
    "Die Zahl der Importe, die Aufmerksamkeit brauchen, ist möglicherweise veraltet",
  "queue.state.importBlocked": "Import blockiert",
  "queue.state.warning": "Warnung",
  "queue.state.failed": "Fehlgeschlagen",
  "queue.state.ignored": "Ignoriert",
  "queue.state.unknown": "Unbekannt",
  "queue.manualImport": "Manueller Import",
  "queue.manualImporting": "Wird zur Warteschlange hinzugefügt…",
  "queue.transfer.copying": "Wird kopiert",
  "queue.transfer.extracting": "Wird entpackt",
  "queue.transfer.finalizing": "Wird abgeschlossen",
  "queue.manualImportQueued": "Manueller Import eingereiht.",
  "queue.manualImportFailed": "Manueller Import fehlgeschlagen.",
  "queue.manualImportMultipleEpisodes": "Mehrere Episoden in dieser Datei",
  "queue.manualImportMultipleEpisodesLabel":
    "Dieser Datei mehrere Episoden zuweisen",
  "queue.manualImportApplySuggestions": "Vorschläge auf alle anwenden",
  "queue.manualImportApplySuggestionsSelected":
    "Vorschläge auf Auswahl anwenden",
  "queue.manualImportSelectAll": "Alle auswählen",
  "queue.manualImportSelectNone": "Keine auswählen",
  "queue.manualImportSelectInvert": "Auswahl umkehren",
  "queue.manualImportSelectMatching": "Passende auswählen",
  "queue.manualImportSelectMatchingLabel": "Dateiname enthält…",
  "queue.manualImportSelectedCount": "{{count}} ausgewählt",
  "queue.manualImportSkipSelected": "Auswahl überspringen",
  "queue.manualImportAssignSelected": "Ziel für Auswahl festlegen…",
  "queue.manualImportVerdict.UPGRADE": "Upgrade",
  "queue.manualImportVerdict.EQUAL": "Gleiche Qualität",
  "queue.manualImportVerdict.DOWNGRADE": "Downgrade",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Neue Datei",
  "queue.manualImportVerdictEstimated": "geschätzt",
  "queue.removeFailed": "Entfernen fehlgeschlagen",
  "queue.manualImportTooltip":
    "Manueller Import ist für Warteschlangenelemente verfügbar, die Aufmerksamkeit erfordern.",
  "queue.releaseTitle": "Veröffentlichung",
  "queue.blockReason": "Sperrgrund",
  "queue.blockReasonFallbackUnassigned":
    "Der automatische Import konnte keinen Bibliothekstitel erkennen. Weisen Sie einen Titel zu, um fortzufahren.",
  "queue.blockReasonFallbackEpisodic":
    "Der automatische Import konnte Staffel und Episode nicht eindeutig zuordnen. Öffnen Sie den manuellen Import und weisen Sie die richtige Staffel und Episode zu.",
  "queue.blockReasonFallbackReview":
    "Der automatische Import muss geprüft werden. Öffnen Sie den manuellen Import und bestätigen Sie die Dateizuordnung, um fortzufahren.",
  "queue.seeding.stateSeeding": "Seeding",
  "queue.seeding.stateGoalMet": "Seeding-Ziel erreicht",
  "queue.seeding.stateHeldPrivate": "Seeding · privat",
  "queue.seeding.stateNeverRemove": "Seeding dauerhaft",
  "queue.seeding.ratio": "Ratio {{value}}",
  "queue.seeding.seedTime": "Geseedet {{value}}",
  "queue.seeding.private": "Privater Tracker",
  "queue.seeding.privateTooltip":
    "Privater Tracker. Scryer entfernt diesen Torrent nie von selbst aus dem Client, es sei denn, ein Ziel des Seeding-Profils ist erreicht.",
  "queue.errorCode": "Fehlercode",
  "queue.showDetails": "Details anzeigen",
  "queue.hideDetails": "Details ausblenden",
  "queue.assignTitle": "Titel zuweisen",
  "queue.reassignTitle": "Titel ändern",
  "queue.assignTitleTitle": "Download-Titel zuweisen",
  "queue.assignTitleDescription":
    "Wählen Sie den Bibliothekstitel aus, zu dem dieser blockierte Download gehört. Scryer wird den Import nach der Zuweisung erneut überprüfen.",
  "queue.assignTitlePlaceholder": "Titel suchen…",
  "queue.assignTitleResults": "Passende Titel",
  "queue.assignTitleEmpty": "Keine passenden Titel gefunden.",
  "queue.assignTitleSearchHint": "Gib einen Titelnamen ein, um zu suchen…",
  "queue.assignTitleQueued": "Titel vergeben. Der Import wird neu bewertet.",
  "queue.assignTitleFailed": "Titel konnte nicht zugewiesen werden.",
  "queue.assignTitleBeforeImport":
    "Weisen Sie einen Titel zu, bevor Sie den manuellen Import starten.",
  "queue.ignore": "Ignorieren",
  "queue.dismissImportWarning": "Warnung verwerfen — weiter seeden",
  "queue.resumeImportTracking": "Importverfolgung fortsetzen",
  "queue.state.importDismissed": "Importwarnung verworfen",
  "activity.importFilter.dismissed": "Verworfene Warnungen",
  "queue.importTrackingFailed":
    "Die Importverfolgung konnte nicht geändert werden.",
  "queue.importDismissedSuccess":
    "Warnung verworfen. Eintrag im Download-Client, Seeding und Dateien blieben unverändert. Du findest ihn unter „Verworfene Warnungen“, um die Verfolgung fortzusetzen.",
  "queue.importTrackingResumed":
    "Importverfolgung fortgesetzt. Die normalen Importprüfungen gelten weiterhin.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Nur ein blockierter Import kann verworfen und nur ein verworfener Import fortgesetzt werden. Aktualisiere die Warteschlange und versuche es erneut.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Dieser Download hat keinen bestätigten Grab-Verlauf in Scryer. Er wurde weder gesperrt noch gelöscht, und es wurde keine Ersatzsuche angefordert.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Dieses Client-Element gehört jetzt zu einem anderen Download. Aktualisiere die Warteschlange und versuche es erneut.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Dieser Download wurde bereits importiert, ist fehlgeschlagen oder wurde ignoriert, daher kann sich seine Warnung nicht mehr ändern.",
  "queue.ignoreSuccess": "Download ignoriert.",
  "queue.ignoreFailed": "Download konnte nicht ignoriert werden.",
  "queue.releaseHeldSources": "Zurückgehaltene Quellen freigeben",
  "queue.releaseHeldSourcesConfirmTitle": "Zurückgehaltene Quellen freigeben?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} in {{client}} wurde importiert, die Quellen werden aber weiterhin zurückgehalten. Beim Freigeben wird die Sperre für jeden Import dieses Downloads aufgehoben. Temporäre Entpackordner werden nur gelöscht, wenn jedes Video darin importiert wurde und nichts anderes sie verwendet.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} entfernt abgeschlossene Downloads. Sobald Scryer den Import bestätigt, werden dieser Download und seine Dateien aus dem Download-Client entfernt.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} behält abgeschlossene Downloads, daher bleibt dieser Download im Download-Client.",
  "queue.releaseHeldSourcesSuccess": "Zurückgehaltene Quellen freigegeben.",
  "queue.releaseHeldSourcesFailed":
    "Zurückgehaltene Quellen konnten nicht freigegeben werden.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "Die Quellen werden für Untertitel zurückgehalten, die noch Aufmerksamkeit brauchen. Beim Freigeben wird nicht länger gewartet und die Warnung entfernt.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "Die Quellen werden zurückgehalten, weil das Entfernen der durch diesen Import ersetzten Dateien nicht abgeschlossen wurde.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "Das Entpacken der Archive ist für diesen Download fehlgeschlagen, und die nicht entpackten Archive wurden nie importiert. Die Freigabe markiert den Download nur dann als importiert, sodass der Download-Client ihn entfernen kann, wenn nachgewiesen ist, dass jede erwartete Datei importiert wurde; alles, was nie importiert wurde, wird mit ihm entfernt.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer hat keinen Eintrag, warum diese Quellen zurückgehalten werden. Die Freigabe markiert den Download nur dann als importiert, sodass der Download-Client ihn entfernen kann, wenn nachgewiesen ist, dass jede erwartete Datei importiert wurde; alles darin, was nie importiert wurde, wird mit ihm entfernt.",
  "queue.releaseHeldSourcesTitles": "Diese Freigabe umfasst: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} entfernt abgeschlossene Downloads, sobald ihre Seeding-Anforderungen erfüllt sind. Sobald Scryer den Import bestätigt, werden dieser Download und seine Dateien nach dem Seeding entfernt.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer konnte nicht ermitteln, was {{client}} nach der Freigabe mit diesem Download macht.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Zurückgehaltene Quellen freigegeben. Der Download ist nicht vollständig importiert, daher wurde er erneut zum Import gegeben und nichts entfernt.",
  "queue.releaseHeldSourcesNotSettled":
    "Zurückgehaltene Quellen freigegeben, aber der Download konnte nicht aktualisiert werden. Zum Abschließen erneut freigeben.",
  "queue.releaseHeldSourcesUnproven":
    "Zurückgehaltene Quellen freigegeben, aber nichts belegt, dass jede Datei des Downloads importiert wurde. Er wurde daher nicht als importiert markiert, und nichts wurde bereinigt. Den Rest importieren oder den Download selbst entfernen.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Zurückgehaltene Quellen freigegeben, aber der Download wurde nicht abgeschlossen und nichts wurde bereinigt.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Einige temporäre Entpackordner wurden behalten: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "Besitz konnte nicht bestätigt werden",
  "queue.releaseHeldSourcesPreservedUnsafe":
    "unerwarteter oder unlesbarer Inhalt",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "enthält ein nie importiertes Video",
  "queue.releaseHeldSourcesPreservedInUse":
    "wird noch von einem anderen Import benötigt",
  "queue.releaseHeldSourcesPreservedUnverified":
    "importierte Dateien konnten nicht bestätigt werden",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "Entfernen fehlgeschlagen",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "der Download wurde nicht als importiert bestätigt",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "nicht jeder Ordner konnte geprüft werden",
  "queue.markFailedSearchAgain": "Sperren, Daten löschen und erneut suchen",
  "queue.markFailedOnly": "Sperren und Daten löschen",
  "queue.markFailedSearchSuccess":
    "Sperren und Datenentfernung angefordert; erneute Beschaffung aktiviert.",
  "queue.markFailedOnlySuccess":
    "Sperren und Datenentfernung ohne erneute Beschaffung angefordert.",
  "queue.markFailedFailed":
    "Download konnte nicht als fehlgeschlagen markiert werden.",
  "queue.bulkIgnoreSuccess": "{{count}} Downloads ignoriert.",
  "queue.bulkIgnorePartial":
    "{{count}} Downloads ignoriert; {{failed}} fehlgeschlagen.",
  "queue.bulkIgnoreFailed":
    "Ausgewählte Downloads konnten nicht ignoriert werden.",
  "queue.pause": "Pausieren",
  "queue.pauseSuccess": "Download pausiert.",
  "queue.pauseFailed": "Download konnte nicht pausiert werden.",
  "queue.resume": "Fortsetzen",
  "queue.resumeSuccess": "Download fortgesetzt.",
  "queue.passwordRetryAccepted":
    "Passwort aktualisiert und erneuter Versuch angenommen.",
  "queue.passwordRetryRefused":
    "Der Download-Client hat den erneuten Versuch abgelehnt. Der Download wurde behalten.",
  "queue.passwordRetryUncertain":
    "Das Ergebnis des erneuten Versuchs ist ungewiss. Der Download wird bis zum Abgleich behalten; ein weiterer Versuch wurde nicht gesendet.",
  "queue.passwordRetryFailed":
    "Der erneute Versuch mit Passwort konnte nicht gestartet werden. Aktualisiere den Auftrag, um seinen aktuellen Zustand zu prüfen.",
  "queue.resumeFailed": "Download konnte nicht fortgesetzt werden.",
  "queue.deleting": "Wird gelöscht…",
  "queue.deleteQueued": "Entfernung aus dem Downloader eingereiht.",
  "queue.deleteFailed":
    "Download konnte nicht aus dem Downloader entfernt werden.",
  "queue.removeFromDownloader": "Aus dem Downloader entfernen",
  "queue.deleteConfirmTitle": "Aus dem Downloader entfernen",
  "queue.deleteConfirmDescription":
    "Diesen Download aus dem Downloader entfernen? Er wird ignoriert, sobald der Downloader die Entfernung bestätigt.",
  "queue.bulkDeleteQueued":
    "Entfernen aus dem Downloader für {{count}} Downloads eingereiht.",
  "queue.bulkDeletePartial":
    "Entfernen für {{count}} Downloads eingereiht; {{failed}} fehlgeschlagen.",
  "queue.bulkDeleteFailed":
    "Ausgewählte Downloads konnten nicht gelöscht werden.",
  "queue.bulkDeleteConfirmTitle": "Ausgewählte aus dem Downloader entfernen",
  "queue.bulkDeleteConfirmDescription":
    "{{count}} ausgewählte Downloads aus dem Downloader entfernen? Nach erfolgreichem Entfernen werden sie ignoriert.",
  "queue.manualUnavailableForResult":
    "Manuelles Queueing ist für dieses Ergebnis nicht verfügbar.",
  "queue.belowMinimumSeeders":
    "Zu wenige Seeder für das Minimum dieses Indexers.",
  "importHistory.retry": "Import erneut versuchen",
  "importHistory.retryHelp":
    "Prüft bereits heruntergeladene Dateien erneut anhand der aktuellen Zuordnung und des aktuellen Qualitätsprofils. Startet keinen neuen Download.",
  "importHistory.retryWithPassword": "Import mit Passwort erneut versuchen",
  "importHistory.passwordRequired": "Passwort erforderlich",
  "importHistory.passwordPlaceholder": "Archiv-Passwort",
  "importHistory.showPassword": "Passwort anzeigen",
  "importHistory.hidePassword": "Passwort ausblenden",
  "importHistory.retrySuccess": "Import-Wiederholung gestartet",
  "system.title": "Systemgesundheit",
  "system.diagnosticsBundle.download": "Diagnosepaket herunterladen",
  "system.diagnosticsBundle.preparing": "Diagnose wird vorbereitet…",
  "system.diagnosticsBundle.helper":
    "Protokolle, Metriken und eine Einstellungsübersicht in einer Datei für den Maintainer. Das Paket wird nach bestem Bemühen bereinigt und kann sicher in einem Discord-Ticket geteilt werden; in GitHub-Issues oder öffentlichen Discord-Kanälen wird das Teilen jedoch nicht empfohlen.",
  "system.diagnosticsBundle.failed":
    "Das Diagnosepaket konnte nicht heruntergeladen werden.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Melde dich erneut an, um die Diagnose herunterzuladen.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Zum Herunterladen der Diagnose ist die Berechtigung für Systemeinstellungen erforderlich.",
  "system.diagnosticsBundle.refusal.failed":
    "Das Diagnosepaket konnte nicht erstellt werden. Details stehen im Serverprotokoll.",
  "system.jobsTitle": "Jobs",
  "system.auditTitle": "Audit",
  "system.auditLoaded": "Auditprotokoll geladen.",
  "system.auditEmpty": "Keine Audit-Ereignisse gefunden.",
  "system.auditTarget": "Ziel",
  "system.auditStream": "Stream",
  "system.loaded": "Systemstatus geladen.",
  "system.notReady": "Dienst nicht bereit.",
  "system.serviceReady": "Dienst bereit",
  "system.monitoredTitlesLabel": "Überwachte Titel",
  "system.dbPathLabel": "Datenbankpfad",
  "system.totalTitlesLabel": "Titel gesamt",
  "system.usersLabel": "Benutzer",
  "system.facetLabel": "Typen",
  "system.recentEventSample": "Aktuelle Ereignisstichprobe",
  "system.sourcesTitle": "Datenquellen",
  "system.sourcesSupport":
    "Wenn diese Dienste deine Bibliothek unterstützen, erwäge bitte, sie mit einer Spende zu unterstützen.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Bekannte Benutzer",
  "settings.user": "Benutzer",
  "settings.createUser": "Benutzer erstellen",
  "settings.username": "Benutzername",
  "settings.password": "Passwort",
  "settings.passwordMinLengthError":
    "Das Passwort muss mindestens {{min}} Zeichen lang sein.",
  "settings.permissions": "Berechtigungen",
  "settings.noUsers": "Keine Benutzer geladen.",
  "settings.temporaryPassword": "Temporäres Passwort",
  "settings.resetPassword": "Passwort zurücksetzen",
  "settings.setTemporaryPassword": "Temporäres Passwort festlegen",
  "settings.temporaryPasswordHelp":
    "Der Benutzer muss dieses Passwort nach der lokalen Anmeldung ersetzen. Übermittle es über einen sicheren separaten Kanal.",
  "settings.passwordChangeRequired": "Passwortänderung erforderlich",
  "settings.temporaryPasswordResetTitle": "Temporäres Passwort festlegen?",
  "settings.temporaryPasswordResetDescription":
    "Dadurch werden die aktiven Sitzungen von {{name}} widerrufen, und nach der lokalen Anmeldung muss ein neues Passwort gewählt werden.",
  "settings.apiKey": "API-Schlüssel",
  "settings.existingIndexers": "Vorhandene Indexer",
  "settings.indexerProvider": "Anbieter",
  "settings.indexerInteractiveSearch": "Interaktiv",
  "settings.indexerAutoSearch": "Auto",
  "settings.indexerStatus": "Status",
  "settings.indexerDisabledUntil": "Zurückstellung {{time}}",
  "settings.indexerCoolingDownUntil": "Pausiert · Fortsetzung {{time}}",
  "settings.indexerCoolingDownHelp":
    "Der Indexer hat Scryer gebeten, langsamer zu werden. Die Suche wird automatisch fortgesetzt.",
  "settings.indexerLastError": "Fehler {{time}}",
  "settings.indexerLastSearched": "Gesucht {{time}}",
  "settings.indexerNoActivity": "Keine Aktivität",
  "settings.indexerSyncNow": "Jetzt synchronisieren",
  "settings.indexerUpdate": "Indexer aktualisieren",
  "settings.indexerCreate": "Indexer erstellen",
  "settings.indexerCreateNew": "Indexer verbinden",
  "settings.indexerManagedParentHint":
    "Übergeordnete Prowlarr-Konfigurationen dienen nur der Verwaltung. Suchmodi stammen von den synchronisierten untergeordneten Indexern.",
  "settings.indexerConfirmDiscardTitle":
    "Aktuelle Indexer-Änderungen verwerfen?",
  "settings.indexerConfirmDiscardDescription":
    "Deine aktuellen Indexer-Änderungen gehen verloren.",
  "settings.indexerFilterPlaceholder": "Nach Anbietertyp filtern",
  "settings.noIndexersFound": "Keine Indexer gefunden.",
  "settings.indexerConfig": "Plugin-Konfiguration",
  "settings.indexerDynamicFieldsLoading":
    "Felder für diese Auswahl werden geladen…",
  "settings.indexerDynamicFieldsError":
    "Die Felder für diese Auswahl konnten nicht geladen werden: {{error}}",
  "settings.indexerLoginChallengeLoading": "Anmeldebild wird geladen…",
  "settings.indexerLoginChallengeImageAlt": "Anmeldebild",
  "settings.indexerLoginChallengeError":
    "Das Anmeldebild konnte nicht geladen werden: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Neues Bild",
  "settings.indexerLoginChallengeRefusal.malformed":
    "Das Anmeldebild des Plugins konnte nicht gelesen werden.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Dieser Indexer verlangt eine Art von Anmeldeprüfung, die Scryer nicht anzeigen kann.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "Das Anmeldebild hat ein Format, das Scryer nicht anzeigt.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "Das Anmeldebild ist zu groß zum Anzeigen.",
  "settings.advancedConfig": "Erweitert",
  "settings.managedIndexerBadge": "Verwaltet",
  "settings.managedByIndexer": "Verwaltet von {{name}}",
  "settings.managedByParent": "Vom übergeordneten Element verwaltet",
  "settings.managesIndexerCount": "Verwaltet {{count}} Indexer",
  "settings.managedIndexerReadOnly":
    "Verwaltete Indexer werden durch die Synchronisierung ihres übergeordneten Elements gesteuert und können nicht direkt bearbeitet werden.",
  "settings.indexerRateLimits": "Ratenlimits",
  "settings.indexerDownloadClient": "Download-Client",
  "settings.indexerDownloadClientLabel": "Download-Client für {{name}}",
  "settings.indexerDownloadClientAutomatic": "Automatisch",
  "settings.indexerDownloadClientLoading": "Download-Clients werden geladen…",
  "settings.indexerDownloadClientLoadRetry":
    "Laden der Download-Clients erneut versuchen",
  "settings.indexerDownloadClientCatalogStale":
    "Die Download-Client-Optionen sind möglicherweise veraltet.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Wähle „Automatisch“ oder einen mit diesem Indexer kompatiblen Download-Client.",
  "settings.indexerDownloadClientNotApplicable": "Nicht zutreffend",
  "settings.indexerDownloadClientDisabled": "Deaktiviert",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} ist deaktiviert. Grabs schlagen fehl, bis er aktiviert ist.",
  "settings.indexerDownloadClientChooseAutomatic": "„Automatisch“ wählen",
  "settings.indexerDownloadClientInvalidOption": "Ungültig: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "Der zugeordnete Download-Client fehlt. Wähle einen gültigen Client oder „Automatisch“.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "Der zugeordnete Download-Client ist mit diesem Indexer nicht kompatibel.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "Der zugeordnete Download-Client ist nicht verfügbar. Wähle einen gültigen Client oder „Automatisch“.",
  "settings.downloadClientDeleteConfirmDescription":
    "{{name}} löschen? Alle ihm zugeordneten Indexer fallen auf „Automatisch“ zurück.",
  "settings.mfa": "MFA",
  "settings.passkey": "Passkey",
  "settings.setUp": "Einrichten",
  "settings.notSetUp": "Nicht eingerichtet",
  "settings.resetMfa": "Authentifizierungsfaktoren zurücksetzen",
  "settings.resetMfaConfirm":
    "Authentifizierungsfaktoren für {{name}} zurücksetzen? Alle aktiven Sitzungen und registrierten Authentifizierungsfaktoren werden widerrufen. Die primären Zugangsdaten werden erneut benötigt. Wenn die Anmelderichtlinie MFA verlangt, muss ein neuer Passkey oder Authenticator eingerichtet werden; andernfalls gelingt die nächste Passwortanmeldung ohne Einrichtung.",
  "settings.loginEnabled": "Anmeldung aktiviert",
  "settings.loginDisabled": "Anmeldung deaktiviert",
  "settings.accountOrigin.scryer": "Scryer-Konto",
  "settings.accountOrigin.mediaServerLogin":
    "Durch {{provider}}-Anmeldung erstellt",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Durch Medienserver-Anmeldung erstellt",
  "settings.linkedMediaServer": "Mit {{provider}} verknüpft",
  "settings.enableLogin": "Anmeldung aktivieren",
  "settings.disableLogin": "Anmeldung deaktivieren",
  "settings.disableLoginConfirm":
    "Anmeldung für {{name}} deaktivieren? Zugangsdaten und Faktoren bleiben erhalten, bestehende Sitzungen werden jedoch widerrufen.",
  "settings.rules": "Benutzerdefinierte Regeln",
  "settings.noRulesFound": "Keine benutzerdefinierten Regeln konfiguriert.",
  "settings.trashPacksTitle": "TRaSH-Guides-Locale-Pakete",
  "settings.trashPacksHelp":
    "Reine Bewertungspakete aus den TRaSH Guides. Wählen Sie ein Paket aus, um seine vordefinierte Locale-Richtlinie anzuwenden.",
  "settings.trashPackFrenchConflict":
    "„{{name}}“ ist bereits aktiviert. Zuerst deaktivieren, bevor ein anderes Französisch-Paket aktiviert wird.",
  "settings.ruleCreate": "Regel erstellen",
  "settings.ruleCreateNew": "Neue Regel erstellen",
  "settings.ruleCopyAsCustom": "Als eigene Regel kopieren",
  "settings.ruleUpdate": "Regel aktualisieren",
  "settings.ruleApplyTemplate": "Vorlage anwenden",
  "settings.ruleConfirmDiscardTitle": "Aktuelle Regeländerungen verwerfen?",
  "settings.ruleConfirmDiscardDescription":
    "Deine aktuellen Regeländerungen gehen verloren.",
  "settings.ruleDescription": "Beschreibung",
  "settings.ruleRegoSource": "Rego-Quellcode",
  "settings.ruleAppliedFacets": "Angewandte Typen",
  "settings.ruleAppliedFacetsHelp":
    "Leer lassen, um auf alle Medientypen anzuwenden.",
  "settings.ruleValidating": "Wird validiert…",
  "settings.ruleValid": "Regel ist gültig.",
  "settings.ruleValidationRequired":
    "Name und Rego-Quellcode sind erforderlich.",
  "settings.ruleLibrary": "Regelbibliothek",
  "settings.ruleLibraryDescription":
    "Vorgefertigte Regeln, die du mit einem Klick hinzufügen kannst. Wähle eine Vorlage, um den Editor zu befüllen.",
  "settings.ruleLibraryAll": "Alle",
  "settings.scoringNavRules": "Regeln",
  "settings.scoringNavCommunity": "Community",
  "settings.communityRulePacks": "Verfügbare Regelpakete",
  "settings.communityRulePacksAllInstalled":
    "Alle Community-Regelpakete sind bereits installiert.",
  "settings.rulePackAuthor": "Autor",
  "settings.rulePackInstall": "Installieren",
  "settings.rulePackInstalling": "Wird installiert…",
  "settings.rulePackTagFilter": "Tag-Filter",
  "settings.rulePackTagFilterAll": "Alle Titel",
  "settings.ruleLibraryCommunityEmpty":
    "Keine Community-Regelpakete verfügbar. Aktualisieren Sie die Plugin-Registrierung, um nach neuen Paketen zu suchen.",
  "settings.arrImportAction": "Aus Arr importieren",
  "settings.ruleAiPrompt": "KI-Prompt",
  "settings.ruleAiPromptTitle": "Regel mit KI erstellen",
  "settings.ruleAiPromptDescription":
    "Beschreibe das gewünschte Ergebnis und kopiere den Prompt dann in einen KI-Assistenten.",
  "settings.ruleAiPromptOutcome": "Gewünschtes Ergebnis",
  "settings.ruleAiPromptOutcomePlaceholder":
    "Zum Beispiel: Gib Releases mit japanischem Audio 100 Punkte.",
  "settings.ruleAiPromptCopy": "Prompt kopieren",
  "settings.ruleAiPromptCopied": "Kopiert",
  "settings.arrImportTitle": "Arr-Custom-Formats importieren",
  "settings.arrImportSource": "Quellanwendung",
  "settings.arrImportJson": "Custom-Format-JSON",
  "settings.arrImportJsonPlaceholder":
    "Füge ein Custom Format oder ein Array von Custom Formats ein.",
  "settings.arrImportReviewAction": "Formate prüfen",
  "settings.arrImportReview":
    "{{count}} Custom Format(s) bereit zur Übersetzung",
  "settings.arrImportNoFormats":
    "In diesem JSON wurden keine gültigen Custom Formats gefunden.",
  "settings.arrImportInvalidJson":
    "Füge gültiges, aus Sonarr oder Radarr exportiertes JSON ein.",
  "settings.arrImportRefusalTooLarge":
    "Füge höchstens {{maxBytes}} Byte JSON ein.",
  "settings.arrImportRefusalEmpty": "Füge mindestens ein Custom Format ein.",
  "settings.arrImportRefusalTooMany":
    "Füge höchstens {{maxFormats}} Custom Formats auf einmal ein.",
  "settings.arrImportReviewFailed":
    "Diese Custom Formats konnten nicht geprüft werden.",
  "settings.arrImportScore": "Punktzahl",
  "settings.arrImportScoreRequired":
    "Gib vor der Übersetzung eine ganzzahlige Punktzahl für {{name}} ein.",
  "settings.arrImportSuggestedScore": "Vorgeschlagene Punktzahl: {{score}}.",
  "settings.arrImportUseSuggestion": "Vorschlag übernehmen",
  "settings.arrImportScoreReasonExported":
    "Verwendet die im Export enthaltene Punktzahl.",
  "settings.arrImportScoreReasonDefault":
    "Verwendet die Standardpunktzahl des Exports; weitere Profiloptionen findest du unten.",
  "settings.arrImportScoreReasonPreference":
    "Der Formatname drückt eine Präferenz aus.",
  "settings.arrImportScoreReasonPenalty":
    "Der Formatname kennzeichnet etwas Unerwünschtes.",
  "settings.arrImportScoreReasonExtras":
    "Das Format scheint Extras oder Samples zu kennzeichnen.",
  "settings.arrImportAmbiguousScore":
    "Für dieses Format gibt es mehr als eine vorgeschlagene Punktzahl. Wähle die Punktzahl, die du anwenden möchtest.",
  "settings.arrImportTranslate": "In Rego übersetzen",
  "settings.arrImportTranslationFailed":
    "Übersetzung fehlgeschlagen. Dein eingefügtes JSON steht weiterhin zur Prüfung oder für einen neuen Versuch bereit.",
  "settings.arrImportResultSummary":
    "{{translated}} übersetzt; {{disabled}} zur manuellen Korrektur deaktiviert.",
  "settings.arrImportDraftName": "Importierte Arr-Custom-Formats",
  "settings.arrImportDraftDescription":
    "Aus Arr-Custom-Format-JSON importiert.",
  "settings.arrImportDiagnostics": "Übersetzungshinweise",
  "settings.arrImportApply": "Importierten Entwurf verwenden",
  "settings.arrImportDialogDescription":
    "Custom Formats aus Sonarr oder Radarr als Bewertungsregeln importieren.",
  "settings.arrImportTabConnect": "Verbinden",
  "settings.arrImportTabPaste": "JSON einfügen",
  "settings.arrImportBaseUrl": "Basis-URL",
  "settings.arrImportApiKey": "API-Schlüssel",
  "settings.arrImportStart": "Import starten",
  "settings.arrImportStartAnother": "Erneut importieren",
  "settings.arrImportRunning": "Custom Formats werden importiert…",
  "settings.arrImportRunFailed":
    "Der Import wurde beendet, bevor Regeln gespeichert werden konnten.",
  "settings.arrImportCounts":
    "{{total}} Custom Formats: {{saved}} gespeichert, {{review}} zu prüfen, {{skipped}} übersprungen, {{failed}} fehlgeschlagen",
  "settings.arrImportStateSaved": "Gespeichert, deaktiviert",
  "settings.arrImportStateNeedsReview":
    "Gespeichert, deaktiviert, Prüfung nötig",
  "settings.arrImportStateSavedFailedTranslation":
    "Ohne Übersetzung gespeichert",
  "settings.arrImportStateSkipped": "Existiert bereits, übersprungen",
  "settings.arrImportStatePending": "Ausstehend",
  "settings.arrImportStateFailed": "Nicht importiert",
  "settings.arrImportUnmatchedProfiles":
    "Qualitätsprofile ohne gleichnamiges Scryer-Profil: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Qualitätsprofilnamen, die die Quelle mit unterschiedlichen Punktzahlen wiederholt: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Von Maintainerr migrieren",
  "settings.maintainerrImportTitle": "Von Maintainerr migrieren",
  "settings.maintainerrImportDescription":
    "Scryer liest die Regelgruppen eines laufenden Maintainerr und speichert jede als Lebenszyklusregel.",
  "settings.maintainerrImportBaseUrl": "Maintainerr-URL",
  "settings.maintainerrImportStart": "Import starten",
  "settings.maintainerrImportStartAnother": "Erneut importieren",
  "settings.maintainerrImportRunning": "Regelgruppen werden importiert…",
  "settings.maintainerrImportRunningCount":
    "Regelgruppen werden importiert… {{done}} von {{total}}",
  "settings.maintainerrImportRunFailed":
    "Der Import wurde beendet, bevor alle Regelgruppen gespeichert waren.",
  "settings.maintainerrImportCounts":
    "{{total}} Regelgruppe(n): {{saved}} gespeichert, {{untranslated}} unübersetzt gespeichert, {{skipped}} übersprungen, {{failed}} nicht importiert",
  "settings.maintainerrImportStateSaved": "Gespeichert, deaktiviert",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Unübersetzt gespeichert, deaktiviert",
  "settings.maintainerrImportStateSkipped": "Existiert bereits, übersprungen",
  "settings.maintainerrImportStatePending": "Ausstehend",
  "settings.maintainerrImportStateFailed": "Nicht importiert",
  "settings.maintainerrImportSeverityError": "Nicht übersetzt",
  "settings.maintainerrImportSeverityWarning": "Prüfen",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (Regel {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Die Regeln der Gruppe können so, wie Maintainerr sie kombiniert, nie zutreffen.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "Die Gruppe verwendet keine Regeln.",
  "settings.maintainerrImportCode.groupRulesEmpty":
    "Die Gruppe hat keine Regeln.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "Die Gruppe hat mehr Regeln, als eine Lebenszyklusregel fassen kann.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "Scryer verarbeitet den Medientyp der Gruppe nicht.",
  "settings.maintainerrImportCode.ruleInvalid": "Eine Regel ist fehlerhaft.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Eine Regel vergleicht mit einer anderen Eigenschaft, die fehlt.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Eine benutzerbezogene Regel nennt keinen Benutzer.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Eine Regel liest eine Anwendung, die Maintainerr nicht aufführt, meist eine, mit der es nicht verbunden ist.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Eine Regel liest eine Eigenschaft, die Maintainerr nicht aufführt.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Eine Regel liest eine Eigenschaft, für die Scryer keinen passenden Fakt hat.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Eine Regel liest Sammlungen, Playlists oder Labels des Medienservers.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Eine Regel liest eine Eigenschaft, die Scryer nur für einen anderen Medientyp hat.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "Der Vergleich einer Regel lässt sich in Scryer nicht exakt ausdrücken.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Eine Regel prüft Datumswerte auf Gleichheit, was von der Zeitzone von Maintainerr abhängt.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Eine Regel liest eine Liste, die Scryer nur teilweise hat, auf eine Weise, die Titel treffen könnte, die Maintainerr nicht träfe.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Eine Regel trifft auf einen fehlenden Wert zu, der bei Scryer fehlen kann, während Maintainerr ihn hat.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Eine Regel vergleicht ein Datum, das Scryer anders erfassen kann als Maintainerr, in einer Richtung, die Titel treffen könnte, die Maintainerr nicht träfe.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Eine Regel nennt einen Benutzer, den es in Scryer nicht gibt, und würde auf jeden Titel ohne Wiedergaben von ihm zutreffen.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "Die Gruppe gilt in Maintainerr für eine Medienserver-Bibliothek; die importierte Regel gilt für jede Scryer-Bibliothek.",
  "settings.maintainerrImportCode.customValueInvalid":
    "Der Wert einer Regel kann nicht so gelesen werden, wie Maintainerr ihn liest.",
  "settings.maintainerrImportCode.actionMissing":
    "Die Gruppe hat keine Aktion.",
  "settings.maintainerrImportCode.actionUnsupported":
    "Die Aktion der Gruppe hat für ihren Medientyp keine Entsprechung in Scryer.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "Das Qualitätsprofil der Gruppe wird von Sonarr oder Radarr nicht aufgeführt.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Kein Scryer-Qualitätsprofil trägt den Namen des Qualitätsprofils der Gruppe.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "Die übersetzte Regel ist größer, als eine Lebenszyklusregel sein darf.",
  "settings.maintainerrImportCode.sourceInvalid":
    "Die übersetzte Regel hat die Validierung für Lebenszyklusregeln nicht bestanden.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Eine Regel nennt einen Benutzer, den es in Scryer nicht gibt, daher trifft sie für diesen Benutzer auf nichts zu.",
  "settings.maintainerrImportCode.factApproximate":
    "Eine Regel liest einen Scryer-Fakt, der leicht von dem in Maintainerr abweicht.",
  "settings.maintainerrImportCode.actionApproximate":
    "Die Aktion der Gruppe entspricht Scryer-Aktionen, die leicht von denen in Maintainerr abweichen.",
  "settings.arrImportDiagnosticAtCondition":
    "{{message}} (Bedingung {{number}})",
  "settings.refTitle": "Referenz des Eingabekontexts",
  "settings.refSubtitle":
    "Klicke, um die vollständige Referenz aller Felder anzuzeigen, die deinen Rego-Regeln zur Verfügung stehen.",
  "settings.refIntro":
    "Jede Regel erhält ein input-Objekt mit fünf Dokumenten auf oberster Ebene. Dein Rego-Code greift über input.release, input.profile, input.context, input.builtin_score und input.file darauf zu. input.file ist null, wenn ein Indexer-Ergebnis bewertet wird, und ist gefüllt, sobald die Datei selbst analysiert wurde: bei der Importprüfung nach dem Download und wenn eine Datei, die bereits in der Bibliothek liegt, neu bewertet wird.",
  "settings.refColField": "Feld",
  "settings.refColType": "Typ",
  "settings.refColDescription": "Beschreibung",
  "settings.refColFunction": "Funktion",
  "settings.refColReturns": "Rückgabe",
  "settings.refSectionRelease": "— Geparste Release-Metadaten",
  "settings.refReleaseRawTitle":
    "Ursprünglicher, ungeparster Release-Titel vom Indexer",
  "settings.refReleaseQuality":
    "Erkannte Qualitätsstufe in Kleinbuchstaben (z. B. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Aus dem Namen geparste Medienquelle (z. B. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source liefert die Großschreibung (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Video-Codec (z. B. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Primärer Audio-Codec (z. B. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs": "Alle erkannten Audio-Codecs als Array",
  "settings.refReleaseNormalizedTokens":
    "Geordnete, normalisierte Tokens aus dem Release-Parser",
  "settings.refReleaseAudioChannels":
    "Audiokanal-Konfiguration (z. B. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "ISO-639-3-Codes der Audiosprachen (z. B. eng, jpn). Enthält die Sprachen, die der Indexer-Eintrag gemeldet hat (beim Grab eingefroren), sowie Sprachen, die Scryer ableitet: Eine Dual-Audio- oder MULTi-Markierung fügt die Originalsprache des Titels hinzu (und eng, wenn keine Sprache genannt ist), und ein unbeschriftetes Release fügt die Originalsprache hinzu, wenn das Profil Audiosprachen verlangt. Dateien, die eingescannt, übernommen oder importiert wurden, bevor Eintrags-Snapshots gespeichert wurden, tragen nur bei, was Name und Datei zeigen",
  "settings.refReleaseIndexerLanguages":
    "ISO-639-3-Codes der Audiosprachen, die der Indexer-Eintrag selbst gemeldet hat, beim Grab eingefroren. Nie aus Name oder Titel abgeleitet; leer, wenn der Indexer nichts angegeben hat",
  "settings.refReleaseLangsSub": "ISO-639-3-Codes der Untertitelsprachen",
  "settings.refReleaseIsDualAudio":
    "True, wenn der Release-Name eine Dual-Audio-Markierung trägt",
  "settings.refReleaseIsAtmos": "True, wenn Dolby-Atmos-Audio vorhanden ist",
  "settings.refReleaseIsDV": "True, wenn Dolby-Vision-Metadaten erkannt werden",
  "settings.refReleaseHasHdrFallback":
    "True, wenn der Release-Parser eine HDR-Fallback-Ebene erkennt",
  "settings.refReleaseDetectedHdr": "True, wenn HDR erkannt wird (nicht DV)",
  "settings.refReleaseIsRemux":
    "True bei vollständigem Remux (ohne Transkodierung)",
  "settings.refReleaseIsBdDisk": "True bei Blu-ray-Disc als Quelle",
  "settings.refReleaseStereoscopy":
    "Vom Release-Namen beanspruchte Darstellung; null bedeutet unbekannt",
  "settings.refSectionStereoscopy": "— Stereoskopische Darstellung",
  "settings.refStereoPresentation":
    "two_d, three_d oder mixed_2d_3d; dies sind Angaben im Namen, keine geprüften Stream-Eigenschaften",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard oder anaglyph; null, wenn nicht angegeben, widersprüchlich oder gemischt",
  "settings.refStereoSampling":
    "half oder full bei Side-by-Side oder Top/Bottom; null, wenn unbekannt",
  "settings.refStereoEncoding":
    "mvc, wenn ausdrücklich durch eine 3D-Markierung bestätigt; null, wenn unbekannt",
  "settings.refReleaseStereoscopyTokens":
    "Kanonische Stereo-Tokens: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc und stereo:<field>_conflict. Leer bedeutet unbekannt. Rohe normalized_tokens behalten ihre ursprüngliche Bedeutung.",
  "settings.refReleaseRevision":
    "Numerische Release-Revision: 0 für das Original, 1 für PROPER/REPACK/RERIP, 2 für REPACK2 usw.",
  "settings.refReleaseIsProper":
    "True, wenn das Release als Proper markiert ist",
  "settings.refReleaseIsRepack":
    "True, wenn das Release als Repack markiert ist",
  "settings.refReleaseIsAiEnhanced":
    "True, wenn der Parser eine Markierung für KI-verbesserte Kodierung erkannt hat",
  "settings.refReleaseIsHardcodedSubs":
    "True, wenn im Release-Namen eingebrannte Untertitel erkannt werden",
  "settings.refReleaseIsPasswordProtected":
    "True, wenn der Indexer-Eintrag das Release als passwortgeschützt markiert hat. Ein Fakt des Indexer-Eintrags, beim Grab eingefroren; null, wenn der Indexer nichts angegeben hat, und null für Dateien, die eingescannt, übernommen oder importiert wurden, bevor Eintrags-Snapshots gespeichert wurden",
  "settings.refReleaseIsHdr10Plus":
    "True, wenn HDR10+ anhand der Release-Metadaten erkannt wird",
  "settings.refReleaseIsHlg":
    "True, wenn HLG anhand der Release-Metadaten erkannt wird",
  "settings.refReleaseIs10Bit":
    "True, wenn 10-Bit-Video anhand der Release-Metadaten erkannt wird",
  "settings.refReleaseIsUncensored":
    "True, wenn das Release als unzensiert markiert ist",
  "settings.refReleaseIsDubsOnly":
    "True, wenn das Release als reine Synchronfassung markiert ist",
  "settings.refReleaseHasReleaseGroup":
    "True, wenn eine nicht leere Release-Gruppe geparst wurde",
  "settings.refReleaseIsObfuscated":
    "True, wenn der Release-Name verschleiert wirkt",
  "settings.refReleaseIsRetagged":
    "True, wenn der Release-Name umgetaggt oder erneut gepostet wirkt",
  "settings.refReleaseStreamingService":
    "Erkanntes Streamingdienst-Tag, falls vorhanden",
  "settings.refReleaseEdition":
    "Editions-Tag wie extended, IMAX oder criterion",
  "settings.refReleaseAnimeVersion":
    "Anime-Versionsnummer wie v2 oder v3, falls vorhanden",
  "settings.refReleaseEpisodeReleaseType":
    "Art der Folgenpaketierung wie single_episode, multi_episode, season_pack oder unknown",
  "settings.refReleaseIsSeasonPack":
    "True, wenn das Release ein vollständiges oder teilweises Staffelpaket zu enthalten scheint",
  "settings.refReleaseIsMultiEpisode":
    "True, wenn das Release mehrere Folgen zu enthalten scheint",
  "settings.refReleaseGroup": "Name der Release-Gruppe oder des Uploaders",
  "settings.refReleaseYear": "Erscheinungsjahr",
  "settings.refReleaseParseConf": "Konfidenzwert des Parsens (0.0 bis 1.0)",
  "settings.refReleaseSizeBytes":
    "Dateigröße in Byte (zum Umrechnen scryer.size_gib() verwenden)",
  "settings.refReleaseAgeDays":
    "Ganze Tage von der Veröffentlichung beim Indexer bis zum Grab. Ein Fakt des Indexer-Eintrags, beim Grab eingefroren: das Alter zum Zeitpunkt des Grabs, das sich danach nicht mehr ändert. Ein noch nicht geholtes Release wird zum jetzigen Zeitpunkt gealtert. Null, wenn die Veröffentlichungszeit unbekannt ist, und null für Dateien, die eingescannt, übernommen oder importiert wurden, bevor Eintrags-Snapshots gespeichert wurden",
  "settings.refReleaseThumbsUp":
    "Positive Indexer-Stimmen. Ein Fakt des Indexer-Eintrags, beim Grab eingefroren; null, wenn der Indexer keine Stimmen gemeldet hat, und null für Dateien, die eingescannt, übernommen oder importiert wurden, bevor Eintrags-Snapshots gespeichert wurden",
  "settings.refReleaseThumbsDown":
    "Negative Indexer-Stimmen. Ein Fakt des Indexer-Eintrags, beim Grab eingefroren; null, wenn der Indexer keine Stimmen gemeldet hat, und null für Dateien, die eingescannt, übernommen oder importiert wurden, bevor Eintrags-Snapshots gespeichert wurden",
  "settings.refReleaseExtra":
    "Indexer-spezifische Eintragsattribute (einfache Werte und Wertlisten), lesbar als input.release.extra.<key>. Fakten des Indexer-Eintrags, beim Grab eingefroren; ein leeres Objekt für Dateien, die eingescannt, übernommen oder importiert wurden, bevor Eintrags-Snapshots gespeichert wurden, sodass jeder Zugriff auf input.release.extra.<key> undefined (nicht null) ist und ein Vergleich wie == null nicht zutrifft",
  "settings.refReleaseProtocol":
    "Download-Protokoll: usenet, torrent oder http; null, wenn unbekannt. Aus dem Eintrag für Import und spätere Neubewertung eingefroren. Historische Dateien bleiben unbekannt, sofern ihr Eintrag keine Protokoll-Metadaten behalten hat.",
  "settings.ruleTestListingProtocol": "Download-Protokoll",
  "settings.ruleTestModeLabel": "Was getestet werden soll",
  "settings.ruleTestModeRelease": "Release-Name",
  "settings.ruleTestModeStoredFile": "Gespeicherte Datei testen",
  "settings.ruleTestStoredFile": "Gespeicherte Datei",
  "settings.ruleTestStoredFileHelp":
    "Bewertet mit der eigenen Größe der Datei und den Fakten des Indexer-Eintrags, die beim Grab eingefroren wurden.",
  "settings.ruleTestStoredFileSelectTitle":
    "Wähle zuerst einen Bibliothekstitel",
  "settings.ruleTestStoredFileLoading": "Dateien werden geladen…",
  "settings.ruleTestStoredFilePlaceholder": "Datei auswählen",
  "settings.ruleTestStoredFileNone":
    "Keine Dateien für diesen Titel oder diese Folge",
  "settings.ruleTestStoredFileFilter": "Dateien filtern",
  "settings.ruleTestStoredFileLoadFailed":
    "Die Dateien dieses Titels konnten nicht geladen werden.",
  "settings.ruleTestListingFacts": "Eintragsfakten",
  "settings.ruleTestListingFactsHelp":
    "Optionale Fakten des Indexer-Eintrags. Leer gelassene Felder sind für die Regeln unbekannt (null). Das Alter des Release wird von der Veröffentlichung bis jetzt berechnet.",
  "settings.ruleTestListingPublishedAt": "Veröffentlicht am",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z oder Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Daumen hoch",
  "settings.ruleTestListingThumbsDown": "Daumen runter",
  "settings.ruleTestListingPasswordProtected": "Passwortgeschützt",
  "settings.ruleTestListingUnknown": "Unbekannt",
  "settings.ruleTestListingYes": "Ja",
  "settings.ruleTestListingNo": "Nein",
  "settings.ruleTestListingIndexerLanguages":
    "Indexer-Sprachen (kommagetrennt)",
  "settings.ruleTestListingExtra": "Zusätzliche Attribute (JSON-Objekt)",
  "settings.ruleTestListingPublishedAtInvalid":
    "„Veröffentlicht am“ muss ein Datum (2024-01-31), eine RFC-3339-Zeit mit Sekunden und Zone (2024-01-31T12:00:00Z) oder ein RFC-2822-Datum (Wed, 31 Jan 2024 12:00:00 +0000) sein.",
  "settings.ruleTestListingVotesInvalid":
    "Stimmen müssen ganze Zahlen ab null sein.",
  "settings.ruleTestListingExtraInvalid":
    "Zusätzliche Attribute müssen ein JSON-Objekt sein.",
  "settings.ruleTestResultRelease": "Bewertetes Release",
  "settings.ruleTestResultListingUnknown":
    "Eintragsfakten unbekannt: Diese Datei wurde eingescannt, übernommen oder importiert, bevor Eintrags-Snapshots gespeichert wurden, daher ist jeder Eintragsfakt für die Regeln null.",
  "settings.ruleTestResultAgeDays": "Alter (Tage)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} beim Grab",
  "settings.ruleTestResultCapturedAt": "Erfasst",
  "settings.refSectionProfile": "— Konfiguration des aktiven Qualitätsprofils",
  "settings.refProfileId": "Eindeutige Kennung des Profils",
  "settings.refProfileName": "Anzeigename des Profils",
  "settings.refProfileMain":
    "Ob dies das Hauptqualitätsprofil des Titels ist; false bei einem hinzugefügten Qualitätsprofil",
  "settings.refProfileQualityTiers":
    "Geordnete Liste akzeptierter Qualitätsstufen",
  "settings.refProfileArchivalQuality":
    "Höchste Qualitätsstufe, die als Archivqualität gilt",
  "settings.refProfileAllowUnknown":
    "Ob nicht erkannte Qualitäten akzeptiert werden",
  "settings.refProfileSourceAllow":
    "Erlaubte Quellen (leer bedeutet alle erlaubt)",
  "settings.refProfileSourceBlock": "Gesperrte Quellen",
  "settings.refProfileVCodecAllow":
    "Erlaubte Video-Codecs (leer bedeutet alle erlaubt)",
  "settings.refProfileVCodecBlock": "Gesperrte Video-Codecs",
  "settings.refProfileACodecAllow":
    "Erlaubte Audio-Codecs (leer bedeutet alle erlaubt)",
  "settings.refProfileACodecBlock": "Gesperrte Audio-Codecs",
  "settings.refProfileAtmosPreferred":
    "Profil bevorzugt Dolby Atmos, wenn verfügbar",
  "settings.refProfileDVAllowed": "Dolby-Vision-Releases werden akzeptiert",
  "settings.refProfileHdrAllowed": "HDR-Releases werden akzeptiert",
  "settings.refProfilePreferRemux":
    "Profil bevorzugt vollständige Remux-Releases",
  "settings.refProfileAllowBdDisk": "Blu-ray-Disc-Quellen werden akzeptiert",
  "settings.refProfileAllowUpgrades":
    "Upgrades vorhandener Dateien sind erlaubt",
  "settings.refProfilePreferDualAudio": "Profil bevorzugt Dual-Audio-Releases",
  "settings.refProfileRequiredLangs": "Pflicht-Audiosprachen (ISO-639-3-Codes)",
  "settings.refProfileScoringPersona":
    "Aufgelöste Persona: balanced, audiophile, efficient oder compatible",
  "settings.refProfileScoringOverrides":
    "Ausdrückliche Profilentscheidungen; null lässt den Standard der Persona unverändert",
  "settings.refSectionScoringOverrides": "— Bewertungsüberschreibungen",
  "settings.refOverrideX265":
    "HEVC unter 4K erlauben; null übernimmt den Standard der Persona",
  "settings.refOverrideDolbyVision":
    "Dolby Vision ohne Fallback ablehnen; null übernimmt den Standard der Persona",
  "settings.refOverrideCompact":
    "Kompakte Encodes bevorzugen; null übernimmt den Standard der Persona",
  "settings.refOverrideLossless":
    "Verlustfreies Audio bevorzugen; null übernimmt den Standard der Persona",
  "settings.refOverrideUpscaled":
    "Hochskalierte Releases abwerten; null übernimmt den Standard der Persona",
  "settings.refCtxCoverageTotalRuntime":
    "Gesamtlaufzeit in Minuten für den Umfang des Release, falls bekannt",
  "settings.refCtxCoverageMemberRuntime":
    "Laufzeit eines abgedeckten Elements in Minuten, falls bekannt",
  "settings.refCtxCoverageMemberCount":
    "Anzahl der abgedeckten Elemente, falls bekannt",
  "settings.refSectionContext": "— Titel- und Suchkontext",
  "settings.refCtxTitleId":
    "Interne Scryer-Titel-ID, wenn bereits ein konkreter Titel bekannt ist",
  "settings.refCtxLibraryName":
    "Aufgelöster Bibliotheksname, wenn die Auswertung auf eine bestimmte Bibliothek beschränkt ist",
  "settings.refCtxMediaType":
    "Ausgewertete Medienfacette, meist movie, series oder anime",
  "settings.refCtxCategory":
    "Kategoriehinweis für Bewertung und Regelauswertung",
  "settings.refCtxOriginalLanguage":
    "Normalisierte Originalsprache des Titels, sofern die Metadaten eine liefern",
  "settings.refCtxOriginalCountry":
    "Normalisiertes Herkunftsland des Titels, sofern die Metadaten eines liefern",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Normalisierte Original-Audiosprache, abgeleitet für unbeschriftete Releases",
  "settings.refCtxTags":
    "Benutzerdefinierte Tags des Titels in Kleinbuchstaben, aus der Tag-Registry, die ein Administrator in den Einstellungen pflegt; reservierte scryer:-Einstellungseinträge sind ausgenommen",
  "settings.refCtxHasExisting":
    "True, wenn bereits eine Datei diesen Platz belegt. Nur bei der Importprüfung nach dem Download gesetzt; immer false, wenn ein Indexer-Ergebnis bewertet wird",
  "settings.refCtxExistingScore":
    "Gesamtpunktzahl der Datei, die bereits den Platz belegt, einschließlich Regeln. Nur bei der Importprüfung nach dem Download gesetzt; sonst null",
  "settings.refCtxSearchMode":
    "Wo die Punktzahl verwendet wird: canonical (Suche, Grab und Bibliotheksbewertung) oder post_download (die Importprüfung der heruntergeladenen Datei)",
  "settings.refCtxRuntimeMin":
    "Laufzeit des Bewerteten in Minuten; bei Mehrfolgen- oder Staffel-Releases über die Folgen summiert",
  "settings.refCtxIsAnime": "True, wenn der Titel als Anime kategorisiert ist",
  "settings.refCtxIsFiller": "True, wenn die Folge als Filler markiert ist",
  "settings.refSectionBuiltinScore":
    "— Ergebnisse der integrierten Bewertungs-Engine",
  "settings.refBuiltinTotal":
    "Gesamtpunktzahl der integrierten Bewertungs-Engine. Wenn Basisregeln existieren, sehen spätere Regeln hier stattdessen die Basis-Zwischensumme, und eine Basisregel selbst sieht 0",
  "settings.refBuiltinBlocked":
    "True, wenn integrierte Regeln dieses Release gesperrt haben",
  "settings.refBuiltinCodes":
    "Liste der angewendeten Bewertungscodes (z. B. quality_resolution_1080p). Wenn Basisregeln existieren, sind deren Codes enthalten",
  "settings.refSectionFile":
    "— Metadaten der analysierten Datei (null, wenn ein Indexer-Ergebnis bewertet wird)",
  "settings.refFileVideoCodec": "Geprüfter Video-Codec aus der Medienanalyse",
  "settings.refFileVideoWidth": "Geprüfte Videobreite in Pixeln",
  "settings.refFileVideoHeight": "Geprüfte Videohöhe in Pixeln",
  "settings.refFileVideoBitrateKbps": "Geprüfte Videobitrate in kbps",
  "settings.refFileVideoBitDepth": "Geprüfte Video-Bittiefe",
  "settings.refFileVideoHdrFormat":
    "Geprüftes HDR-Format wie Dolby Vision, HDR10, HDR10+ oder HLG",
  "settings.refFileDoviProfile": "Dolby-Vision-Profilnummer, falls vorhanden",
  "settings.refFileDoviBlCompatId":
    "Kompatibilitäts-ID der Dolby-Vision-Basisebene, falls vorhanden",
  "settings.refFileVideoFrameRate":
    "Geprüfte Bildrate als Zeichenkette aus der Medienanalyse",
  "settings.refFileVideoProfile":
    "Geprüftes Codec-Profil wie Main 10 oder High",
  "settings.refFileAudioCodec": "Primärer geprüfter Audio-Codec",
  "settings.refFileAudioProfile":
    "Primäres geprüftes Audioprofil oder Erweiterungslabel, etwa LC, Dolby TrueHD + Dolby Atmos oder DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels": "Primäre geprüfte Anzahl der Audiokanäle",
  "settings.refFileAudioBitrateKbps": "Primäre geprüfte Audiobitrate in kbps",
  "settings.refFileAudioLanguages":
    "Alle in der tatsächlichen Datei erkannten Audiosprachen",
  "settings.refFileAudioStreams":
    "Details je Audiostream; siehe input.file.audio_streams[] unten",
  "settings.refFileSubtitleLanguages":
    "Alle in der tatsächlichen Datei erkannten Untertitelsprachen",
  "settings.refFileSubtitleCodecs":
    "Alle in der tatsächlichen Datei erkannten Untertitel-Codecs",
  "settings.refFileSubtitleStreams":
    "Details je Untertitelstream; siehe input.file.subtitle_streams[] unten",
  "settings.refFileHasMultiAudio":
    "True, wenn die tatsächliche Datei mehrere Audiostreams enthält",
  "settings.refFileDurationSeconds": "Geprüfte Laufzeit in Sekunden",
  "settings.refFileNumChapters":
    "Geprüfte Kapitelanzahl, wenn der Container Kapitel bereitstellt",
  "settings.refFileContainerFormat":
    "Geprüftes Containerformat wie matroska oder mp4",
  "settings.refSectionAudioStreams": "— Verschachtelte Audiostream-Einträge",
  "settings.refAudioStreamCodec": "Audio-Codec des Streams",
  "settings.refAudioStreamProfile":
    "Geprüftes Audioprofil oder Erweiterungslabel des Streams",
  "settings.refAudioStreamChannels": "Kanalanzahl des Streams",
  "settings.refAudioStreamLanguage": "Sprachcode des Streams",
  "settings.refAudioStreamName": "Titel der Audiospur, falls verfügbar",
  "settings.refAudioStreamBitrateKbps": "Bitrate des Streams in kbps",
  "settings.refSectionSubtitleStreams":
    "— Verschachtelte Untertitelstream-Einträge",
  "settings.refSubtitleStreamCodec": "Untertitel-Codec des Streams",
  "settings.refSubtitleStreamLanguage": "Sprachcode des Streams",
  "settings.refSubtitleStreamName": "Titel der Untertitelspur, falls verfügbar",
  "settings.refSubtitleStreamForced":
    "True, wenn der Untertitelstream als erzwungen markiert ist",
  "settings.refSubtitleStreamDefault":
    "True, wenn der Untertitelstream als Standard markiert ist",
  "settings.refSectionBuiltins": "Eigene Scryer-Funktionen",
  "settings.refBuiltinsIntro":
    "Diese Hilfsfunktionen stehen in deinen Rego-Regeln zusätzlich zu den Rego-Kern-Builtins, regex und time zur Verfügung. Andere OPA-Builtin-Gruppen wie encoding, glob, semver, net und http sind nicht verfügbar.",
  "settings.subtitles": "Untertitel",
  "settings.subtitlesDescription":
    "Konfiguriere Untertitelsprachen, Übereinstimmungsschwellen, Synchronisierung und Anbieterverbindungen.",
  "settings.existingSubtitleProviders": "Konfigurierte Untertitelanbieter",
  "settings.subtitleProviderType": "Anbieter",
  "settings.subtitleProviderStatus": "Status",
  "settings.subtitleProviderFacets": "Inhaltstypen",
  "settings.subtitleProviderFacetsHelp":
    "Scryer durchsucht diesen Anbieter nur für die ausgewählten Inhaltstypen. Plugin-Empfehlungen legen diese Standards fest, schränken deine Auswahl aber nicht ein.",
  "settings.subtitleProviderEmpty":
    "Noch keine Untertitelanbieter konfiguriert.",
  "settings.subtitleProviderCreate": "Untertitelanbieter hinzufügen",
  "settings.subtitleProviderCreateNew": "Neuen Untertitelanbieter erstellen",
  "settings.subtitleProviderEdit": "Untertitelanbieter bearbeiten",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Aktuelle Änderungen am Untertitelanbieter verwerfen?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Deine aktuellen Änderungen am Untertitelanbieter gehen verloren.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Untertitelanbieter erstellt.",
  "settings.subtitleProviderUpdated": "Untertitelanbieter aktualisiert.",
  "settings.subtitleProviderDeleted": "{{name}} gelöscht.",
  "settings.subtitleProviderNoActivity": "Noch keine Aktivität",
  "settings.subtitleProviderDisabledUntil": "Deaktiviert bis {{time}}",
  "settings.subtitleProviderLastError": "Letzter Fehler {{time}}",
  "settings.subtitleProviderUnknownType":
    "Dieser Anbietertyp ist installiert, sein Feldschema ist aber noch nicht verfügbar.",
  "settings.subtitleProviderSecretStored":
    "Gespeicherter Wert bleibt erhalten, sofern nicht ersetzt",
  "settings.sub.languages": "Untertitelsprache",
  "settings.sub.languagePickerAriaLabel": "Untertitelsprachen auswählen",
  "settings.sub.languagePickerSelect": "Sprachen auswählen...",
  "settings.sub.languagePickerSearch": "Sprachen suchen...",
  "settings.sub.languagePickerEmpty": "Keine Sprachen gefunden",
  "settings.sub.languagePickerRemove": "{{language}} entfernen",
  "settings.sub.hiPreference": "Hörgeschädigt",
  "settings.sub.forcedOnly": "Nur erzwungene Untertitel",
  "settings.sub.minScoreSeries": "Mindestpunktzahl für Serien",
  "settings.sub.minScoreMovie": "Mindestpunktzahl für Filme",
  "settings.sub.minScoreHelp":
    "Untertitel mit einer niedrigeren Punktzahl werden übersprungen. Serien benötigen einen höheren Schwellenwert, da die Episodenzuordnung exakt sein muss.",
  "settings.sub.searchInterval": "Suchintervall (Stunden)",
  "settings.sub.autoDownload": "Automatischer Download beim Import",
  "settings.sub.excludeAi": "KI-übersetzte Untertitel ausschließen",
  "settings.sub.excludeMachine":
    "Schließen Sie maschinell übersetzte Untertitel aus",
  "settings.sub.syncEnabled": "Untertitel-Timing automatisch korrigieren",
  "settings.sub.syncEnabledHelp":
    "Verwendet Audioanalyse, um Timing-Abweichungen in heruntergeladenen Untertiteln zu beheben.",
  "settings.sub.syncThresholdSeries":
    "Automatische Korrektur unterhalb dieser Punktzahl (Serie)",
  "settings.sub.syncThresholdMovie":
    "Automatische Korrektur unterhalb dieser Punktzahl (Filme)",
  "settings.sub.syncThresholdHelp":
    "Bei Untertiteln mit niedriger Punktzahl ist die Wahrscheinlichkeit größer, dass es zu Zeitproblemen kommt. Bei Untertiteln über dieser Punktzahl wird davon ausgegangen, dass sie gut getimt sind.",
  "settings.sub.syncMaxOffset": "Maximale Korrektur (Sekunden)",
  "settings.sub.syncMaxOffsetHelp":
    "Überspringen Sie Zeitänderungen, die größer als dieser Wert sind, um eine Beschädigung eines Untertitels zu vermeiden, der wahrscheinlich bereits nah genug dran ist.",
  "settings.sub.syncPluginRequiredTitle":
    "Erweiterte Untertitelsynchronisierung erforderlich",
  "settings.sub.syncPluginRequiredDescription":
    "Installiere {{plugin}}, um die Einstellungen zur automatischen Zeitkorrektur freizuschalten.",
  "settings.sub.syncPluginLoadingCatalog": "Plugin-Katalog wird geprüft...",
  "settings.sub.syncPluginInstall": "Plugin installieren",
  "settings.sub.syncPluginInstalling": "Wird installiert...",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync ist im Plugin-Katalog nicht verfügbar.",
  "settings.sub.syncPluginBlocked":
    "Enhanced Subtitle Sync kann nicht installiert werden: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync ist installiert, aber deaktiviert. Aktiviere es unter Plugins, um die Zeitkorrektur zu nutzen.",
  "settings.sub.syncPluginInstalled": "{{plugin}} installiert",
  "settings.sub.syncPluginLoadFailed":
    "Plugin-Katalog konnte nicht geladen werden.",
  "settings.sub.syncPluginInstallFailed":
    "{{plugin}} konnte nicht installiert werden: {{error}}",
  "settings.postProcessing": "Nachbearbeitung",
  "settings.pp.title": "Nachbearbeitungsskripte",
  "settings.pp.description":
    "Skripte werden automatisch ausgeführt, nachdem Medien importiert wurden. Blockierende Skripte werden in der Reihenfolge ihrer Priorität ausgeführt. Fire-and-Forget-Skripte werden parallel ausgeführt, ohne die Importpipeline zu verzögern.",
  "settings.pp.noScripts": "Keine Nachbearbeitungsskripte konfiguriert.",
  "settings.pp.name": "Skriptname",
  "settings.pp.namePlaceholder": "z.B. Plex benachrichtigen",
  "settings.pp.descriptionLabel": "Beschreibung",
  "settings.pp.descriptionPlaceholder": "Was macht dieses Skript?",
  "settings.pp.scriptType": "Skripttyp",
  "settings.pp.filePath": "Dateipfad",
  "settings.pp.filePathHelp":
    "Absoluter Pfad zu einem ausführbaren Skript auf dem Server. Argumente, Umleitungen und Shell-Erweiterungen werden nicht angewendet.",
  "settings.pp.blocking": "Blockierung",
  "settings.pp.fireAndForget": "Feuer & Vergessen",
  "settings.pp.executionMode": "Ausführungsmodus",
  "settings.pp.timeout": "Timeout (Sekunden)",
  "settings.pp.timeoutLabel": "Zeitlimit",
  "settings.pp.priority": "Priorität",
  "settings.pp.priorityHelp": "Die niedrigere Nummer wird zuerst ausgeführt.",
  "settings.pp.facets": "Gilt für",
  "settings.pp.debug": "Erfassen Sie die Skriptausgabe",
  "settings.pp.runHistory": "Laufverlauf",
  "settings.pp.noRuns": "Noch keine Hinrichtungen.",
  "settings.pp.outputNotCaptured":
    "Ausgabe nicht erfasst. Aktivieren Sie den Debug-Modus für dieses Skript, um die Ausgabe anzuzeigen.",
  "settings.pp.envHeading": "Umgebungsvariablen",
  "settings.pp.envDescription":
    "Skripte erhalten eine JSON-Nutzlast in SCRYER_METADATA sowie die unten gezeigten Komfortvariablen. Werte können null sein, wenn Scryer sie nicht hat.",
  "settings.pp.created": "Skript erstellt.",
  "settings.pp.updated": "Skript aktualisiert.",
  "settings.pp.deleted": "Skript gelöscht.",
  "settings.pp.toggled": "Skript {{state}}.",
  "settings.pp.createNewScript": "Neues Skript erstellen",
  "settings.pp.confirmDiscardTitle":
    "Aktuelle Nachbearbeitungsskript-Änderungen verwerfen?",
  "settings.pp.confirmDiscardDescription":
    "Deine aktuellen Nachbearbeitungsskript-Änderungen gehen verloren.",
  "settings.pp.inlineShellConfirmTitle": "Inline-Shell-Skript erlauben?",
  "settings.pp.inlineShellConfirmDescription":
    "Inline-Nachbearbeitungsskripte laufen nach Importen über die Server-Shell. Speichere nur Skripte, die du geprüft hast und denen du vertraust.",
  "settings.pp.inlineShellConfirm": "Inline-Shell erlauben",
  "settings.plugins": "Plugins",
  "settings.scripts": "Skripte",
  "settings.pluginRuntimeMemoryEstimate":
    "Geschätzter Speicherverbrauch der Plugin-Laufzeit",
  "settings.pluginsRefresh": "Registry aktualisieren",
  "settings.pluginAutoUpdateEnabled":
    "Plugin-Patches automatisch aktualisieren",
  "settings.pluginAutoUpdateEnabledHelp":
    "Wenn aktiviert, aktualisiert der geplante Job „Plugin Catalog Refresh“ (oder dessen manuelle Ausführung) offizielle Plugins auf ihre neueste Patch-Version, z. B. 1.0.1 → 1.0.2, und installiert optimierte Builds der installierten Version, sofern eine verfügbar ist. Minor- und Major-Versionen bleiben in der Hand des Betreibers.",
  "settings.pluginsUpdateAll": "Alle aktualisieren",
  "settings.pluginsUpdatingAll": "Alle werden aktualisiert…",
  "settings.host": "Host",
  "settings.port": "Port",
  "settings.baseUrl": "Basis-URL",
  "settings.externalUrl": "Externe URL",
  "settings.externalUrlHint":
    "Für den Browser sichtbare URL für Wiedergabelinks zu Jellyfin oder Emby.",
  "label.watchIn": "Ansehen in",
  "settings.pluginsInstalled": "Installiert",
  "settings.pluginsAvailable": "Verfügbar",
  "settings.pluginsNoInstalled": "Keine Plugins installiert.",
  "settings.pluginsNoAvailable":
    "Keine Plugins entsprechen dem aktuellen Filter.",
  "settings.pluginsNoPlugins":
    "Keine Plugins gefunden. Aktualisiere die Registry, um nach verfügbaren Plugins zu suchen.",
  "settings.pluginAllCategories": "Alle Kategorien",
  "settings.pluginCategoryIndexer": "Indexer",
  "settings.pluginCategoryUsenetIndexer": "Usenet-Indexer",
  "settings.pluginCategoryTorrentIndexer": "Torrent-Indexer",
  "settings.pluginCategoryDownloadClient": "Download-Client",
  "settings.pluginCategoryArchiveExtractor": "Archivextraktion",
  "settings.pluginCategoryNotification": "Benachrichtigung",
  "settings.pluginCategorySubtitleProvider": "Untertitelanbieter",
  "settings.pluginOfficialOnly": "Nur offizielle",
  "settings.pluginInstall": "Installieren",
  "settings.pluginInstalling": "Wird installiert…",
  "settings.pluginInstallDownloading": "Herunterladen",
  "settings.pluginInstallVerifying": "Verifizieren",
  "settings.pluginInstallInstalling": "Installieren",
  "settings.pluginUninstall": "Deinstallieren",
  "settings.pluginRevertToBundled": "Auf integriert zurücksetzen",
  "settings.pluginRevert": "Zurücksetzen",
  "settings.pluginUninstallWarning":
    "Die Deinstallation dieses Plugins löscht dauerhaft alle seine Einstellungen. Wenn du deine Einstellungen behalten möchtest, deaktiviere stattdessen das Plugin.",
  "settings.pluginRevertToBundledWarning":
    "Dadurch wird die heruntergeladene Überschreibung für '{{name}}' entfernt und auf das integrierte Plugin zurückgesetzt.",
  "settings.pluginBuiltin": "Integriert",
  "settings.pluginInstalled": "Installiert",
  "settings.pluginOfficial": "Offiziell",
  "settings.pluginVerifiedCommunity": "Verifizierte Community",
  "settings.pluginUnverified": "Nicht verifiziert",
  "settings.pluginOverride": "Überschreibung",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Update: v{{version}}",
  "settings.pluginUpgrade": "Auf v{{version}} aktualisieren",
  "settings.pluginOptimizedBuildAvailable": "Optimierter Build verfügbar",
  "settings.pluginInstallOptimizedBuild": "Optimierten Build installieren",
  "status.pluginInstalled": "Plugin '{{name}}' installiert.",
  "status.pluginInstallAlreadyInProgress":
    "Plugin '{{name}}' wird bereits installiert oder aktualisiert.",
  "status.pluginInstallFailedWithReason":
    "Plugin „{{name}}“ konnte nicht installiert werden: {{reason}}",
  "status.pluginRevertedToBundled":
    "Plugin '{{name}}' wurde auf die integrierte Version zurückgesetzt.",
  "status.pluginUninstalled": "Plugin '{{name}}' deinstalliert.",
  "status.pluginUpgraded": "Plugin '{{name}}' auf v{{version}} aktualisiert.",
  "status.pluginsUpgradeQueued": "Upgrades für {{count}} Plugins eingereiht.",
  "status.pluginAutoUpdateSettingsSaved":
    "Einstellung für automatische Plugin-Updates gespeichert.",
  "status.pluginToggled": "Plugin „{{name}}“ {{state}}.",
  "status.catalogRefreshed": "Plugin-Katalog aktualisiert.",
  "form.indexerNamePlaceholder": "Mein Newznab-Indexer",
  "form.indexerRateLimitSeconds":
    "Mindestabstand zwischen Abfragen in Sekunden",
  "form.indexerRateLimitSecondsPlaceholder": "Keine Verzögerung",
  "form.indexerRateLimitSecondsInvalid":
    "Der Mindestabstand zwischen Abfragen muss eine ganze Zahl sein oder leer für keine Verzögerung.",
  "form.indexerMaxQueriesPerMinute": "Max. Abfragen pro Minute",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Kein Limit",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Max. Abfragen pro Minute muss eine ganze Zahl ab 1 sein oder leer für kein Limit.",
  "form.indexerMaxRequestsPerMonth": "Max. Anfragen pro Monat",
  "form.indexerMaxGrabsPerMonth": "Max. Grabs pro Monat",
  "form.indexerMonthlyLimitPlaceholder": "Kein Limit",
  "form.indexerMonthlyLimitHelp":
    "Zählt nur den Verkehr, den diese Scryer-Instanz beobachtet. Ein Grab wird vor dem Abruf des Release reserviert und bleibt gezählt, wenn sein Ergebnis ungewiss ist. Limits werden am Ersten jedes Monats um 00:00 UTC zurückgesetzt.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Max. Anfragen pro Monat muss eine ganze Zahl ab 1 sein oder leer für kein Limit.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Max. Grabs pro Monat muss eine ganze Zahl ab 1 sein oder leer für kein Limit.",
  "form.providerTypePlaceholder": "Anbietertyp",
  "form.subtitleProviderValidation": "Name und Anbietertyp sind erforderlich.",
  "form.subtitleProviderFacetsRequired":
    "Wähle mindestens einen Inhaltstyp. Scryer durchsucht nie einen Anbieter ohne Inhaltstyp.",
  "form.apiKeyInputPlaceholder": "API-Schlüssel",
  "form.apiKeyStoredPlaceholder": "gespeichert (leer lassen um beizubehalten)",
  "form.usernamePlaceholder": "Benutzername",
  "form.passwordPlaceholder": "Passwort",
  "form.newPasswordPlaceholder": "Neues Passwort",
  "form.indexerValidation":
    "Name, Anbietertyp und Basis-URL sind erforderlich.",
  "qualityProfile.noProfilesFound": "Keine Profile gefunden.",
  "qualityProfile.createNewProfile": "Neues Qualitätsprofil erstellen",
  "qualityProfile.editProfile": "Qualitätsprofil bearbeiten",
  "qualityProfile.confirmDiscardTitle":
    "Aktuelle Änderungen am Qualitätsprofil verwerfen?",
  "qualityProfile.confirmDiscardDescription":
    "Deine aktuellen Änderungen am Qualitätsprofil gehen verloren.",
  "qualityProfile.profileNameLabel": "Profilname",
  "qualityProfile.qualityTiersAndArchival":
    "Qualitätsstufen und Archivierungsqualität",
  "qualityProfile.qualityPreference": "Qualitätspräferenz",
  "qualityProfile.noQualityTiersSelected": "Keine Qualitätsstufen ausgewählt.",
  "qualityProfile.removeQualityTier": "Qualitätsstufe {{value}} entfernen",
  "qualityProfile.addQualityTier": "{{value}} zur Auswahl hinzufügen",
  "qualityProfile.availableQualityTiers": "Verfügbare Qualitätsstufen",
  "qualityProfile.allQualityTiersSelected":
    "Alle bekannten Qualitätsstufen ausgewählt.",
  "qualityProfile.archivalQuality": "Archivierungsqualität",
  "qualityProfile.archivalQualityInfo":
    "Die Qualitätsstufe für die Langzeitaufbewahrung. Scryer lädt möglicherweise zuerst eine höhere Qualität herunter, wenn noch keine Archivierungsqualität vorhanden ist, und ersetzt sie später, wenn das Archivierungsqualitäts-Release gefunden wird.",
  "qualityProfile.qualityTiers": "Qualitätsstufen",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR erlaubt",
  "qualityProfile.detectedHdrAllowedInfo":
    "Releases erlauben, die als HDR erkannt werden (HDR10, HLG, Dolby Vision usw.). Hinweis: Viele Release-Namen enthalten HDR nicht explizit, daher garantiert dies nicht, dass HDR-Releases ausgefiltert werden.",
  "qualityProfile.allowUnknownQuality": "Unbekannte Qualität erlaubt",
  "qualityProfile.allowUnknownQualityInfo":
    "Releases erlauben, deren Qualität nicht durch Parser-Regeln identifiziert werden kann. Dies kann bei ungewöhnlichen Encodes helfen, erlaubt aber möglicherweise Treffer mit geringerer Konfidenz.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Dolby-Vision-Releases erlauben. Einige Displays können Dolby-Vision-Inhalte nicht korrekt wiedergeben, daher ist dies möglicherweise nicht für jeden gewünscht.",
  "qualityProfile.preferRemux": "Remux bevorzugt",
  "qualityProfile.preferRemuxInfo":
    "Remux sind vollqualitative Kopien physischer Medien. Hauptsächlich nützlich mit der Audiophile-Persona.",
  "qualityProfile.allowBdDisk": "BD-Disk",
  "qualityProfile.allowBdDiskInfo":
    "BD/Disc-Image-Releases (ISO/Blu-ray-Disk-Releases) im Profil erlauben.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Upgrades erlaubt",
  "qualityProfile.allowUpgradesInfo":
    "Verwaltete Kopien später durch einen besseren Treffer ersetzen lassen, aber nie über die ausgewählte Archivierungsqualität hinaus.",
  "qualityProfile.sourceAllowlist": "Quellen",
  "qualityProfile.videoCodecAllowlist": "Video-Codecs",
  "qualityProfile.audioCodecAllowlist": "Audio-Codecs",
  "qualityProfile.sourceAllowlistInfo":
    "Nur Releases erlauben, die einer der ausgewählten Quellen entsprechen (z.B. WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "Keine Quellensperren standardmäßig angewandt.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Nur Releases erlauben, die mit einem dieser Video-Codecs kodiert sind.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Keine blockierten Video-Codecs standardmäßig.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Nur Releases mit passenden Audio-Codecs erlauben.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Keine blockierten Audio-Codecs standardmäßig.",
  "qualityProfile.noSelectedItems": "Keine ausgewählt.",
  "qualityProfile.aboutSection": "Über {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Standard-Qualitäts-Fallback verwenden",
  "qualityProfile.defaultCategoryProfiles": "Standard-Kategorieprofile",
  "qualityProfile.scoringAndPreferences": "Scoring und Präferenzen",
  "qualityProfile.scoringAndPreferencesInfo":
    "Steuere Bewertung und Filterung von Releases. Lege eine Scoring-Persona, Präferenzen und Upgrade-Verhalten fest.",
  "qualityProfile.facetPersonaUseDefault": "Standard verwenden",
  "qualityProfile.scoringPersona": "Scoring-Persona",
  "qualityProfile.scoringPersonaInfo":
    "Vordefinierte Scoring-Gewichtungen, die verschiedene Release-Qualitäten priorisieren. Balanced wird für die meisten Benutzer empfohlen.",
  "qualityProfile.personaBalanced": "Ausgewogen",
  "qualityProfile.personaAudiophile": "Audiophil",
  "qualityProfile.personaEfficient": "Effizient",
  "qualityProfile.personaCompatible": "Kompatibel",
  "qualityProfile.scoringOverrides": "Scoring-Überschreibungen",
  "qualityProfile.scoringOverridesInfo":
    "Bestimmte Scoring-Verhaltensweisen unabhängig von der gewählten Persona überschreiben. Auf 'Standard' lassen, um die Persona-Einstellung zu verwenden.",
  "qualityProfile.overrideAllowX265Non4k": "x265 unter 4K erlauben",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "x265/HEVC-kodierte Releases bei Auflösungen unter 4K erlauben. Einige Geräte haben Schwierigkeiten mit x265 bei niedrigeren Auflösungen.",
  "qualityProfile.overrideBlockDvNoFallback": "DV ohne Fallback blockieren",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Dolby-Vision-Releases blockieren, die keine HDR10-Fallback-Schicht haben. Diese können auf Nicht-DV-Displays grün/lila erscheinen.",
  "qualityProfile.overridePreferCompact": "Kompakte Encodes bevorzugen",
  "qualityProfile.overridePreferCompactInfo":
    "Kleinere, bandbreiteneffiziente Encodes belohnen. Nützlich bei begrenztem Speicher oder Streaming über langsame Verbindungen.",
  "qualityProfile.overridePreferLossless": "Verlustfreies Audio bevorzugen",
  "qualityProfile.overridePreferLosslessInfo":
    "Bonuspunkte für Releases mit verlustfreien Audiospuren (TrueHD, FLAC, DTS-HD MA) vergeben.",
  "qualityProfile.overrideBlockUpscaled": "KI-Upscales blockieren",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Releases blockieren, die per KI hochskaliert wurden. Diese Releases haben oft Artefakte und sind keine echte native Auflösung.",
  "qualityProfile.cutoffTier": "Cutoff-Stufe",
  "qualityProfile.cutoffTierInfo":
    "Upgrades stoppen, sobald diese Qualitätsstufe (oder besser) erreicht wurde. Verhindert unnötige Neudownloads.",
  "qualityProfile.cutoffNone": "Kein Cutoff",
  "qualityProfile.minScoreToGrab": "Mindestscore zum Abrufen",
  "qualityProfile.minScoreToGrabInfo":
    "Nur Releases abrufen, die diesen Schwellenwert erreichen oder überschreiten. Leer lassen für kein Minimum.",
  "qualityProfile.minScorePlaceholder": "Kein Minimum",
  "qualityProfile.confirmDeleteTitle": "Qualitätsprofil löschen",
  "qualityProfile.confirmDeleteDescription":
    "Sind Sie sicher, dass Sie das Qualitätsprofil „{{name}}“ löschen möchten? Dies kann nicht rückgängig gemacht werden.",
  "qualityProfile.deleteDisabledInUse":
    "Dieses Profil wird verwendet. Entfernen Sie es vor dem Löschen aus allen Titel- und Kategorie-Standardeinstellungen.",
  "episode.details": "Details",
  "episode.search": "Suchen",
  "episode.blocklist": "Blockliste",
  "episode.overview": "Übersicht",
  "episode.fileOnDisk": "Datei auf der Festplatte",
  "episode.airDate": "Ausstrahlung",
  "episode.numberLabel": "Folge",
  "episode.quality": "Qualität",
  "episode.missing": "Fehlend",
  "episode.noBlockedReleases":
    "Für diese Folge wurden keine blockierten Releases erfasst.",
  "episode.untitledRelease": "Unbenanntes Release",
  "episode.filler": "Filler",
  "episode.recap": "Rückblick",
  "episode.titleTba": "Noch offen",
  "episode.special": "Special",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternativ",
  "seasonSection.seasonSearchResults": "Suchergebnisse für {{season}}",
  "seasonSection.noEpisodeRecords": "Keine Folgeneinträge für diese Staffel.",
  "seriesOverview.selectColumn": "Auswählen",
  "seriesOverview.layoutSeasonOther": "Weitere Folgen",
  "seriesOverview.officialEpisodeNumber": "Offizielle Nummer: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "{{name}} auswählen",
  "seriesOverview.selectSeasonForDelete": "Alle Folgen in {{name}} auswählen",
  "seriesOverview.deleteSelectedEpisodeFiles": "{{count}} ausgewählte löschen",
  "seriesOverview.deleteEpisodeFilesTitle": "Ausgewählte Folgendateien löschen",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Dadurch werden die Dateien der ausgewählten Folgen dauerhaft von der Festplatte gelöscht. Die Folgeneinträge bleiben erhalten.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{files}} Dateien in {{episodes}} Folgen",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "Für {{count}} Dateien konnte keine Vorschau erstellt werden; ihr Löschen schlägt möglicherweise fehl.",
  "mediaFile.pendingScan": "Scan ausstehend",
  "mediaFile.scanFailed": "Scan fehlgeschlagen",
  "mediaFile.reviewRequired": "Prüfung erforderlich",
  "mediaFile.discReviewInventory":
    "Titel aus der letzten Untersuchung. Gespeicherte Auswahl und Folgenzuordnungen bleiben bestehen, bis du eine geprüfte Wahl speicherst.",
  "scoring.current": "Aktuelle Punktzahl",
  "scoring.score": "Punktzahl",
  "scoring.previous": "Vorherige Punktzahl",
  "scoring.change": "Änderung",
  "scoring.decision": "Entscheidung",
  "scoring.manualOverride": "Manuelle Auswahl",
  "scoring.needsRefresh": "Aktualisierung nötig",
  "scoring.timeSensitive": "Zeitabhängig",
  "scoring.customRule": "Eigene Regel",
  "scoring.systemRule": "Systemregel",
  "scoring.rejected": "Abgelehnt",
  "scoring.refreshOne": "Punktzahl aktualisieren",
  "scoring.refreshSelected": "Punktzahlen aktualisieren",
  "scoring.refreshFailed":
    "Punktzahlen konnten nicht aktualisiert werden. Prüfe deine Auswahl und Berechtigungen.",
  "mediaFile.primary": "Primär",
  "mediaFile.additional": "Zusätzlich",
  "mediaFile.makePrimary": "Als primär festlegen",
  "mediaFile.audioCount": "{{count}} Audio",
  "mediaFile.commentary": "Kommentar",
  "mediaFile.audioDescription": "Audiodeskription",
  "mediaFile.hearingImpaired": "Für Hörgeschädigte",
  "mediaFile.program": "Programm {{id}}",
  "mediaFile.discTitle": "Wiedergabetitel der Disc",
  "mediaFile.discReviewAction": "Disc braucht Aufmerksamkeit",
  "mediaFile.discOutcomeAutomatic":
    "Titel {{id}} ({{duration}}) wird abgespielt, automatisch als längster vollständiger Titel gewählt.",
  "mediaFile.discOutcomeManual":
    "Titel {{id}} ({{duration}}) wird abgespielt, von dir gewählt. Die automatische Auswahl ist für diese Disc deaktiviert.",
  "mediaFile.discOutcomeUnselected":
    "Es konnte kein abspielbarer Titel gewählt werden. Wähle unten einen aus.",
  "mediaFile.discOutcomeIncomplete":
    "Die Untersuchung des gewählten Titels wurde nicht abgeschlossen ({{status}}). Wähle einen vollständigen Titel oder prüfe die Datei erneut.",
  "mediaFile.discChooseTitle": "Welcher Titel abgespielt werden soll",
  "mediaFile.discAutomaticCurrent": "Derzeit Titel {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} Kapitel",
  "mediaFile.discTitleAudioCount": "{{count}} Audiospur(en)",
  "mediaFile.discTitleNotSelectable": "Untersuchung {{status}}",
  "mediaFile.discTitleMissing": "Nicht mehr auf der Disc",
  "mediaFile.discPlaying": "Wird abgespielt",
  "mediaFile.discUseTitle": "Diesen Titel verwenden",
  "mediaFile.discStreamsAndChapters": "Streams und Kapitel",
  "mediaFile.discTechnicalDetails": "Technische Details",
  "mediaFile.discTitleIdentity": "Titel {{id}}",
  "mediaFile.discInspectTitles": "Streams und Kapitel der Titel untersuchen",
  "mediaFile.discAngleInventory":
    "{{count}} Blickwinkel. Die Medienuntersuchung umfasst den ersten Blickwinkel, sofern verfügbar.",
  "mediaFile.discTitleAliases": "Gleichwertige Titel-IDs: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "Die Untersuchung dieses Titels hat ihr Prüfbudget erreicht.",
  "mediaFile.discTitleStreams": "Streams des Titels",
  "mediaFile.discTitleStreamsUnknown":
    "Für diesen Titel wurden keine Stream-Metadaten gewonnen.",
  "mediaFile.discTitleChapters": "Kapitel des Titels",
  "mediaFile.discTitleChaptersUnknown":
    "Für diesen Titel wurden keine Kapitel-Metadaten gewonnen.",
  "mediaFile.discChapterIdentity": "Kapitel {{id}}",
  "mediaFile.discEpisodeMapping": "Disc-Titel Folgen zuordnen",
  "mediaFile.discMappingScope":
    "Wähle für jeden erstellten Wiedergabetitel eine Folge. Nicht zugeordnete Titel machen keine Folgen verfügbar. Die ISO bleibt eine Datei.",
  "mediaFile.discMappingSave": "Folgenzuordnungen speichern",
  "mediaFile.discMappingFailed":
    "Die Folgenzuordnungen konnten nicht gespeichert werden",
  "mediaFile.discMappingLoading": "Folgen werden geladen…",
  "mediaFile.discMappingNone": "Keine Folge",
  "mediaFile.discAutomatic": "Automatisch längster gültiger Titel",
  "mediaFile.discSaving": "Titel wird untersucht…",
  "mediaFile.discSelectionFailed":
    "Die Auswahl des Disc-Titels konnte nicht gespeichert werden",
  "mediaFile.analysisHeading": "Medienuntersuchung {{status}}",
  "mediaFile.analysisLatestInspection":
    "Letzte Untersuchung {{status}} um {{time}}",
  "mediaFile.analysisPreviousRetained":
    "Die vorherige gespeicherte Untersuchung bleibt erhalten.",
  "mediaFile.analysisNoneSaved":
    "Für diese Datei wurde keine Untersuchung gespeichert.",
  "mediaFile.analysisBudgetExhausted": "Das Untersuchungsbudget war erschöpft.",
  "mediaFile.analysisSummary":
    "Dauer {{duration}} · gesamt {{overall}} · Video {{video}}",
  "mediaFile.analysisBudgetStopped":
    "Die Untersuchung wurde an ihrem Prüfbudget beendet.",
  "mediaFile.analysisProgram": "Programm {{id}}",
  "mediaFile.analysisProgramStreams": "Streams {{ids}}",
  "mediaFile.analysisSelected": "ausgewählt",
  "mediaFile.analysisChapters": "Kapitel",
  "mediaFile.analysisAttachments": "Anhänge",
  "mediaFile.analysisUnknownType": "unbekannter Typ",
  "mediaFile.analysisBytes": "{{count}} Byte",
  "mediaFile.analysisCaptionService":
    "{{standard}}-Untertiteldienst {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "unbekannte Sprache",
  "mediaFile.streamUnknownCodec": "unbekannter Codec",
  "mediaFile.streamLanguage": "Sprache",
  "mediaFile.streamProfileLevel": "Profil / Level",
  "mediaFile.streamBitrate": "Bitrate",
  "mediaFile.streamEstimatedBitrate": "Geschätzte Bitrate",
  "mediaFile.streamDimensions": "Abmessungen",
  "mediaFile.streamPixelFormat": "Pixelformat / Tiefe",
  "mediaFile.streamFieldOrder": "Halbbildreihenfolge",
  "mediaFile.streamAspectRotation": "Seitenverhältnis / Drehung",
  "mediaFile.streamDeclaredFrameRate": "Angegebene Bildrate",
  "mediaFile.streamObservedFrameRate": "Beobachtete Bildrate",
  "mediaFile.streamVfrUnknown": "variable Bildrate unbekannt",
  "mediaFile.streamVfrObserved": "variable Bildrate beobachtet",
  "mediaFile.streamVfrNotObserved": "konstante Bildrate",
  "mediaFile.streamHdr": "HDR-Signale",
  "mediaFile.streamNoHdr": "keine",
  "mediaFile.streamColor": "Farbprimärvalenzen / Übertragung / Matrix",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Mastering-Leuchtdichte",
  "mediaFile.streamDolbyVision": "Dolby-Vision-Profil / Kompatibilität",
  "mediaFile.streamChannels": "Kanäle / Layout",
  "mediaFile.streamSampleRate": "Abtastrate / Format",
  "mediaFile.streamSampleDepth": "Sampletiefe",
  "mediaFile.streamUnknownLayout": "unbekanntes Layout",
  "mediaFile.diagnose": "Struktur-Header untersuchen",
  "mediaFile.diagnosing": "Header werden untersucht…",
  "mediaFile.diagnosticsFailed": "Diese Datei konnte nicht untersucht werden",
  "mediaFile.diagnosticsScope":
    "Begrenzte Header-Stichproben prüfen nicht jedes Paket und keine dekodierten Bild- und Audioinhalte.",
  "mediaFile.diagnosticsRead": "{{bytes}} Byte in {{milliseconds}} ms gelesen",
  "mediaFile.diagnosticsSamples":
    "{{packets}} Transportpakete und {{frames}} Frame-Header stichprobenartig geprüft",
  "mediaFile.diagnosticsCoverage": "{{percent}} % der Quellbytes untersucht",
  "mediaFile.diagnosticsRanges": "Untersuchte Bytebereiche",
  "mediaFile.diagnosticsTruncated":
    "Einige Bereiche oder Warnungen wurden weggelassen, weil das Berichtslimit erreicht war.",
  "mediaFile.subtitleCount": "{{count}} Untertitel",
  "mediaFile.delete": "Datei löschen",
  "mediaFile.markBad": "Als fehlerhaft markieren",
  "mediaFile.markBadFile": "Als fehlerhaft markieren: {{file}}",
  "mediaFile.numberedVersion": "Dateiversion {{number}}",
  "mediaFile.markBadDescription":
    "{{file}} als fehlerhaft melden. Meldungsregeln oder ein Betreiber entscheiden, was als Nächstes passiert.",
  "mediaFile.markBadOnly": "Nur als fehlerhaft markieren",
  "mediaFile.markBadOnlyHint":
    "Datei auf der Festplatte behalten und als fehlerhaft markieren, damit dieselbe Datei für diesen Titel nicht erneut importiert wird.",
  "mediaFile.markBadDeleteSearch":
    "Als fehlerhaft markieren, löschen und suchen",
  "mediaFile.markBadDeleteSearchHint":
    "Zusätzlich einen Betreiber bitten, die Datei zu löschen und nach Ersatz zu suchen.",
  "mediaFile.markBadReason": "Was stimmt mit dieser Datei nicht?",
  "mediaIssue.reasonLabel": "Grund",
  "mediaIssue.reason.corrupted": "Spielt nicht oder nur beschädigt ab",
  "mediaIssue.reason.wrongContent": "Falscher Film oder falsche Folge",
  "mediaIssue.reason.wrongLanguage": "Falsche Audiosprache",
  "mediaIssue.reason.audioOutOfSync": "Ton nicht synchron",
  "mediaIssue.reason.poorQuality":
    "Viel schlechter, als die Qualität vermuten lässt",
  "mediaIssue.reason.other": "Etwas anderes",
  "mediaFile.submitBadReport": "Meldung absenden",
  "mediaFile.markBadSubmitted": "Meldung über fehlerhafte Medien abgesendet",
  "mediaFile.markBadSubmitFailed":
    "Die Meldung konnte nicht abgesendet werden. Prüfe, ob diese Version noch verfügbar ist, und versuche es erneut.",
  "mediaIssue.reviewTitle": "Prüfung fehlerhafter Medien",
  "mediaIssue.reviewHint":
    "Die Markierung einer als fehlerhaft markierten Datei kann unter den gesperrten Releases ihres Titels aufgehoben werden.",
  "mediaIssue.library": "Bibliothek",
  "mediaIssue.reviewStatus": "Prüfstatus",
  "mediaIssue.pending": "Prüfung ausstehend",
  "mediaIssue.approved": "Angenommen",
  "mediaIssue.rejected": "Abgelehnt",
  "mediaIssue.canceled": "Abgebrochen",
  "mediaIssue.allReports": "Alle Meldungen",
  "mediaIssue.noPending":
    "In dieser Bibliothek warten keine Meldungen auf Prüfung.",
  "mediaIssue.noReports":
    "Keine Meldungen über fehlerhafte Medien in dieser Bibliothek.",
  "mediaIssue.reportsFailed":
    "Die Meldungen konnten nicht geladen werden. Aktualisiere, um es erneut zu versuchen.",
  "mediaIssue.previousPage": "Vorherige Seite",
  "mediaIssue.nextPage": "Nächste Seite",
  "mediaIssue.viewReport": "Meldung anzeigen",
  "mediaIssue.hideReport": "Meldung ausblenden",
  "mediaIssue.episodes": "Folgen",
  "mediaIssue.requestedAction": "Angeforderte Aktion",
  "mediaIssue.approvedAction": "Ausgeführte Aktion",
  "mediaIssue.executionError": "Ausführungsfehler",
  "mediaIssue.notStarted": "Keine Aktion gestartet",
  "mediaIssue.blocked": "Als fehlerhaft markiert",
  "mediaIssue.deleting": "Wird gelöscht",
  "mediaIssue.deleteFailed": "Löschen fehlgeschlagen",
  "mediaIssue.noEligibleRelease": "Kein geeignetes Ersatz-Release",
  "mediaIssue.downloadQueued": "Ersatz-Download eingereiht",
  "mediaIssue.replacementImported": "Ersatz importiert",
  "mediaIssue.searching": "Suche nach Ersatz",
  "mediaIssue.delete": "Löschen",
  "mediaIssue.deleteTitle": "Diese Datei löschen und erneut suchen?",
  "mediaIssue.deleteHint":
    "Die Datei wird als fehlerhaft markiert und gelöscht, ebenso jede im Download-Ordner verbliebene Kopie. Scryer sucht dann nach Ersatz.",
  "mediaIssue.deleteRecycleHint":
    "Die Datei wird als fehlerhaft markiert und in den Papierkorb verschoben, ebenso jede im Download-Ordner verbliebene Kopie. Scryer sucht dann nach Ersatz.",
  "mediaIssue.deletePermanentHint":
    "Der Papierkorb ist deaktiviert. Die Datei wird als fehlerhaft markiert und dauerhaft gelöscht, ebenso jede im Download-Ordner verbliebene Kopie. Scryer sucht dann nach Ersatz.",
  "mediaIssue.deleteAndSearch": "Löschen und suchen",
  "mediaIssue.markBadKeepFile": "Als fehlerhaft markieren, Datei behalten",
  "mediaIssue.markBadTitle": "Diese Datei als fehlerhaft markieren?",
  "mediaIssue.markBadHint":
    "Die Datei bleibt auf der Festplatte. Dieselbe Datei wird für diesen Titel nicht erneut importiert.",
  "mediaIssue.rejectTitle": "Diese Meldung ablehnen?",
  "mediaIssue.hardLinkedPair":
    "Diese Datei ist per Hardlink mit ihrer Kopie im Download-Ordner verbunden, beide Namen zeigen also auf dieselben Daten. Speicher wird nur frei, wenn beide Namen entfernt werden. Lösche beide Namen oder brich ab.",
  "mediaIssue.deleteBothNames": "Beide Namen löschen",
  "mediaIssue.unexpectedPreviewScope":
    "Die Vorschau bezeichnet nicht genau eine Mediendatei, daher kann diese Datei nicht gelöscht werden.",
  "mediaIssue.reviewSaved":
    "Prüfung gespeichert. Wechsle zu „Alle Meldungen“, um den Ausführungsstatus zu sehen.",
  "mediaIssue.recycleBinUnavailable":
    "Der Papierkorb ist aktiviert, kann aber nicht verwendet werden, daher wurde nichts gelöscht. Prüfe seine Einstellungen oder markiere die Datei als fehlerhaft und behalte sie.",
  "mediaIssue.remediationUnavailable":
    "Diese Meldung kommt für die gewählte Aktion nicht infrage.",
  "mediaIssue.reportedFileChanged":
    "Die gemeldete Datei stimmt nicht mehr mit der Meldung überein. Bitte um eine neue Meldung zur aktuellen Datei.",
  "mediaIssue.reject": "Ablehnen",
  "mediaIssue.rejectHint":
    "Die Datei wird nicht als fehlerhaft markiert, und auf der Festplatte ändert sich nichts.",
  "subtitle.batchProgress":
    "Untertitelsuche: {{completed}} von {{total}} verarbeitet.",
  "subtitle.batchCompleted":
    "Untertitelsuche abgeschlossen: {{downloaded}} heruntergeladen, {{warnings}} Elemente mit Warnungen.",
  "subtitle.batchRunFailed":
    "Untertitelsuche fehlgeschlagen. Prüfe die Auftragsdetails und versuche es erneut.",
  "subtitle.batchSearch": "Nach Untertiteln suchen",
  "subtitle.batchQueued": "Untertitelsuche im Hintergrund eingereiht.",
  "subtitle.batchFailed": "Untertitelsuche konnte nicht eingereiht werden.",
  "subtitle.batchSelectionInvalid":
    "Wähle zwischen einer und 1000 Folgen derselben Serie.",
  "subtitle.batchLanguagesRequired":
    "Konfiguriere die gewünschten Untertitelsprachen vor der Suche.",
  "subtitle.batchAlreadyRunning":
    "Es läuft bereits ein Untertitel-Stapel für Folgen.",
  "subtitle.search": "Untertitel suchen",
  "subtitle.searching": "Suche…",
  "subtitle.download": "Herunterladen",
  "subtitle.downloading": "Herunterladen...",
  "subtitle.noResults": "Keine Untertitel gefunden",
  "subtitle.score": "Ergebnis",
  "subtitle.scoreWithValue": "Ergebnis: {{score}}",
  "subtitle.hearingImpaired": "Hörgeschädigt",
  "subtitle.forced": "Erzwungen",
  "subtitle.aiTranslated": "KI-übersetzt",
  "subtitle.machineTranslated": "Maschinell übersetzt",
  "subtitle.external": "Extern",
  "subtitle.manualSearch": "Manuelle Suche",
  "subtitle.providersRequiredTitle": "Untertitelanbieter erforderlich",
  "subtitle.providersRequiredBody":
    "Füge mindestens einen Untertitelanbieter hinzu und aktiviere ihn, bevor du nach Untertiteln suchst.",
  "subtitle.providersRequiredAction": "Untertitelanbieter öffnen",
  "subtitle.providerUnavailableTitle": "Untertitel-Dienst nicht verfügbar",
  "subtitle.providerUnavailableBody":
    "Der Untertitel-Dienst ist für diese Datei derzeit nicht verfügbar.",
  "subtitle.subtitlesDisabledTitle": "Untertitel-Downloads sind deaktiviert",
  "subtitle.subtitlesDisabledBody":
    "Aktiviere Untertitel-Downloads in den Untertiteleinstellungen, bevor du nach Untertiteln suchst.",
  "subtitle.blocklist": "Sperrliste",
  "subtitle.blocklisted": "Untertitel zur Sperrliste hinzugefügt",
  "subtitle.deleted": "Untertitel gelöscht",
  "subtitle.onDisk": "Auf Datenträger",
  "subtitle.releaseInfo": "Veröffentlichung",
  "subtitle.provider": "Anbieter",
  "subtitle.flags": "Merkmale",
  "subtitle.synced": "Synchronisiert",
  "settings.fillerPolicyLabel": "Filler-Episoden-Richtlinie",
  "settings.fillerPolicyDownloadAll": "Alle Episoden herunterladen",
  "settings.fillerPolicySkipFiller": "Filler-Episoden überspringen",
  "settings.recapPolicyLabel": "Recap-Episoden-Richtlinie",
  "settings.recapPolicyDownloadAll": "Alle Episoden herunterladen",
  "settings.recapPolicySkipRecap": "Recap-Episoden überspringen",
  "settings.releaseNumberingLabel": "Release-Nummerierung",
  "settings.releaseNumberingAuto": "Automatisch",
  "settings.releaseNumberingOfficial": "Offizielle Reihenfolge",
  "settings.releaseNumberingAlternate": "Alternative Reihenfolge",
  "settings.releaseNumberingDvd": "DVD-Reihenfolge",
  "settings.releaseNumberingHelper":
    "Wie Folgennummern in Release-Namen gelesen werden.",
  "settings.libraryNumberingLabel": "Bibliotheksnummerierung",
  "settings.libraryNumberingOfficial": "Offizielle Staffeln",
  "settings.libraryNumberingCommunity": "Community-Staffeln",
  "settings.libraryNumberingSameAsOfficial":
    "Für diese Serie gleich wie offiziell",
  "settings.libraryNumberingSwitchTitle":
    "Dateien für die neue Bibliotheksnummerierung umbenennen",
  "settings.libraryNumberingSwitched": "Bibliotheksnummerierung geändert",
  "settings.monitorSpecialsLabel": "Specials und OVAs überwachen",
  "settings.monitorSpecialsDescription":
    "Spezial-Episoden und OVAs beim Hinzufügen von Anime automatisch überwachen",
  "settings.interSeasonMoviesLabel": "Inter-Saison-Filme",
  "settings.interSeasonMoviesDescription":
    "Narrative Einträge für kanonische Filme zwischen Staffeln erstellen",
  "settings.monitorFillerMoviesLabel": "Überwachen Sie Füllfilme",
  "settings.monitorFillerMoviesDescription":
    "Als Füllmaterial eingestufte Filme in die Download-Warteschlange aufnehmen",
  "settings.importModeLabel": "Importmodus",
  "settings.importModeDescription":
    "Wähle, ob Scryer die Datei auf der Download-Seite behält oder sie nach einem geprüften Bibliotheksimport entfernt.",
  "settings.importModeHardlinkCopy": "Hardlink / Kopieren",
  "settings.importModeMove": "Verschieben",
  "settings.setPermissionsLinuxLabel": "Unix-Berechtigungen setzen",
  "settings.setPermissionsLinuxDescription":
    "Konfigurierten Dateimodus und Gruppe bei Unix-Importen anwenden. Numerische Gruppen werden als GIDs behandelt.",
  "settings.fileChmodLabel": "Datei-chmod",
  "settings.folderChmodLabel": "Ordner-chmod",
  "settings.chownGroupLabel": "Besitzergruppe",
  "settings.fileChmodDeriveFromFolder": "Aus Ordner-chmod ableiten",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Besitzer schreiben, alle anderen lesen",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Besitzer & Gruppe schreiben, andere lesen",
  "settings.chmodPresetOwnerGroupWrite": "Besitzer & Gruppe schreiben",
  "settings.chmodPresetOwnerWriteGroupRead": "Besitzer schreiben, Gruppe lesen",
  "settings.chmodPresetEveryoneWrite": "Alle schreiben",
  "settings.chmodPresetCustom": "Benutzerdefiniert",
  "settings.sidecarFilesTitle": "Sidecar-Dateien",
  "settings.libraryFullHashBackfillTitle": "Hashing im Hintergrund",
  "settings.libraryFullHashBackfillLabel": "Dateien nachts hashen",
  "settings.libraryFullHashBackfillDescription":
    "Liest jede Datei dieser Bibliothek einmal über Nacht, um ihren vollständigen Inhalts-Hash zu speichern. Schalte dies für Bibliotheken auf Festplatten aus, die du im Ruhezustand hältst; der Hash einer Datei wird dann nur gelesen, wenn ein Verschieben, Import oder eine Prüfung ihn braucht.",
  "settings.libraryFullHashBackfillDisableTitle":
    "Nächtliches Hashing ausschalten?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Wenn du dies deaktivierst, kann Scryer weniger gut sicherstellen, dass bestimmte Dateiverschiebungen zu 100 % sicher sind.",
  "settings.libraryFullHashBackfillDisableConfirm": "Ausschalten",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Nächtliches Hashing für diese Bibliothek eingeschaltet.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Nächtliches Hashing für diese Bibliothek ausgeschaltet.",
  "settings.identityStorageTitle": "Identität & Speicher",
  "settings.mediaProfilesTitle": "Medienprofile",
  "settings.mediaProfilesHelp":
    "Belasse „Katalogstandard übernehmen“, um dem Katalog zu folgen, oder überschreibe es je Bibliothek. Der aufgelöste Wert wird unter jedem Steuerelement angezeigt.",
  "settings.importBehaviorTitle": "Importverhalten",
  "settings.libraryUnsavedChanges": "Ungespeicherte Änderungen",
  "settings.nfoWriteOnImportLabel": "NFO beim Import schreiben",
  "settings.nfoWriteOnImportDescription":
    "Kodi/Jellyfin/Emby-kompatible .nfo-Metadaten-Dateien neben importierten Medien schreiben; eine vorhandene .nfo-Datei wird nie überschrieben",
  "settings.plexmatchWriteOnImportLabel": ".plexmatch beim Import schreiben",
  "settings.plexmatchWriteOnImportDescription":
    "Plex-Hinweisdateien für genaue Serienzuordnung ohne Namensraten schreiben",
  "settings.minAvailabilityLabel": "Mindestverfügbarkeit",
  "settings.minAvailability.default": "Bibliotheksstandard verwenden",
  "settings.minAvailability.announced": "Angekündigt",
  "settings.minAvailability.in_cinemas": "Im Kino",
  "settings.minAvailability.released": "Veröffentlicht",
  "status.titleRequired": "Titel ist erforderlich.",
  "status.facetRequired": "Typ ist erforderlich.",
  "status.catalogAddSuccess": "{{name}} zum Katalog hinzugefügt.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} zum Katalog hinzugefügt. Automatische Suche eingereiht.",
  "status.requestSubmitted": "Anfrage für {{name}} gesendet.",
  "status.queueSuccess": "{{name}} in Warteschlange gestellt",
  "status.primaryMovieFileUpdated": "Primäre Filmdatei aktualisiert",
  "status.blocklistEntryCleared": "Gesperrtes Release entfernt",
  "status.episodeFilesDeleteQueued":
    "Löschen von {{count}} Folgendateien eingereiht",
  "status.episodeFilesDeleted": "{{count}} Folgendateien gelöscht",
  "status.mediaFileDeleteQueued": "Löschen der Mediendatei eingereiht",
  "status.mediaFileDeleted": "Mediendatei gelöscht",
  "status.queuedLatest": "Neuestes Release für {{name}} abgerufen",
  "status.nothingFound": "Keine Ergebnisse gefunden.",
  "status.searchingTvdb": 'Suche TVDB-Metadaten für "{{query}}".',
  "status.foundTvdb": "{{count}} TVDB-Ergebnis(se) gefunden.",
  "status.foundNzb": "{{count}} NZBGeek-Ergebnis(se) gefunden.",
  "status.renamePreviewGenerated":
    "Umbenennungs-Vorschau bereit: {{renamable}} von {{total}} Datei(en) kann/können umbenannt werden.",
  "status.renameQueued":
    "Umbenennung läuft im Hintergrund; der Fortschritt erscheint unter Aktivität.",
  "status.releaseMissingCandidateToken":
    "Für die ausgewählte Veröffentlichung fehlt ein verifiziertes Candidate-Token.",
  "status.searchResultsExpired":
    "Suchergebnisse abgelaufen, bitte erneut suchen",
  "status.deleteCatalogConfirm":
    "{{name}} aus dem Katalog entfernen? Verwende die Option unten, um auch lokale Dateien zu löschen.",
  "status.bulkMonitorSuccess": "{{count}} Titel überwacht.",
  "status.bulkMonitorPartial":
    "{{count}} Titel überwacht; {{failed}} fehlgeschlagen.",
  "status.bulkMonitorFailed":
    "Ausgewählte Titel konnten nicht überwacht werden.",
  "status.bulkUnmonitorSuccess": "Überwachung für {{count}} Titel aufgehoben.",
  "status.bulkUnmonitorPartial":
    "Überwachung für {{count}} Titel aufgehoben; {{failed}} fehlgeschlagen.",
  "status.bulkUnmonitorFailed":
    "Überwachung der ausgewählten Titel konnte nicht aufgehoben werden.",
  "status.bulkTitleUpdateSuccess": "{{count}} Titel aktualisiert.",
  "status.bulkTitleUpdatePartial":
    "{{count}} Titel aktualisiert; {{failed}} fehlgeschlagen.",
  "status.bulkTitleUpdateFailed":
    "Ausgewählte Titel konnten nicht aktualisiert werden.",
  "status.bulkDeletePreviewFailed":
    "Löschvorschau für {{failed}} ausgewählte Titel konnte nicht vorbereitet werden.",
  "status.bulkTitleDeleteFailed":
    "Ausgewählte Titel konnten nicht gelöscht werden.",
  "status.bulkRenamePreviewFailed":
    "Umbenennungsvorschau für {{failed}} Titel fehlgeschlagen.",
  "status.bulkRenameFailed":
    "Ausgewählte Titel konnten nicht umbenannt werden.",
  "status.bulkRenameQueued":
    "{{count}} Titel werden im Hintergrund umbenannt; der Fortschritt erscheint unter Aktivität.",
  "status.bulkRenameForbidden":
    "Du hast nicht in jeder ausgewählten Bibliothek die Berechtigung, Titel umzubenennen.",
  "status.titleMatchUpdated": "Aktualisierte Übereinstimmung für {{name}}.",
  "status.languageChanged": "Oberflächensprache auf {{language}} gesetzt.",
  "status.languageSaveFailed":
    "Die Sprache konnte nicht in deinem Profil gespeichert werden; andere Browser behalten ihre aktuelle Sprache.",
  "status.catalogViewSaveFailed":
    "Dieses Layout konnte nicht in deinem Profil gespeichert werden; es gilt nur in diesem Browser.",
  "status.editingIndexer": "Indexer {{name}} bearbeiten",
  "status.editingDownloadClient": "Download-Client {{name}} bearbeiten",
  "status.editingSubtitleProvider":
    "Untertitelanbieter {{name}} wird bearbeitet",
  "status.deletingUser": "Benutzer {{name}} löschen?",
  "status.deletingUserListsWarning":
    "Die Listen, denen dieser Benutzer folgt, und ihr Synchronisierungsverlauf werden ebenfalls gelöscht.",
  "status.userDeleted": "Benutzer {{name}} gelöscht.",
  "status.userLoginEnabled": "Anmeldung für {{name}} aktiviert.",
  "status.userLoginDisabled": "Anmeldung für {{name}} deaktiviert.",
  "status.deletingIndexer": "Indexer {{name}} löschen?",
  "status.deletingSubtitleProvider": "Untertitelanbieter {{name}} löschen?",
  "status.userRequired": "Benutzername und Passwort sind erforderlich.",
  "status.passwordRequired": "Passwort ist erforderlich.",
  "status.failedToCreate": "Erstellen des Elements fehlgeschlagen.",
  "status.failedToDelete": "Löschen des Elements fehlgeschlagen.",
  "status.failedToLoad": "Laden der Daten fehlgeschlagen.",
  "status.failedToUpdate": "Aktualisieren des Elements fehlgeschlagen.",
  "status.managePermissionsRequired":
    "Zum Bearbeiten von Berechtigungen ist „Berechtigungen verwalten“ erforderlich.",
  "status.indexerCreated": "Indexer gespeichert.",
  "status.indexerUpdated": "Indexer aktualisiert.",
  "status.indexerSynced": "Von {{name}} verwaltete Indexer synchronisiert.",
  "status.mismatchRecoveryQueued":
    "{{count}} Einträge für die Wiederherstellung von Fehlzuordnungen in die Warteschlange gestellt.",
  "status.titleScanSuccess":
    "Scan abgeschlossen. {{imported}} importiert, {{skipped}} übersprungen, {{unmatched}} nicht zugeordnet.",
  "status.titleMonitoringEnabled": "Titelüberwachung aktiviert.",
  "status.titleMonitoringDisabled": "Titelüberwachung deaktiviert.",
  "status.indexerDeleted": "Indexer {{name}} gelöscht.",
  "plugins.failure.invalidConfig":
    "Das Plugin kann diese Einstellungen nicht verwenden. Prüfe sie und versuche es erneut.",
  "plugins.failure.authFailed":
    "Der Dienst hat die Anmeldedaten abgelehnt. Prüfe den API-Schlüssel, den Benutzernamen oder das Passwort.",
  "plugins.failure.rateLimited":
    "Der Dienst hat Scryer gebeten, langsamer zu werden. Versuche es in Kürze erneut.",
  "plugins.failure.upstreamUnavailable":
    "Der Dienst war nicht erreichbar oder hat nicht geantwortet. Prüfe die Adresse und versuche es erneut.",
  "plugins.failure.unsupported": "Das Plugin unterstützt das nicht.",
  "plugins.failure.temporary":
    "Beim Plugin ist ein vorübergehendes Problem aufgetreten. Versuche es in Kürze erneut.",
  "plugins.failure.permanent":
    "Das Plugin konnte diese Anfrage nicht ausführen. Ein erneuter Versuch hilft erst, wenn sich etwas ändert.",
  "plugins.failure.hostFailure":
    "Das Plugin wurde unerwartet beendet. Details stehen im Scryer-Protokoll.",
  "plugins.failure.timedOut":
    "Das Plugin hat zu lange für eine Antwort gebraucht.",
  "plugins.failure.resourceLimit": "Dem Plugin ist der Speicher ausgegangen.",
  "plugins.failure.withDetail": "{{reason}} Details: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "Der Dienst hat den Benutzernamen oder das Passwort abgelehnt. Prüfe beides und versuche es erneut.",
  "plugins.failure.invalidApiKey":
    "Der Dienst hat den API-Schlüssel abgelehnt. Prüfe den Schlüssel und versuche es erneut.",
  "plugins.failure.invalidPasskey":
    "Der Dienst hat den Passkey abgelehnt. Prüfe den Passkey und versuche es erneut.",
  "plugins.failure.invalidCookie":
    "Der Dienst hat das Sitzungscookie abgelehnt. Kopiere ein neues Cookie aus deinem Browser und versuche es erneut.",
  "plugins.failure.captchaRequired":
    "Der Dienst verlangt ein CAPTCHA. Melde dich einmal auf seiner Website an und versuche es dann erneut.",
  "plugins.failure.twoFactorRequired":
    "Der Dienst verlangt für diese Anmeldung einen Zwei-Faktor-Code. Verwende stattdessen einen API-Schlüssel oder ein App-Passwort.",
  "plugins.failure.accountBanned":
    "Der Dienst hat dieses Konto gesperrt. Wende dich an den Dienst, um das zu klären.",
  "plugins.failure.accountDisabled":
    "Der Dienst hat dieses Konto deaktiviert. Prüfe das Konto auf der Website des Dienstes.",
  "plugins.failure.endpointNotFound":
    "Unter dieser Adresse wurde der Dienst nicht gefunden. Prüfe die URL und den Basispfad.",
  "plugins.failure.tlsError":
    "Die sichere Verbindung zum Dienst ist fehlgeschlagen. Prüfe die Adresse und ihr Zertifikat.",
  "plugins.failure.invalidResponse":
    "Der Dienst hat eine Antwort gesendet, die das Plugin nicht lesen konnte. Prüfe, ob die Adresse auf den richtigen Dienst zeigt.",
  "plugins.failure.quotaExceeded":
    "Das Konto hat sein Kontingent beim Dienst aufgebraucht. Warte, bis es zurückgesetzt wird, oder erhöhe das Limit.",
  "plugins.failure.itemNotFound": "Der Dienst hat dieses Element nicht mehr.",
  "plugins.failure.downloadRejected":
    "Der Download-Client hat diesen Download abgelehnt.",
  "plugins.failure.pathNotWritable":
    "Das Plugin konnte nicht in den konfigurierten Ordner schreiben. Prüfe, ob er existiert und beschreibbar ist.",
  "plugins.failure.unknown": "Das Plugin hat ein Problem gemeldet: {{code}}.",
  "status.testingIndexerConnection": "Verbindung wird getestet…",
  "status.indexerConnectionTestPassed": "Indexer-Verbindungstest bestanden.",
  "status.indexerConnectionTestFailed":
    "Indexer-Verbindungstest fehlgeschlagen.",
  "status.testingSubtitleProviderConnection":
    "Verbindung zum Untertitelanbieter wird getestet…",
  "status.subtitleProviderConnectionTestPassed":
    "Verbindungstest zum Untertitelanbieter erfolgreich.",
  "status.subtitleProviderConnectionTestFailed":
    "Verbindungstest zum Untertitelanbieter fehlgeschlagen.",
  "status.ruleCreated": "Regel gespeichert.",
  "status.ruleUpdated": "Regel aktualisiert.",
  "status.ruleDeleted": "Regel {{name}} gelöscht.",
  "status.ruleToggled": "Regel {{name}} {{state}}.",
  "status.editingRule": "Regel {{name}} bearbeiten",
  "status.deletingRule": "Regel {{name}} löschen?",
  "status.mediaServerCreated": "Medienserver-Verbindung gespeichert.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Medienserver-Verbindung gespeichert, aber diese Abonnements für Bibliotheksaktualisierungen wurden nicht erstellt: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Medienserver-Verbindung aktualisiert.",
  "status.mediaServerDeleted": "Medienserver {{name}} gelöscht.",
  "status.plexServersDiscovered": "Plex-Server geladen.",
  "status.editingMediaServer": "Medienserver {{name}} wird bearbeitet",
  "status.deletingMediaServer": "Medienserver {{name}} löschen?",
  "status.testingMediaServerConnection":
    "Verbindung zu {{server}} wird getestet…",
  "status.mediaServerConnectionTestPassed":
    "Verbindungstest zu {{server}} erfolgreich.",
  "status.mediaServerConnectionTestFailed":
    "Verbindungstest zu {{server}} fehlgeschlagen.",
  "status.downloadClientCreated": "Download-Client gespeichert.",
  "status.downloadClientUpdated": "Download-Client aktualisiert.",
  "status.downloadClientDeletedWithMappings":
    "Download-Client {{name}} gelöscht. {{count}} Indexer auf „Automatisch“ zurückgesetzt.",
  "status.indexerDownloadClientMappingSaving":
    "Download-Client-Routing wird gespeichert…",
  "status.indexerDownloadClientMappingSaved":
    "Download-Client-Routing für {{name}} gespeichert.",
  "status.testingDownloadClient": "{{client}}-Verbindung wird getestet…",
  "status.downloadClientConnectionTestPassed":
    "{{client}}-Verbindungstest bestanden.",
  "status.downloadClientConnectionTestFailed":
    "{{client}}-Verbindungstest fehlgeschlagen.",
  "status.autoSearchNoCandidates":
    "Kein Release für {{name}} gefunden: kein Indexer hat einen Kandidaten geliefert. Prüfe die Indexer-Routing-Kategorien und den Indexer-Status.",
  "status.autoSearchAllRejected":
    "Kein Release für {{name}} gefunden: Die automatische Suche hat alle {{count}} Kandidaten abgelehnt. {{reasons}}",
  "status.queueFailed": "Warteschlangen-Operation fehlgeschlagen.",
  "status.grabFailed": "Der Grab ist fehlgeschlagen.",
  "status.grabResultUnavailable":
    "Der Grab ist abgeschlossen, sein Ergebnis ist aber nicht mehr verfügbar. Prüfe die Download-Warteschlange.",
  "status.grabOutcomeUnknown":
    "Der Grab konnte nicht bis zum Ende verfolgt werden. Prüfe die Download-Warteschlange.",
  "status.apiError": "Anfrage fehlgeschlagen",
  "status.permissionDenied": "Du hast keine Berechtigung für diese Aktion.",
  "user.created": "Benutzer {{name}} erstellt.",
  "user.permissionsUpdated": "Berechtigungen für {{name}} aktualisiert.",
  "user.passwordUpdated": "Passwort für {{name}} aktualisiert.",
  "user.mfaReset": "Authentifizierungsfaktoren für {{name}} zurückgesetzt.",
  "profile.accountInfo": "Konto",
  "profile.appearance": "Darstellung",
  "profile.facetVisibility": "Medientypen",
  "profile.facetVisibilityDescription":
    "Wähle, welche Medientypen in Navigation, Entdecken, Suche und Auswahlfeldern erscheinen. Titel, die du bereits hast, bleiben erreichbar.",
  "profile.facetVisibilityLastVisible":
    "Mindestens ein Medientyp muss sichtbar bleiben.",
  "profile.facetVisibilityDisabledByAdmin":
    "Ein Administrator hat diesen Medientyp für alle deaktiviert.",
  "profile.facetVisibilitySaved": "Medientyp-Einstellung gespeichert.",
  "profile.appearanceDescription":
    "Passe an, wie Scryer für dein Konto aussieht.",
  "profile.highlightColor": "Akzentfarbe",
  "profile.highlightColorHelp":
    "Wird für Auswahl, aktive Navigation, Badges und primäre Aktionen verwendet.",
  "profile.highlightColorCustom": "Eigene Farbe",
  "profile.highlightColorModel": "Farbmodell",
  "profile.highlightColorApply": "Farbe anwenden",
  "profile.highlightColorCancel": "Abbrechen",
  "profile.highlightColorSaved": "Akzentfarbe aktualisiert.",
  "profile.highlightColorSaveFailed":
    "Akzentfarbe konnte nicht aktualisiert werden.",
  "color.indigo": "Indigo",
  "color.violet": "Violett",
  "color.sky": "Himmelblau",
  "color.teal": "Petrol",
  "color.emerald": "Smaragd",
  "color.green": "Grün",
  "color.cyan": "Cyan",
  "color.rose": "Rosé",
  "color.red": "Rot",
  "color.fuchsia": "Fuchsia",
  "profile.changePassword": "Passwort ändern",
  "profile.currentPassword": "Aktuelles Passwort",
  "profile.newPassword": "Neues Passwort",
  "profile.confirmPassword": "Passwort bestätigen",
  "profile.passwordMismatch": "Passwörter stimmen nicht überein",
  "profile.passwordUpdated": "Passwort erfolgreich aktualisiert.",
  "profile.passkeys": "Passkeys",
  "profile.passkeysDescription":
    "Füge Passkeys hinzu oder entferne sie, um dich auf deinen Geräten schneller anzumelden.",
  "profile.passkeyAdd": "Passkey hinzufügen",
  "profile.passkeyAdding": "Passkey wird hinzugefügt…",
  "profile.passkeyLabel": "Passkey",
  "profile.passkeyCreatedAt": "Erstellt",
  "profile.passkeyLastUsedAt": "Zuletzt verwendet",
  "profile.passkeyNeverUsed": "Nie verwendet",
  "profile.passkeyAdded": "Passkey hinzugefügt.",
  "profile.passkeyDeleted": "Passkey gelöscht.",
  "profile.passkeyDeleteConfirmTitle": "Passkey löschen?",
  "profile.passkeyDeleteConfirmDescription":
    "Mit diesem Passkey kannst du dich dann nicht mehr bei deinem Konto anmelden.",
  "profile.passkeyDeleteFailed": "Passkey konnte nicht gelöscht werden.",
  "profile.passkeyOperationFailed": "Passkey-Anfrage fehlgeschlagen.",
  "profile.totp": "Authenticator-App",
  "profile.totpDescription":
    "Verwende einen Einmalcode aus 1Password oder einem anderen Authenticator für die zusätzliche Bestätigung.",
  "profile.totpStartEnrollment": "Authenticator einrichten",
  "profile.totpOpenSetupLink": "Einrichtungslink öffnen",
  "profile.totpSecret": "Einrichtungsschlüssel",
  "profile.totpCode": "Einmalcode",
  "profile.totpVerifyAndEnable": "Bestätigen und aktivieren",
  "profile.totpEnabled": "Authenticator-App aktiviert.",
  "profile.totpDisabled": "Authenticator-App getrennt.",
  "profile.totpEnabledAt": "Aktiviert",
  "profile.totpLastUsedAt": "Zuletzt verwendet",
  "profile.totpRecoveryRemaining": "Verbleibende Wiederherstellungscodes",
  "profile.totpRecoveryCodes": "Wiederherstellungscodes",
  "profile.totpActionDescription":
    "Gib einen Authenticator-Code ein, um diesen Authenticator zu verwalten.",
  "profile.totpDisable": "Authenticator trennen",
  "profile.totpRegenerateRecoveryCodes": "Neue Wiederherstellungscodes",
  "profile.totpRecoveryCodesRegenerated":
    "Wiederherstellungscodes neu erzeugt.",
  "profile.totpOperationFailed": "Authenticator-Anfrage fehlgeschlagen.",
  "profile.linkedAccountsEmpty": "Noch keine externen Konten verknüpft.",
  "profile.linkedAccountsLoadFailed":
    "Verknüpfte Konten konnten nicht geladen werden.",
  "profile.linkAccountLoadFailed":
    "Verknüpfungsoptionen konnten nicht geladen werden.",
  "profile.linkedAccountConnection": "Verbindung",
  "profile.linkedAccountUnknownConnection": "Unbekannte Verbindung",
  "profile.linkedAccountStatus": "Status",
  "profile.linkJellyfinAccount": "Jellyfin / Silo verknüpfen",
  "profile.linkPlexAccount": "Plex verknüpfen",
  "profile.linkAccountConnection": "Verbindung",
  "profile.linkAccountUsername": "Benutzername",
  "profile.linkAccountChooseAccount": "Konto auswählen",
  "profile.linkAccountAlreadyLinked": "{{username}} (bereits verknüpft)",
  "profile.linkAccountPassword": "Passwort",
  "profile.linkAccountPasswordlessHint":
    "Leer lassen, wenn dieses Jellyfin-Konto kein Passwort hat. Konten ohne Passwort können verknüpft, aber nicht zur Anmeldung bei Scryer verwendet werden.",
  "profile.linkAccountSubmit": "Konto verknüpfen",
  "profile.linkAccountCancel": "Abbrechen",
  "profile.linkAccountNoConnections": "Keine geeignete Verbindung verfügbar.",
  "profile.linkAccountLinked": "Externes Konto verknüpft.",
  "profile.linkAccountFailed": "Externes Konto konnte nicht verknüpft werden.",
  "profile.signInWithPlexToLink": "Mit Plex anmelden",
  "profile.unlinkAccount": "Trennen",
  "profile.linkedAccountUnlinked": "Verknüpftes Konto entfernt.",
  "profile.linkedAccountUnlinkFailed": "Konto konnte nicht getrennt werden.",
  "auth.signIn": "Anmelden",
  "auth.signingIn": "Anmeldung läuft…",
  "auth.username": "Benutzername",
  "auth.password": "Passwort",
  "auth.totpCode": "Einmalcode",
  "auth.signInFailedGeneric":
    "Anmeldung fehlgeschlagen. Prüfe deine Anmeldedaten und versuche es erneut.",
  "auth.signInRateLimited":
    "Zu viele Anmeldeversuche. Bitte warte einen Moment und versuche es erneut.",
  "auth.signInWithScryerPassword": "Mit Scryer-Passwort anmelden",
  "auth.signInWithJellyfin": "Mit Jellyfin / Silo anmelden",
  "auth.jellyfinFailed": "Jellyfin-Anmeldung fehlgeschlagen.",
  "auth.signInWithPlex": "Mit Plex anmelden",
  "auth.plexFailed": "Plex-Anmeldung fehlgeschlagen.",
  "auth.plexPinFlowPending": "Schließe die Anmeldung im Plex-Fenster ab.",
  "auth.passkeySigningIn": "Anmeldung mit Passkey…",
  "auth.passkeyUnsupported": "Dieser Browser unterstützt keine Passkeys.",
  "auth.passkeyCancelled": "Die Passkey-Anfrage wurde abgebrochen.",
  "auth.totpCodeRequired":
    "Gib deinen Scryer-Einmalcode ein, um die Anmeldung abzuschließen.",
  "auth.mfaSetupTitle": "Scryer-MFA einrichten",
  "auth.mfaSetupDescription":
    "Deine Anmeldung hat funktioniert. Richte jetzt Scryer-Einmalcodes ein, damit künftige Anmeldungen bestätigt werden können.",
  "auth.mfaSetupStartFailed": "MFA-Einrichtung konnte nicht gestartet werden.",
  "auth.mfaSetupCompleteFailed":
    "MFA-Einrichtung konnte nicht abgeschlossen werden.",
  "auth.mfaSetupCancel": "Zurück zur Anmeldung",
  "auth.mfaRecoveryCodesDescription":
    "Bewahre diese Wiederherstellungscodes sicher auf. Jeder Code kann einmal verwendet werden, wenn du keinen Zugriff auf deinen Authenticator hast.",
  "auth.continue": "Weiter",
  "auth.logoutButton": "Abmelden",
  "nav.wanted": "Gesucht",
  "wanted.title": "Gesuchte Elemente",
  "wanted.refreshing": "Wird aktualisiert…",
  "wanted.filterTitle": "Titelfilter",
  "wanted.filterTitlePlaceholder": "Titel filtern…",
  "wanted.colLatestDecision": "Letzte Entscheidung",
  "wanted.totalCount": "{{count}} Elemente",
  "wanted.colTitle": "Titel",
  "wanted.colType": "Typ",
  "wanted.colStatus": "Status",
  "wanted.colConvergence": "Konvergenz",
  "wanted.colLastSearch": "Letzte Suche",
  "wanted.colIndexers": "Indexer",
  "wanted.convergence.searching": "Suche {{covered}}/{{routed}}",
  "wanted.convergence.converged": "RSS-Überwachung",
  "wanted.convergence.convergedHint":
    "Alle Indexer durchsucht — neue Releases kommen über RSS. Zum erneuten Prüfen eine Suche starten.",
  "wanted.convergence.deferred": "Wartet auf Indexer-Kontingent",
  "wanted.convergence.deferredHint":
    "Alle verbleibenden Indexer sind in Abkühlung oder ohne Kontingent; die Suche wird automatisch fortgesetzt.",
  "wanted.convergence.queuedHot": "Wartend · aktuell",
  "wanted.convergence.queuedCold": "Wartend · Longtail",
  "wanted.searchJobStarted": "Suche gestartet.",
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} Suchschritte abgeschlossen. {{title}}",
  "wanted.searchNoEligibleWork":
    "Keine überwachten Elemente müssen heruntergeladen oder verbessert werden.",
  "wanted.searchNoAcceptableReleases":
    "Suche abgeschlossen; keine akzeptablen Releases gefunden.",
  "wanted.searchSnapshotMissing":
    "Die Suchantwort war unvollständig. Prüfe die Aktivität, bevor du es erneut versuchst.",
  "wanted.searchInvalidSeason":
    "Diese Staffel konnte nicht identifiziert werden. Aktualisiere den Titel und versuche es erneut.",
  "wanted.searchJobComplete":
    "Suche abgeschlossen: {{processed}} durchsucht, {{grabbed}} geholt, {{failed}} fehlgeschlagen.",
  "wanted.searchJobCancelled":
    "Suche nach {{processed}} Einträgen abgebrochen; {{grabbed}} geholt.",
  "wanted.colPhase": "Phase",
  "wanted.colScore": "Punktzahl",
  "wanted.searchNow": "Jetzt suchen",
  "wanted.pause": "Pausieren",
  "wanted.resume": "Fortsetzen",
  "wanted.actionRecoverMismatch": "Abweichung beheben",
  "wanted.status.wanted": "Gesucht",
  "wanted.status.grabbed": "Geholt",
  "wanted.status.completed": "Abgeschlossen",
  "wanted.status.paused": "Pausiert",
  "wanted.type.movie": "Film",
  "wanted.type.episode": "Folge",
  "wanted.type.seriesMovie": "Serienfilm",
  "wanted.decision.eligible": "Geeignet",
  "wanted.decision.titleMismatch": "Titel stimmt nicht überein",
  "wanted.decision.titleYearMismatch": "Anderes Jahr",
  "wanted.decision.episodicReleaseForMovie": "Folgen, kein Film",
  "wanted.decision.episodeMismatch": "Folge stimmt nicht überein",
  "wanted.decision.categoryMismatch": "Kategorie stimmt nicht überein",
  "wanted.decision.ambiguousIdentity": "Mehrdeutige Identität",
  "wanted.decision.qualityBlocked": "Durch Qualität blockiert",
  "wanted.decision.episodeAvailabilityBlocked":
    "Wartet auf Ausstrahlungstermin",
  "wanted.decision.minimumSeeders": "Zu wenige Seeder",
  "wanted.decision.packBelowMissingThreshold":
    "Paket unter der Fehlend-Schwelle",
  "wanted.decision.packForSingleEpisode": "Paket für eine einzelne Folge",
  "wanted.decision.upgradeRejected": "Upgrade abgelehnt",
  "wanted.decision.pendingDelay": "Verzögerung ausstehend",
  "wanted.decision.alreadyActive": "Bereits aktiv",
  "wanted.decision.queuedItemBlocksUpgrade":
    "Wartet auf den aktuellen Download",
  "wanted.decision.acceptInitial": "Erstannahme",
  "wanted.decision.acceptUpgrade": "Upgrade annehmen",
  "wanted.decision.rejectInsufficientDelta": "Zu geringe Differenz",
  "wanted.decision.rejectCooldown": "Abklingzeit",
  "wanted.decision.rejectNotAllowed": "Nicht erlaubt",
  "wanted.loadingDecisions": "Release-Entscheidungen werden geladen…",
  "wanted.noDecisions": "Noch keine Release-Entscheidungen aufgezeichnet.",
  "wanted.noItems": "Keine gesuchten Elemente gefunden.",
  "wanted.context.movie": "Film gesuchter Artikel",
  "wanted.context.episode": "Episode gesuchter Artikel",
  "wanted.context.seasonEpisode":
    "Staffel {{seasonNumber}} Episode gesuchter Artikel",
  "wanted.context.seriesMovie": "Serienfilm gesuchter Artikel",
  "wanted.prev": "Zurück",
  "wanted.next": "Weiter",
  "wanted.timeNow": "jetzt",
  "wanted.timeHoursMinutes": "{{hours}}h {{minutes}}m",
  "wanted.timeMinutes": "{{minutes}}m",
  "wanted.decRelease": "Veröffentlichung",
  "wanted.decDecision": "Entscheidung",
  "wanted.decScore": "Punktzahl",
  "wanted.decDelta": "Delta",
  "wanted.decSize": "Größe",
  "wanted.decDate": "Datum",
  "wanted.scoreBreakdown": "Aufschlüsselung der Bewertung",
  "wanted.tabWanted": "Gesuchte Elemente",
  "wanted.tabCutoff": "Schwelle nicht erreicht",
  "wanted.tabWaiting": "Wartet auf Verfügbarkeit",
  "waiting.title": "Wartet auf Verfügbarkeit",
  "waiting.noItems": "Keine überwachten Filme warten auf ihre Verfügbarkeit.",
  "cutoff.title": "Upgrades",
  "cutoff.searchAll": "Alle durchsuchen",
  "cutoff.searchProgress": "Suche {{current}} von {{total}}…",
  "cutoff.colTitleEpisode": "Titel / Episode",
  "cutoff.colCurrentQuality": "Aktuell",
  "cutoff.colTargetQuality": "Ziel",
  "cutoff.noItems":
    "Alle überwachten Filme und Episoden erfüllen den Cutoff ihres Qualitätsprofils.",
  "cutoff.totalCount": "{{count}} Einträge unter dem Cutoff",
  "cutoff.filterFacet": "Typ",
  "cutoff.allFacets": "Alle Typen",
  "settings.notifications": "Benachrichtigungen",
  "settings.notificationChannels": "Kanäle",
  "settings.notificationSubscriptions": "Abonnements",
  "settings.notificationChannelCreate": "Kanal hinzufügen",
  "settings.notificationChannelCreateNew": "Neuen Kanal erstellen",
  "settings.notificationChannelUpdate": "Kanal aktualisieren",
  "settings.notificationSubscriptionCreate": "Abonnement hinzufügen",
  "settings.notificationSubscriptionCreateNew": "Neues Abonnement erstellen",
  "settings.notificationSubscriptionUpdate": "Abonnement aktualisieren",
  "settings.notificationChannelConfirmDiscardTitle":
    "Aktuelle Kanaländerungen verwerfen?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Deine aktuellen Änderungen am Benachrichtigungskanal gehen verloren.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Aktuelle Abonnementänderungen verwerfen?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Deine aktuellen Änderungen am Benachrichtigungsabonnement gehen verloren.",
  "settings.notificationNoChannels":
    "Keine Benachrichtigungskanäle konfiguriert.",
  "settings.notificationNoSubscriptions":
    "Keine Benachrichtigungsabonnements konfiguriert.",
  "settings.notificationEventType": "Ereignistyp",
  "settings.notificationScope": "Bereich",
  "settings.notificationScope.global": "Weltweit",
  "settings.notificationScope.facet": "Facette",
  "settings.notificationScope.title": "Titel",
  "settings.notificationScopeId": "Bereichs-ID",
  "settings.notificationScopeIdPlaceholderTitle": "Titel-ID",
  "settings.notificationChannel": "Kanal",
  "settings.notificationTest": "Prüfen",
  "settings.notificationTestSuccess":
    "Testbenachrichtigung erfolgreich gesendet.",
  "settings.notificationTestFailed": "Testbenachrichtigung fehlgeschlagen.",
  "settings.notificationProviderType": "Anbietertyp",
  "settings.notificationNoProviders":
    "Keine Benachrichtigungs-Plugins installiert. Installiere zuerst ein Benachrichtigungs-Plugin auf der Plugins-Seite.",
  "settings.notificationJellyfinSubscriptionHint":
    "„Import abgeschlossen“ ist der übliche Auslöser für einen Jellyfin-/Silo-Scan nach dem Import. Hier sind nur Jellyfin-/Silo-Ereignisse verfügbar, die die Bibliothek aktualisieren können.",
  "settings.notificationEvent.grab": "Release geholt",
  "settings.notificationEvent.download": "Download gescheitert",
  "settings.notificationEvent.upgrade": "Upgrade importiert",
  "settings.notificationEvent.importComplete": "Import abgeschlossen",
  "settings.notificationEvent.importRejected": "Import blockiert",
  "settings.notificationEvent.rename": "Datei umbenannt",
  "settings.notificationEvent.titleAdded": "Titel hinzugefügt",
  "settings.notificationEvent.titleDeleted": "Titel gelöscht",
  "settings.notificationEvent.titleMoved": "Titel verschoben",
  "settings.notificationEvent.fileDeleted": "Datei gelöscht",
  "settings.notificationEvent.fileRestored": "Datei wiederhergestellt",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Datei für Upgrade gelöscht",
  "settings.notificationEvent.postProcessingCompleted":
    "Nachbearbeitung abgeschlossen",
  "settings.notificationEvent.subtitleDownloaded": "Untertitel heruntergeladen",
  "settings.notificationEvent.subtitleSearchFailed":
    "Untertitelsuche fehlgeschlagen",
  "settings.notificationEvent.mediaRequestSubmitted":
    "Medienanfrage eingereicht",
  "settings.notificationEvent.mediaRequestApproved": "Medienanfrage genehmigt",
  "settings.notificationEvent.mediaRequestRejected": "Medienanfrage abgelehnt",
  "settings.notificationEvent.mediaRequestCanceled":
    "Medienanfrage abgebrochen",
  "settings.notificationEvent.healthIssue": "Gesundheitsproblem",
  "settings.notificationEvent.healthRestored": "Gesundheit wiederhergestellt",
  "settings.notificationEvent.applicationUpdate": "Anwendungsaktualisierung",
  "settings.notificationEvent.manualInteractionRequired":
    "Manuelle Interaktion erforderlich",
  "settings.notificationEvent.test": "Testbenachrichtigung",
  "settings.notificationEvent.listTitleAdded": "Titel durch Liste hinzugefügt",
  "settings.notificationEvent.listRequestSubmitted": "Listenanfrage gestellt",
  "settings.notificationEvent.listItemHeld": "Listeneintrag zurückgehalten",
  "settings.notificationEvent.listTitleLeft": "Titel hat Liste verlassen",
  "settings.notificationEvent.listSyncFailed":
    "Listensynchronisierung fehlgeschlagen",
  "settings.notificationEvent.listUnfollowed": "Liste nicht mehr gefolgt",
  "status.notificationChannelCreated": "Benachrichtigungskanal gespeichert.",
  "status.notificationChannelUpdated": "Benachrichtigungskanal aktualisiert.",
  "status.notificationChannelDeleted":
    "Benachrichtigungskanal {{name}} gelöscht.",
  "status.notificationSubscriptionCreated":
    "Benachrichtigungsabonnement gespeichert.",
  "status.notificationSubscriptionUpdated":
    "Benachrichtigungsabonnement aktualisiert.",
  "status.notificationSubscriptionDeleted":
    "Benachrichtigungsabonnement gelöscht.",
  "status.editingNotificationChannel": "Kanal {{name}} bearbeiten",
  "status.deletingNotificationChannel":
    "Benachrichtigungskanal {{name}} löschen?",
  "status.editingNotificationSubscription": "Abonnement bearbeiten",
  "status.deletingNotificationSubscription":
    "Dieses Benachrichtigungsabonnement löschen?",
  "wanted.tabPending": "Ausstehend",
  "pending.title": "Ausstehende Releases",
  "pending.noItems": "Keine ausstehenden Releases.",
  "pending.colRelease": "Veröffentlichung",
  "pending.colScore": "Punktzahl",
  "pending.colSize": "Größe",
  "pending.colIndexer": "Indexer",
  "pending.colAddedAt": "Hinzugefügt",
  "pending.colDelayUntil": "Verfügbar",
  "pending.colReason": "Grund",
  "pending.colRole": "Rolle",
  "pending.role.primary": "Primär",
  "pending.role.fallback": "Alternative",
  "pending.status.needsReview": "Prüfung nötig",
  "pending.phase.needsReview": "Prüfung",
  "pending.forceGrab": "Jetzt abrufen",
  "pending.dismiss": "Verwerfen",
  "pending.grabbed": "Release abgerufen.",
  "pending.grabRejected":
    "Grab abgelehnt — das Release ist gesperrt oder nicht verfügbar.",
  "pending.dismissed": "Release verworfen.",
  "setup.welcomeTitle": "Willkommen bei Scryer",
  "setup.welcomeDescription":
    "Lass uns die Grundlagen konfigurieren, um loszulegen.",
  "setup.freshSetup": "Von Grund auf einrichten",
  "setup.freshSetupDescription":
    "Medienpfade konfigurieren, Anbieter wie qBittorrent installieren und Clients und Indexer Schritt für Schritt hinzufügen.",
  "setup.importSetup": "Von Sonarr / Radarr importieren",
  "setup.importSetupDescription":
    "Deine bestehende Konfiguration in Scryer übernehmen.",
  "setup.restoreSetup": "Aus Sicherung wiederherstellen",
  "setup.restoreSetupDescription":
    "Lade ein Scryer-Sicherungspaket hoch und stelle diese neue Instanz wieder her.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Medienpfade",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Download-Client",
  "setup.stepIndexer": "Indexer",
  "setup.stepSummary": "Zusammenfassung",
  "setup.stepConnect": "Verbinden",
  "setup.stepRestore": "Wiederherstellen",
  "setup.restoreTitle": "Aus einem Sicherungspaket wiederherstellen",
  "setup.restoreDropTargetTitle": "Sicherungspaket hierher ziehen und ablegen",
  "setup.restoreDropTargetFormats":
    "Nur verschlüsselte .enc-Sicherungen werden unterstützt.",
  "setup.restoreSelectFile": "Datei auswählen",
  "setup.restoreClearFile": "Auswahl aufheben",
  "setup.restoreNoFile": "Wähle ein Sicherungspaket, um fortzufahren.",
  "setup.restorePasswordRequired":
    "Gib das Passwort des Pakets ein, bevor du fortfährst.",
  "setup.restoreInspect": "Paket prüfen",
  "setup.restoreApply": "Jetzt wiederherstellen",
  "setup.restoreChooseAnother": "Anderes Paket wählen",
  "setup.restoreSummaryTitle": "Paketinhalt",
  "setup.restoreConfirmDescription":
    "Dies ersetzt die Datenbank der neuen Einrichtung, schreibt die wiederhergestellten Instanzgeheimnisse und startet Scryer in die wiederhergestellte Instanz neu.",
  "setup.restoreRefusal.deadlineExceeded":
    "Die Wiederherstellung hat ihr Limit von einer Stunde überschritten und wurde sicher angehalten. Versuche es erneut.",
  "setup.restoreRefusal.maintenanceActive":
    "Eine Wiederherstellung läuft bereits. Warte, bis sie abgeschlossen ist.",
  "setup.restoreRefusal.interrupted":
    "Die Wiederherstellung wurde vor dem Abschluss unterbrochen. Versuche es erneut.",
  "setup.restoreRefusal.attemptNotFound":
    "Dieser Wiederherstellungsversuch existiert nicht mehr. Starte die Wiederherstellung erneut.",
  "setup.restoreRefusal.recoveryRequired":
    "Die Sicherheit der Wiederherstellung konnte nicht bestätigt werden. Prüfe die Serverprotokolle, bevor du es erneut versuchst.",
  "setup.restoreRefusal.operationInvalid":
    "Wiederherstellungsanfragen müssen einzeln gesendet werden. Lade die Seite neu und versuche es erneut.",
  "setup.restoreRefusal.restartFailed":
    "Die Wiederherstellung wurde vorbereitet, aber Scryer konnte nicht in sie neu starten. „Wiederherstellung erneut versuchen“ führt den Neustart erneut aus, ohne die Sicherung ein zweites Mal bereitzustellen, oder starte Scryer neu, um abzuschließen.",
  "setup.restoreCreatedAt": "Erstellt",
  "setup.restoreSourceVersion": "Quellversion",
  "setup.restoreSourceEngine": "Quell-Engine",
  "setup.restoreMigrationKey": "Migrationsschlüssel der Quelle",
  "setup.restoreTotalRows": "Zeilen insgesamt",
  "setup.personaTitle": "Qualitätspräferenzen",
  "setup.personaDescription":
    "Wähle ein Qualitätsziel und einen Scoring-Fokus für jeden Inhaltstyp.",
  "setup.facetMovies": "Filme",
  "setup.facetSeries": "Serien",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Qualität",
  "setup.scoringFocus": "Persona",
  "setup.personaBalancedDesc":
    "Vernünftige Standardeinstellungen für die meisten Setups. Gute Qualität ohne Remux-Releases zu jagen.",
  "setup.personaAudiophileDesc":
    "Maximale Wiedergabetreue. Priorisiert BluRay, Remux, verlustfreies Audio, HDR und große Dateien.",
  "setup.personaEfficientDesc":
    "Beste Qualität pro GB. Bevorzugt x265, WEB-DL, kompakte Encodes.",
  "setup.personaCompatibleDesc":
    "Läuft auf allem. H.264 vor H.265, vermeidet Dolby Vision, breite Geräteunterstützung.",
  "setup.pluginsTitle": "Gewünschte Anbieter installieren",
  "setup.pluginsDescription":
    "Einige Dienste wie qBittorrent werden als Plugins hinzugefügt, bevor sie in Scryer konfiguriert werden können.",
  "setup.pluginsBuiltInTitle": "Bereits enthalten",
  "setup.pluginsBuiltInDescription":
    "NZBGet und SABnzbd sind ohne zusätzliche Installation konfigurationsbereit.",
  "setup.pluginsAvailableHint":
    "Installiere die offiziellen Plugins, die du auf diesem Host verwenden möchtest. Du kannst sie später in den Einstellungen ändern.",
  "setup.pluginsNoneFound":
    "Keine Plugins gefunden. Aktualisiere die Registry oder fahre mit den integrierten Anbietern fort.",
  "setup.recommendedHeading": "Empfohlen",
  "setup.recommendedHint":
    "Die Plugins, die die meisten Setups brauchen. Installiere die, die zu deiner Nutzung von Scryer passen.",
  "setup.recommendedArchiveTitle": "Archiv-Entpackung",
  "setup.recommendedArchiveReason":
    "Installieren, wenn du Torrents nutzt oder Untertitel herunterlädst. Beides kommt oft in RAR- oder ZIP-Archiven.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Untertitel",
  "setup.recommendedSubtitlesReason":
    "Installieren, wenn Scryer deine Untertitel verwaltet. Enhanced Sync richtet Untertitel am Video aus, OpenSubtitles deckt Filme und Serien ab, und Jimaku und AnimeTosho decken Anime ab.",
  "setup.recommendedAdvancedIndexersTitle": "Erweiterte Indexer",
  "setup.recommendedAdvancedIndexersReason":
    "Installieren, wenn du die komplexeren Indexer von Prowlarr nutzt, die auf seiner Cardigann-Engine basieren.",
  "setup.recommendedMediaServerTitle": "Medienserver",
  "setup.recommendedMediaServerReason":
    "Aktualisiert deinen Medienserver, wenn Scryer etwas importiert. Wähle den, den du verwendest.",
  "setup.rulePacksHeading": "Regelpakete",
  "setup.rulePacksHint":
    "Community-Bewertungsregeln, die Scryer helfen, das beste Release zu wählen. Du kannst sie später unter Einstellungen → Regeln anpassen.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Bewertet Releases nach den Empfehlungen der TRaSH Guides zu Release-Gruppen, Audio, HDR, Größe und unerwünschten Releases.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Aktivieren, wenn du Anime sammelst. Bevorzugt die Releases, die SeaDex als die besten verfügbaren listet.",
  "setup.rulePackUnavailable":
    "Derzeit nicht verfügbar. Aktualisiere die Registry, um es erneut zu versuchen.",
  "setup.otherPluginsHeading": "Weitere Plugins",
  "setup.mediaPathsTitle": "Wo sind deine Medien gespeichert?",
  "setup.mediaPathsDescription":
    "Lege die Stammordner fest, in denen Scryer deine Filme und Serien organisiert.",
  "setup.moviesPath": "Filmpfad",
  "setup.seriesPath": "Serienpfad",
  "setup.animePath": "Animepfad",
  "setup.optional": "(optional)",
  "setup.browse": "Durchsuchen",
  "setup.addMediaFolder": "Ordner hinzufügen",
  "setup.removeMediaFolder": "Ordner entfernen",
  "setup.mediaPathsNoneChosen":
    "Keine Ordner gewählt, daher behält diese Bibliothek ihre bisherigen Ordner.",
  "setup.mediaPathNotReachable": "Noch nicht erreichbar",
  "setup.mediaPathsNotReachableWarning":
    "Einige Medienpfade sind noch nicht erreichbar. Sie wurden gespeichert und können später in den Einstellungen geändert werden.",
  "setup.mediaPathsStoredRootsLoaded":
    "Die gespeicherten Ordner deiner Bibliotheken wurden geladen und haben die Liste ersetzt. Prüfe die Ordner und klicke dann erneut auf Weiter.",
  "setup.mediaPathsVerificationUnavailable":
    "Diese Pfade konnten nicht überprüft werden. Du kannst fortfahren und sie später in den Einstellungen ändern.",
  "setup.downloadClientTitle": "Download-Client hinzufügen",
  "setup.downloadClientDescription":
    "Scryer sendet Downloads an deinen bevorzugten Client. Plugins, die im vorherigen Schritt installiert wurden, erscheinen hier.",
  "setup.indexerTitle": "Indexer hinzufügen",
  "setup.indexerDescription":
    "Indexer stellen die Release-Datenbank bereit, die Scryer durchsucht.",
  "setup.summaryTitle": "Alles bereit",
  "setup.summaryDescription":
    "Hier ist, was du konfiguriert hast. Du kannst alles später in den Einstellungen ändern.",
  "setup.summaryPersona": "Persona",
  "setup.summaryMediaPaths": "Medienpfade",
  "setup.summaryDownloadClient": "Download-Client",
  "setup.summaryIndexer": "Indexer",
  "setup.next": "Weiter",
  "setup.back": "Zurück",
  "setup.finish": "Einrichtung abschließen",
  "setup.importOnly": "Nur importieren",
  "setup.importAndScan": "Importieren und scannen",
  "setup.connectionSuccess": "Verbindung erfolgreich",
  "setup.connectionFailed": "Verbindung fehlgeschlagen",
  "setup.saved": "Gespeichert",
  "setup.required": "Dieses Feld ist erforderlich",
  "setup.skip": "Überspringen",
  "setup.skipSetup": "Einrichtung komplett überspringen",
  "setup.skipping": "Wird übersprungen…",
  "setup.findApiKey": "API-Schlüssel finden",
  "setup.connectAndScan": "Verbinden und scannen",
  "setup.connectError": "Verbindung fehlgeschlagen",
  "setup.connected": "verbunden",
  "setup.notSupported": "Nicht unterstützt",
  "setup.importing": "Wird importiert…",
  "setup.summaryImportedClients": "Download-Clients importiert",
  "setup.summaryImportedIndexers": "Indexer importiert",
  "setup.monitorWarmupTitle": "Import des Überwachungsstatus wird vorbereitet",
  "setup.monitorWarmupDescription":
    "Scryer lädt den Überwachungsstatus im Hintergrund, damit der letzte Importschritt schneller geht.",
  "setup.monitorWarmupQueued": "Warte auf Fortschrittsdetails…",
  "setup.monitorWarmupLoadingIndexers": "Indexer werden ermittelt",
  "setup.monitorWarmupLoadingMovies": "Filme werden geladen",
  "setup.monitorWarmupLoadingSeries": "Serien werden geladen",
  "setup.monitorWarmupLoadingEpisodes": "Folgen werden geladen",
  "setup.monitorWarmupBuildingSnapshot": "Snapshot wird erstellt",
  "setup.monitorWarmupReady": "Bereit",
  "setup.monitorWarmupFailed":
    "Bei der Vorbereitung im Hintergrund ist ein Fehler aufgetreten. Scryer versucht es erneut, wenn du den Import startest.",
  "setup.monitorWarmupCanceled":
    "Die Vorbereitung im Hintergrund wurde abgebrochen. Scryer startet sie bei Bedarf neu.",
  "setup.importFinalizeFailed":
    "Scryer konnte die Vorbereitung des Überwachungsstatus für diesen Import nicht abschließen.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr verbirgt diesen API-Schlüssel. Gib ihn manuell ein, um den Import fortzusetzen:",
  "setup.stepLibraries": "Bibliotheken",
  "setup.stepQuality": "Qualität",
  "setup.stepSources": "Quellen",
  "setup.continue": "Weiter",
  "setup.finishImport": "Import abschließen",
  "setup.connectMultiTitle": "Mit Sonarr, Radarr & Prowlarr verbinden",
  "setup.connectMultiDescription":
    "Füge URL und API-Schlüssel für jede Instanz hinzu, aus der Scryer Daten übernehmen soll. Du kannst jeweils mehrere verbinden — mindestens eine ist erforderlich.",
  "setup.librariesTitle": "Bibliotheken & Zuordnung",
  "setup.librariesDescription":
    "Erstelle eine Bibliothek für jede Art, wie du Inhalte sortieren möchtest, und ordne ihr dann jeden Quell-Stammordner zu.",
  "setup.qualityPersonaTitle": "Qualität & Persona",
  "setup.qualityPersonaDescription":
    "Wähle Qualitätsprofil und Abstimmungs-Persona für jede zugeordnete Bibliothek.",
  "setup.sourcesTitle": "Clients & Indexer",
  "setup.sourcesDescription":
    "Wähle, welche Download-Clients und Indexer übernommen werden.",
  "setup.importReadyTitle": "Bereit zum Import",
  "setup.importReadyDescription": "Prüfe alles, bevor Scryer es übernimmt.",
  "setup.addInstance": "{{product}} hinzufügen",
  "setup.instanceName": "Instanzname",
  "setup.unnamedInstance": "Unbenannte Instanz",
  "setup.removeInstance": "Instanz entfernen",
  "setup.testing": "Wird getestet…",
  "setup.couldntConnect": "Verbindung fehlgeschlagen",
  "setup.enterUrlAndKey": "URL & API-Schlüssel zur Prüfung eingeben",
  "setup.apiKeyHelpHint": "Einstellungen → Allgemein",
  "setup.secretDraftOtherUserWarning":
    "Ein anderer Benutzer hat einen gespeicherten Importentwurf. Wenn du hier deine eigenen Schlüssel eingibst, werden seine gespeicherten Zugangsdaten ersetzt.",
  "setup.sourceRoots": "Quell-Stammordner",
  "setup.addSourceRoot": "Quell-Stammordner hinzufügen",
  "setup.chooseFolder": "Ordner wählen…",
  "setup.unmappedCountOne": "1 nicht zugeordnet",
  "setup.unmappedCountMany": "{{count}} nicht zugeordnet",
  "setup.allRootsMapped":
    "Alle Quell-Stammordner zugeordnet — zieh einen hierher zurück, um die Zuordnung aufzuheben",
  "setup.dragRootIntoLibrary": "Zieh jeden Stammordner in eine Bibliothek",
  "setup.dropRootsHere": "Stammordner hier ablegen",
  "setup.removeSourceRoot": "Quell-Stammordner entfernen",
  "setup.manualRootPathAria": "Manueller Pfad des Quell-Stammordners",
  "setup.renameLibraryAria": "{{name}} umbenennen",
  "setup.previewLoading":
    "Quell-Stammordner werden aus deinen Instanzen geladen…",
  "setup.previewError": "Quell-Stammordner konnten nicht geladen werden.",
  "setup.retry": "Erneut versuchen",
  "setup.noCompatibleLibrary": "Noch keine kompatible Bibliothek.",
  "setup.createFacetLibrary": "{{facet}}-Bibliothek erstellen",
  "setup.addLibrary": "Bibliothek hinzufügen",
  "setup.newLibraryFor": "Neue Bibliothek für…",
  "setup.cancel": "Abbrechen",
  "setup.renameLibrary": "Umbenennen",
  "setup.renameInstance": "Umbenennen",
  "setup.deleteLibrary": "Bibliothek löschen",
  "setup.remap": "Neu zuordnen",
  "setup.assignToLibrary": "Bibliothek zuweisen",
  "setup.moveToAnotherLibrary": "In andere Bibliothek verschieben",
  "setup.assignSheetTitle": "Bibliothek zuweisen",
  "setup.moveToUnassigned": "Zu „Nicht zugewiesen“ verschieben",
  "setup.noPathSet": "(kein Pfad gesetzt)",
  "setup.remapTitle": "Pfad neu zuordnen",
  "setup.remapExplain":
    "Scryer behält den von {{instance}} gemeldeten Pfad als Herkunftsangabe, damit der Überwachungsstatus korrekt übernommen werden kann. Liegen diese Dateien auf dem Scryer-Host unter einem anderen Pfad, gib ihn unten an.",
  "setup.remapAsReported": "Wie von der Quelle gemeldet",
  "setup.remapScryerHostPath": "Pfad auf dem Scryer-Host",
  "setup.remapResetToSource": "Auf Quelle zurücksetzen",
  "setup.remapSave": "Zuordnung speichern",
  "setup.mappedPathValidationChecking":
    "Es wird geprüft, ob Scryer auf jeden zugeordneten Quellpfad zugreifen kann…",
  "setup.invalidMappedPathTitle":
    "Scryer kann nicht auf diesen zugeordneten Quellpfad zugreifen",
  "setup.invalidMappedPathsTitle":
    "Scryer kann nicht auf {{count}} zugeordnete Quellpfade zugreifen",
  "setup.invalidMappedPathsHelp":
    "Diese Stammordner sind zugewiesen, ihre Pfade sind für Scryer aber nicht sichtbar. Ordne jeden vor dem Fortfahren dem entsprechenden Ordner auf dem Scryer-Host zu.",
  "setup.remapInvalidRootAria": "{{name}} von {{path}} neu zuordnen",
  "setup.library": "Bibliothek",
  "setup.qualityProfile": "Qualitätsprofil",
  "setup.persona": "Persona",
  "setup.qualityNoLibraries":
    "Ordne mindestens einen Quell-Stammordner einer Bibliothek zu, um ihre Qualität festzulegen.",
  "setup.persona.balanced.name": "Ausgewogen",
  "setup.persona.balanced.desc": "Solide Qualität bei vernünftiger Größe",
  "setup.persona.audiophile.name": "Audiophil",
  "setup.persona.audiophile.desc": "Maximale Wiedergabetreue, größere Dateien",
  "setup.persona.efficient.name": "Effizient",
  "setup.persona.efficient.desc": "Kleinere Encodes, spart Speicherplatz",
  "setup.persona.compatible.name": "Kompatibel",
  "setup.persona.compatible.desc":
    "Direct-Play-freundlich, breite Unterstützung",
  "setup.downloadClients": "Download-Clients",
  "setup.indexers": "Indexer",
  "setup.merged": "ZUSAMMENGEFÜHRT",
  "setup.from": "VON",
  "setup.passwordRequired": "Passwort ist erforderlich.",
  "setup.indexerApiKeyHelpLink": "API-Schlüssel deines Indexers finden",
  "setup.provenanceSource": "Quelle",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Clients und Indexer werden geladen…",
  "setup.duplicatesMerged": "Duplikate über Instanzen hinweg zusammengeführt",
  "setup.summaryLibraries": "Bibliotheken",
  "setup.summaryLibrariesDetail": "Über Filme, Serien und Anime",
  "setup.summaryInstancesConnected": "Verbundene Instanzen",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Zugeordnete Quell-Stammordner",
  "setup.summaryRootsMappedDetail": "An eine Scryer-Bibliothek geleitet",
  "setup.summaryPathsRemapped": "Neu zugeordnete Pfade",
  "setup.summaryPathsRemappedDetail":
    "Herkunft für den Überwachungsstatus behalten",
  "setup.summaryClientsMerged": "Über Instanzen zusammengeführt",
  "setup.summaryIndexersEnabled": "Unterstützt & aktiviert",
  "settings.runSetupWizard": "Einrichtungsassistenten starten",
  "history.title": "Verlauf",
  "history.empty": "Keine Verlaufsereignisse",
  "history.loadError": "Der Verlauf konnte nicht geladen werden.",
  "history.retry": "Erneut versuchen",
  "history.event": "Ereignis",
  "history.initial": "Erstimport",
  "history.upgrade": "Upgrade",
  "history.prospectiveEpisodes": "Voraussichtliche Folgen",
  "history.titleColumn": "Titel",
  "history.date": "Datum",
  "history.actor": "Akteur",
  "history.allEvents": "Alle Ereignisse",
  "history.eventTypes": "Ereignistypen",
  "history.eventTypesSelected": "{{count}} Ereignistypen",
  "history.grabbed": "Geholt",
  "history.downloadFailed": "Download fehlgeschlagen",
  "history.blocklisted": "Blockiert",
  "history.scanned": "Gescannt",
  "history.imported": "Importiert",
  "history.importFailed": "Import fehlgeschlagen",
  "history.importSkipped": "Import übersprungen",
  "history.importRejectedByRule": "Durch Regel abgelehnt",
  "history.downloadCompleted": "Heruntergeladen",
  "history.fileUpgraded": "Verbessert",
  "history.fileRecycled": "In den Papierkorb verschoben",
  "history.fileDeleted": "Gelöscht",
  "history.fileRestored": "Wiederhergestellt",
  "history.fileRenamed": "Umbenannt",
  "history.titleMoved": "Verschoben",
  "history.rematched": "Neu zugeordnet",
  "history.seedingStarted": "Seedet",
  "history.seedingCompleted": "Seeding beendet",
  "history.subtitleDownloaded": "Untertitel geladen",
  "history.subtitleFailed": "Untertitel fehlgeschlagen",
  "history.subtitleDeleted": "Untertitel gelöscht",
  "history.subtitleBlocklisted": "Untertitel gesperrt",
  "history.downloadIgnored": "Ignoriert",
  "history.downloadMissing": "Im Client nicht sichtbar",
  "history.actions": "Aktionen",
  "history.expandDetails": "Ereignisdetails erweitern",
  "history.collapseDetails": "Ereignisdetails ausblenden",
  "history.collectionId": "Sammlungs-ID",
  "history.episodeCountSingle": "1 Folge",
  "history.episodeCountMultiple": "{{count}} Folgen",
  "history.unknownEvent": "Unbekannt",
  "history.noMore": "Keine weiteren Ereignisse",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Mehr laden",
  "history.placement": "Ablage",
  "history.placementHardLink": "Per Hardlink verknüpft",
  "history.placementCopy": "Kopiert",
  "history.placementSymlink": "Per Symlink verknüpft",
  "history.placementRenamed": "An den Zielort verschoben",
  "history.placementAlreadyPresent": "Bereits in der Bibliothek",
  "history.linkFallbackFailed": "Kopiert, weil der Hardlink fehlgeschlagen ist",
  "history.linkFallbackNotPossible":
    "Kopiert, weil hier kein Hardlink möglich ist",
  "history.linkFallbackUnverifiable":
    "Kopiert, weil der Hardlink nicht überprüft werden konnte",
  "history.linkFallbackError": "Fehler {{code}}",
  "indexerErrors.title": "Indexer-Fehlerverlauf",
  "indexerErrors.scopedTitle": "{{indexer}} — Fehlerverlauf",
  "indexerErrors.history": "Fehlerverlauf",
  "indexerErrors.refresh": "Aktualisieren",
  "indexerErrors.retry": "Erneut versuchen",
  "indexerErrors.loading": "Indexer-Fehler werden geladen…",
  "indexerErrors.loadingResponse": "Erfasste Antwort wird geladen…",
  "indexerErrors.loadMore": "Mehr laden",
  "indexerErrors.noMore": "Keine weiteren erfassten Antworten",
  "indexerErrors.loadError":
    "Der Indexer-Fehlerverlauf konnte nicht geladen werden.",
  "indexerErrors.detailLoadError":
    "Die erfasste Antwort konnte nicht geladen werden.",
  "indexerErrors.detailMissing":
    "Diese erfasste Antwort ist nicht mehr verfügbar.",
  "indexerErrors.empty":
    "In den letzten 30 Tagen wurden keine Indexer-Fehler erfasst.",
  "indexerErrors.retentionNotice":
    "Indexer-Fehler werden 30 Tage aufbewahrt. HTTP-Antworten enthalten erfasste Header und Body; bei Transportfehlern bleiben nur Diagnosedaten erhalten.",
  "indexerErrors.occurred": "Aufgetreten",
  "indexerErrors.indexer": "Indexer",
  "indexerErrors.operation": "Vorgang",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Einstufung",
  "indexerErrors.message": "Meldung",
  "indexerErrors.contentType": "Inhaltstyp",
  "indexerErrors.providerCode": "Anbietercode {{code}}",
  "indexerErrors.expand": "Erfasste Antwort aufklappen",
  "indexerErrors.collapse": "Erfasste Antwort zuklappen",
  "indexerErrors.response": "Erfasste HTTP-Antwort",
  "indexerErrors.noHttpResponse":
    "Es wurde keine HTTP-Antwort empfangen; zu diesem Transportfehler gibt es nur Diagnosedetails.",
  "indexerErrors.headers": "Antwort-Header",
  "indexerErrors.noHeaders": "Es wurden keine Antwort-Header erfasst.",
  "indexerErrors.body": "Antwort-Body",
  "indexerErrors.formatted": "Formatiert",
  "indexerErrors.raw": "Roh",
  "indexerErrors.redacted": "[vor dem Speichern geschwärzt]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Vorschau auf das erste 1 MiB von {{size}} begrenzt. Lade den vollständigen Body herunter, um alle erfassten Bytes zu prüfen.",
  "indexerErrors.emptyBody": "Der Antwort-Body ist leer.",
  "indexerErrors.binaryBody":
    "Diese Antwort ({{size}}) ist kein gültiges UTF-8. Lade sie herunter, um die erfassten Bytes zu prüfen.",
  "indexerErrors.downloadFullBody": "Vollständigen Body herunterladen",
  "settings.autoBackupsTitle": "Automatische Sicherungen",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Automatische Sicherungen wurden deaktiviert",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Automatische Sicherungen benötigen jetzt einen gespeicherten Sicherungsschlüssel. Öffne „Sicherungen“, um einen Schlüssel festzulegen und sie wieder zu aktivieren.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Sicherungen öffnen",
  "settings.autoBackupsTime": "Tägliche Sicherungszeit",
  "settings.autoBackupsHour": "Stunde",
  "settings.autoBackupsMinute": "Minute",
  "settings.autoBackupsNextRun": "Nächste automatische Sicherung",
  "settings.autoBackupsNextRunNeedsKey":
    "Deaktiviert (zuerst Passwort speichern)",
  "settings.autoBackupsKeyLabel": "Schlüssel für automatische Sicherungen",
  "settings.autoBackupsKeyHelpLabel":
    "Über den Schlüssel für automatische Sicherungen",
  "settings.autoBackupsSetKey":
    "Schlüssel für automatische Sicherungen festlegen",
  "settings.autoBackupsKeyAlreadySetHint":
    "(Sicherungsschlüssel bereits festgelegt)",
  "settings.autoBackupsKeyCleared": "Sicherungsschlüssel gelöscht.",
  "settings.autoBackupsClearKeyTitle": "Sicherungsschlüssel löschen?",
  "settings.autoBackupsClearKeyConfirm":
    "Der gespeicherte Schlüssel für automatische Sicherungen wird entfernt. Vorhandene, damit erstellte Sicherungen benötigen ihn weiterhin zur Wiederherstellung.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "Der gespeicherte Schlüssel für automatische Sicherungen wird entfernt, und automatische Sicherungen werden deaktiviert, bis ein neuer Schlüssel gespeichert ist. Vorhandene, damit erstellte Sicherungen benötigen ihn weiterhin zur Wiederherstellung.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Sicherungsschlüssel gelöscht. Automatische Sicherungen sind deaktiviert, bis ein neuer Schlüssel gespeichert ist.",
  "settings.autoBackupsKeyHelp":
    "Lass das Feld leer, um den vorhandenen gespeicherten Schlüssel zu behalten. Gib einen neuen Wert mit mindestens {{count}} Zeichen ohne Leerraum ein, um ihn zu ersetzen.",
  "settings.autoBackupsKeyRequired":
    "Automatische Sicherungen benötigen einen gespeicherten Sicherungsschlüssel mit mindestens {{count}} Zeichen ohne Leerraum.",
  "settings.autoBackupsKeyTooShort":
    "Schlüssel für automatische Sicherungen müssen mindestens {{count}} Zeichen ohne Leerraum haben.",
  "settings.autoBackupsShowKey":
    "Schlüssel für automatische Sicherungen anzeigen",
  "settings.autoBackupsHideKey":
    "Schlüssel für automatische Sicherungen ausblenden",
  "settings.autoBackupsSaved":
    "Einstellungen für automatische Sicherungen gespeichert.",
  "settings.backupLocationTitle": "Sicherungsort",
  "settings.backupLocationCustomPath": "Sicherungsordner",
  "settings.backupLocationBrowse": "Durchsuchen",
  "settings.backupLocationEffectivePath":
    "Sicherungen werden gespeichert unter",
  "settings.backupLocationReset": "Standard verwenden",
  "settings.backupLocationResetTitle": "Standard-Sicherungsordner verwenden?",
  "settings.backupLocationResetConfirm":
    "Neue Sicherungen werden unter {{path}} gespeichert. Vorhandene Sicherungen bleiben, wo sie sind, und werden ausgeblendet, bis du zurückwechselst.",
  "settings.backupLocationPickerTitle": "Sicherungsordner auswählen",
  "settings.backupLocationSaved": "Sicherungsort gespeichert.",
  "settings.backupsEmpty": "Noch keine Sicherungen erstellt.",
  "settings.backupsCreate": "Sicherung erstellen",
  "settings.backupsCreateTitle": "Sicherungspaket erstellen",
  "settings.backupsCreateDescription":
    "Schütze diese Sicherung mit einem Passwort. Dasselbe Passwort ist bei der Wiederherstellung erforderlich.",
  "settings.backupsConfirmPassword": "Passwort bestätigen",
  "settings.backupsPasswordMismatch": "Passwörter stimmen nicht überein",
  "settings.backupsQueued":
    "Erstellung der Sicherung im Hintergrund gestartet.",
  "settings.backupsDeletedCount": "{{count}} Sicherung(en) gelöscht.",
  "settings.backupsDeleteFailedCount":
    "{{count}} Sicherung(en) konnten nicht gelöscht werden.",
  "settings.backupsCreating": "Wird erstellt",
  "settings.backupsReady": "Bereit",
  "settings.backupsInvalid": "Ungültig",
  "settings.backupsFailed": "Fehlgeschlagen",
  "settings.backupsEncrypted": "Verschlüsselt",
  "settings.backupsPlaintext": "Klartext",
  "settings.backupsManual": "Manuell",
  "settings.backupsAutomatic": "Automatisch",
  "settings.backupsDownload": "Herunterladen",
  "settings.backupsDelete": "Löschen",
  "settings.backupsDeleteConfirm":
    "Dieses Sicherungspaket vom Server löschen? Heruntergeladene Kopien sind nicht betroffen.",
  "settings.backupsDeleteSelected": "Ausgewählte löschen",
  "settings.backupsDeleteSelectedConfirm":
    "{{count}} ausgewählte Sicherungspakete vom Server löschen? Heruntergeladene Kopien sind nicht betroffen.",
  "settings.backupsSelect": "{{name}} auswählen",
  "settings.backupsSelectAll": "Alle Sicherungen auswählen",
  "settings.unsavedBackupChangesTitle":
    "Ungespeicherte Sicherungseinstellungen",
  "settings.unsavedBackupChangesConfirm":
    "Du hast ungespeicherte Änderungen an den Sicherungseinstellungen. Ohne Speichern verlassen?",
  "settings.recycleBin": "Papierkorb",
  "settings.recycleBinEnabled": "Papierkorb aktivieren",
  "settings.recycleBinEnabledHelp":
    "Gelöschte und ersetzte Mediendateien werden vor der endgültigen Entfernung in den Papierkorb verschoben.",
  "settings.recycleBinEnabledReadonly":
    "Der Papierkorbstatus wird von Benutzern verwaltet, die die Konfiguration verwalten dürfen.",
  "settings.recycleBinPath": "Papierkorb-Ordner",
  "settings.recycleBinPathPlaceholder":
    ".scryer-recycle in jedem Bibliotheks-Stammordner",
  "settings.recycleBinPathHelp":
    "Leer lassen, um in jedem Bibliotheks-Stammordner einen Ordner .scryer-recycle zu verwenden. Ein eigener Ordner muss ein absoluter Pfad außerhalb aller Bibliotheks-Stammordner sein.",
  "settings.recycleBinPathFilesystemWarning":
    "Lege den Ordner auf dasselbe Dateisystem wie deine Medien. Auf einem anderen Dateisystem kopiert das Verschieben in den Papierkorb jede Datei und löscht dann das Original, was langsamer ist und Hardlinks zu deinem Download-Client aufbricht.",
  "settings.recycleBinSection": "Verwalten Sie recycelte Mediendateien",
  "settings.recycleBinLibraryFilter": "Bibliotheken",
  "settings.recycleBinEmpty": "Der Papierkorb ist leer.",
  "settings.recycleBinNoManageableLibraries":
    "Für die Verwaltung von Papierkorbelementen sind keine Bibliotheken verfügbar.",
  "settings.recycleBinRestore": "Wiederherstellen",
  "settings.recycleBinDelete": "Löschen",
  "settings.recycleBinEmptyAll": "Leeren Sie den Papierkorb",
  "settings.recycleBinEmptyConfirm":
    "{{count}} Elemente in der aktuellen Papierkorbansicht dauerhaft löschen? Dies kann nicht rückgängig gemacht werden.",
  "settings.recycleBinReason": "Grund",
  "settings.recycleBinSize": "Größe",
  "settings.recycleBinRecycled": "Recycelt",
  "settings.recycleBinScheduledDeletion": "Geplante Löschung",
  "settings.recycleBinFilterPlaceholder": "Nach Datei- oder Titelnamen filtern",
  "settings.recycleBinFilterAria":
    "Papierkorb-Dateien nach Datei- oder Titelnamen filtern",
  "settings.recycleBinSelectedCount": "{{count}} ausgewählt",
  "settings.recycleBinRestoreSelected": "Ausgewählte wiederherstellen",
  "settings.recycleBinDeleteSelected": "Ausgewählte löschen",
  "settings.recycleBinClearSelection": "Auswahl aufheben",
  "settings.recycleBinNoFilterMatches":
    "Keine Papierkorb-Dateien entsprechen diesem Filter.",
  "settings.recycleBinSelectAllFiltered":
    "Alle gefilterten Papierkorb-Dateien auswählen",
  "settings.recycleBinSelectTitle": "{{title}} auswählen",
  "settings.recycleBinSelectFile": "{{name}} auswählen",
  "settings.recycleBinUnassociatedFiles": "Nicht zugeordnete Dateien",
  "settings.recycleBinHistory": "Zugehöriger Titelverlauf",
  "settings.recycleBinHistoryFor": "Zugehörigen Verlauf für {{name}} anzeigen",
  "settings.recycleBinHistoryEmpty":
    "In dieser Instanz ist kein verknüpfter Verlauf verfügbar. Titel oder Ereignisse fehlen möglicherweise, oder der Eintrag ist älter als die aufbewahrten Datei- und Beschaffungsverknüpfungen.",
  "settings.recycleBinHistoryTruncated":
    "Diese Übersicht zeigt bis zu 50 zugehörige Ereignisse aus den letzten 5.000 Beschaffungs- und Dateiereignissen des Titels. Älterer zugehöriger Verlauf ist möglicherweise nicht enthalten.",
  "settings.recycleBinFileCountOne": "{{count}} Datei",
  "settings.recycleBinFileCountOther": "{{count}} Dateien",
  "settings.recycleBinBatchLimit":
    "Wähle höchstens {{count}} Papierkorb-Dateien auf einmal.",
  "settings.recycleBinRestoreQueuedOne":
    "Wiederherstellung für {{count}} Papierkorb-Datei eingereiht.",
  "settings.recycleBinRestoreQueuedOther":
    "Wiederherstellung für {{count}} Papierkorb-Dateien eingereiht.",
  "settings.recycleBinDeleteQueuedOne":
    "Löschen für {{count}} Papierkorb-Datei eingereiht.",
  "settings.recycleBinDeleteQueuedOther":
    "Löschen für {{count}} Papierkorb-Dateien eingereiht.",
  "settings.recycleBinRestoreSelectedTitle":
    "Papierkorb-Dateien wiederherstellen",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} Ziel ist belegt. Wähle, ob beide Dateien behalten werden oder die aktuelle Datei vor der Wiederherstellung in den Papierkorb verschoben wird.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} Ziele sind belegt. Wähle, ob beide Dateien behalten werden oder die aktuelle Datei vor der Wiederherstellung in den Papierkorb verschoben wird.",
  "settings.recycleBinRestoreDescriptionOne":
    "{{count}} ausgewählte Datei an ihrem ursprünglichen Pfad wiederherstellen.",
  "settings.recycleBinRestoreDescriptionOther":
    "{{count}} ausgewählte Dateien an ihren ursprünglichen Pfaden wiederherstellen.",
  "settings.recycleBinRestoreBadFileOne":
    "1 Element ist eine für ihren Titel als fehlerhaft markierte Datei.",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} Elemente sind für ihre Titel als fehlerhaft markierte Dateien.",
  "settings.recycleBinRestoreClearBadFiles":
    "Trotzdem wiederherstellen und die Markierung aufheben. Dafür ist die Berechtigung zur Verwaltung dieser Titel nötig.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "{{count}} ausgewählte Papierkorb-Datei dauerhaft löschen. Dies kann nicht rückgängig gemacht werden.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "{{count}} ausgewählte Papierkorb-Dateien dauerhaft löschen. Dies kann nicht rückgängig gemacht werden.",
  "settings.recycleBinKeepBothAndRestore":
    "Beide behalten und wiederherstellen",
  "settings.recycleBinReplaceExistingAndRestore":
    "Vorhandene ersetzen und wiederherstellen",
  "settings.recycleBinKeepBoth": "Beide behalten",
  "settings.recycleBinKeepBothDescription":
    "Konfliktdateien mit dem Suffix -restored wiederherstellen.",
  "settings.recycleBinReplaceExisting": "Vorhandene ersetzen",
  "settings.recycleBinReplaceExistingDescription":
    "Jede aktuelle Datei in den Papierkorb verschieben und dann die ausgewählte Datei an ihrer Stelle wiederherstellen.",
  "status.recycleBinSettingsSaved": "Papierkorbeinstellungen gespeichert.",
  "settings.recycleBinPathExistingItems":
    "Beim Ändern des Ordners werden bereits recycelte Elemente in den neuen Ordner verschoben. Ein Element, das nicht verschoben werden kann, bleibt im bisherigen Ordner und wird nach dem Speichern hier aufgeführt.",
  "settings.recycleBinRetentionDays":
    "Dateien im Papierkorb aufbewahren für (Tage)",
  "settings.recycleBinRetentionDaysHelp":
    "Dateien im Papierkorb werden nach so vielen Tagen dauerhaft gelöscht.",
  "settings.recycleBinRetentionDaysInvalid":
    "Gib eine ganze Zahl von Tagen zwischen {{min}} und {{max}} ein.",
  "settings.recycleBinEffectivePaths": "Gelöschte Dateien landen derzeit in:",
  "settings.recycleBinNoEffectivePaths":
    "Es sind noch keine Bibliotheks-Stammordner konfiguriert.",
  "settings.recycleBinValidationError":
    "Die automatische Bereinigung ist pausiert, bis dies behoben ist: {{error}}",
  "settings.recycleBinRelocatedOne":
    "{{count}} recyceltes Element in den neuen Ordner verschoben.",
  "settings.recycleBinRelocatedOther":
    "{{count}} recycelte Elemente in den neuen Ordner verschoben.",
  "settings.recycleBinRelocationFailedOne":
    "{{count}} recyceltes Element konnte nicht verschoben werden:",
  "settings.recycleBinRelocationFailedOther":
    "{{count}} recycelte Elemente konnten nicht verschoben werden:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Papierkorbeinstellungen gespeichert, aber einige recycelte Elemente konnten nicht verschoben werden.",
  "appUpgrade.title": "Anwendungsaktualisierung",
  "appUpgrade.subtitle": "Version und Aktualisierungsverwaltung",
  "appUpgrade.upgradeNow": "Jetzt aktualisieren",
  "appUpgrade.confirmTitle": "Anwendung aktualisieren?",
  "appUpgrade.confirmDescription": "Auf {{version}} aktualisieren?",
  "appUpgrade.confirmAction": "Aktualisierung starten",
  "appUpgrade.restartNotice":
    "Scryer wird während der Aktualisierung neu gestartet.",
  "appUpgrade.uacNotice": "Windows zeigt eine lokale Berechtigungsabfrage an.",
  "appUpgrade.startFailed": "Aktualisierung konnte nicht gestartet werden.",
  "appUpgrade.targetChanged":
    "Die verfügbare Aktualisierung hat sich geändert. Prüfen Sie sie und versuchen Sie es erneut.",
  "appUpgrade.loading": "Aktualisierungsstatus wird geladen…",
  "appUpgrade.currentVersion": "Aktuelle Version",
  "appUpgrade.availableVersion": "Verfügbare Version",
  "appUpgrade.noUpdate": "Keine Aktualisierung verfügbar",
  "appUpgrade.installationKind": "Installationsart",
  "appUpgrade.managementOwner": "Aktualisierungsverwaltung",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Betreiber",
  "appUpgrade.eligibility": "Aktualisierungsberechtigung",
  "appUpgrade.eligibility.eligible":
    "Diese Installation kann in der Anwendung aktualisiert werden.",
  "appUpgrade.eligibility.managed_by_docker":
    "Diese Installation wird von Docker verwaltet.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Diese Installation wird von Homebrew verwaltet.",
  "appUpgrade.eligibility.managed_by_winget":
    "Diese Installation wird von winget verwaltet.",
  "appUpgrade.eligibility.windows_supervised":
    "Diese Windows-Installation wird extern verwaltet.",
  "appUpgrade.eligibility.disabled_by_operator":
    "In-App-Aktualisierungen wurden vom Betreiber deaktiviert.",
  "appUpgrade.eligibility.unsupported_layout":
    "Dieses Installationslayout wird nicht unterstützt.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "Das Installationsverzeichnis ist nicht beschreibbar.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS führt Scryer aus einer temporären Kopie aus. Verschieben Sie Scryer in den Programme-Ordner und öffnen Sie es von dort.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer läuft von einem schreibgeschützten Volume. Ziehen Sie Scryer in den Programme-Ordner und öffnen Sie es von dort.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Diese App wurde nicht von der Scryer-App gestartet und kann nach einer Aktualisierung nicht neu gestartet werden.",
  "appUpgrade.eligibility.unknown":
    "Die Aktualisierungsberechtigung ist nicht verfügbar.",
  "appUpgrade.rebootRequired":
    "Starten Sie Windows neu, um die Aktualisierung abzuschließen.",
  "appUpgrade.activeRun": "Aktualisierung läuft",
  "appUpgrade.latestRun": "Letzte Aktualisierung",
  "appUpgrade.runStatusLabel": "Status: {{status}}",
  "appUpgrade.runStatus.queued": "In Warteschlange",
  "appUpgrade.runStatus.discovering": "Vorbereitung",
  "appUpgrade.runStatus.running": "Läuft",
  "appUpgrade.runStatus.completed": "Abgeschlossen",
  "appUpgrade.runStatus.warning": "Mit Warnungen abgeschlossen",
  "appUpgrade.runStatus.failed": "Fehlgeschlagen",
  "appUpgrade.phase.checking": "Prüfen",
  "appUpgrade.phase.downloading": "Herunterladen",
  "appUpgrade.phase.verifying": "Überprüfen",
  "appUpgrade.phase.staging": "Bereitstellen",
  "appUpgrade.phase.applying": "Anwenden",
  "appUpgrade.phase.awaiting_elevation": "Warte auf Berechtigung",
  "appUpgrade.phase.restarting": "Neustart",
  "appUpgrade.phase.reboot_required": "Neustart erforderlich",
  "appUpgrade.phase.unknown": "Wird ausgeführt",
  "appUpgrade.downloadProgress": "{{downloaded}} von {{total}} heruntergeladen",
  "appUpgrade.downloadedBytes": "{{downloaded}} heruntergeladen",
  "appUpgrade.operatorGuidance": "Vom Betreiber verwaltete Aktualisierung",
  "appUpgrade.guidance.winget":
    "Führen Sie diesen Befehl in einem erhöhten Terminal aus.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Ziehen Sie das neue Image und erstellen Sie den Container mit Ihrer Bereitstellungskonfiguration neu.",
  "appUpgrade.guidance.homebrew": "Führen Sie diesen Befehl im Terminal aus.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "In-App-Aktualisierungen sind per Umgebungsvariable deaktiviert.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Verwenden Sie die vom Betreiber bereitgestellte Aktualisierungsmethode.",
  "appUpgrade.installationKind.portable": "Portabel",
  "appUpgrade.installationKind.directMsi": "Direktes MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS-App",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows-überwacht",
  "appUpgrade.installationKind.disabled": "Deaktiviert",
  "appUpgrade.installationKind.unsupported": "Nicht unterstützt",
  "appUpgrade.success": "Auf {{version}} aktualisiert",
  "appUpgrade.failed": "Aktualisierung fehlgeschlagen.",
  // ── Lifecycle rules ──
  "settings.lifecycleRules": "Lebenszyklusregeln",
  "nav.rules": "Regeln",
  "settings.rulesScoring": "Bewertungsregeln",
  "settings.lifecycleNavRules": "Regeln",
  "settings.lifecycleNavTry": "Regel ausprobieren",
  "settings.lifecycleNavHistory": "Verlauf",
  "settings.lifecycleRuleAction": "Aktion",
  "settings.lifecycleActionSequence": "Aktionsfolge",
  "settings.lifecycleSequenceObserveOnly": "Nur Probelauf",
  "settings.lifecycleSequenceHistoryWaiting":
    "wartet auf einen früheren Schritt",
  "settings.lifecycleSequenceHistorySearchRequested": "Suche angefordert",
  "settings.lifecycleSequenceHistorySearchAccepted": "angenommen",
  "settings.lifecycleSequenceHistoryJob": "Auftrag {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Überwachung aufheben",
  "settings.lifecycleSequenceStepDeleteFiles": "Dateien löschen",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Qualitätsprofil ändern",
  "settings.lifecycleSequenceStepSearch": "Suchen",
  "settings.lifecycleSequenceStepAddTags": "Tags hinzufügen",
  "settings.lifecycleSequenceStepRemoveTags": "Tags entfernen",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles":
    "Titel und Dateien löschen",
  "settings.lifecycleRuleView": "Ansehen",
  "settings.lifecycleRuleViewTitle": "Integrierte Regel ansehen",
  "settings.lifecycleRuleSystemOwnedNote":
    "Diese Regel ist Teil von Scryer und kann nicht bearbeitet werden. Ihren Zustand legen Sie in der Regelliste fest.",
  "settings.lifecycleSwitchEnabled": "Lebenszyklus",
  "settings.lifecycleSwitchEnabledHelp":
    "Regeln auf dieser Instanz auswerten und ihre Kandidaten anzeigen.",
  "settings.lifecycleSwitchActionsPaused": "Alle Aktionen pausieren",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Während der Pause erfassen aktivierte Regeln weiter Kandidaten, aber nichts wird aus der Überwachung genommen, geändert oder gelöscht.",
  "settings.lifecycleSwitchesLocked":
    "Zum Lesen der Lebenszyklus-Schalter ist die Berechtigung für Systemeinstellungen nötig. Frag einen Administrator, ob Lebenszyklusregeln aktiv und Aktionen pausiert sind.",
  "settings.lifecycleSwitchesUpdated":
    "Lebenszyklus-Einstellungen aktualisiert.",
  "settings.lifecycleUnpauseConfirmTitle": "Lebenszyklus-Aktionen fortsetzen?",
  "settings.lifecycleUnpauseConfirmBody":
    "Aktivierte Regeln handeln an ihren Kandidaten, sobald die jeweilige Schonfrist abläuft, auch Regeln, die Dateien löschen.",
  "settings.lifecycleUnpauseConfirmAction": "Aktionen fortsetzen",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Lebenszyklusregeln sind für diese Instanz nicht eingeschaltet, daher werden keine Kandidaten angezeigt.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Alle Regeln sind deaktiviert, daher wird nichts ausgewertet. Setze zuerst eine Regel auf „Probelauf“.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} löscht Dateien. Einmal aktiviert, handelt sie an den Kandidaten unten, sobald die jeweilige Schonfrist abläuft, sofern Aktionen nicht pausiert sind.",
  "settings.lifecycleArmDestructiveTitle":
    "Eine Regel aktivieren, die Dateien löscht?",
  "settings.lifecycleRuleGraceDays": "Karenztage",
  "settings.lifecycleRuleGraceDaysHelp":
    "Tage nach der ersten Übereinstimmung der Regel, bevor die Aktion ausgeführt würde (es werden noch keine Aktionen ausgeführt).",
  "settings.lifecycleRuleScheduleHelp":
    "Jede Regel läuft nach ihrem eigenen Zeitplan. Ein Lauf wertet die Regel aus und wendet sie dann auf die Kandidaten an, deren Schonfrist abgelaufen ist. Eine Änderung des Zeitplans behält den Zustand der Regel. Tägliche, wöchentliche und Cron-Zeiten verwenden die lokale Zeit des Servers.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Diese Regel läuft nie von selbst. Starte sie unter „Läufe und Verlauf“.",
  "settings.lifecycleRuleLibraries": "Bibliotheksbereich",
  "settings.lifecycleRuleLibrariesHelp":
    "Lassen Sie alle Bibliotheken unmarkiert, damit die Regel für die gesamte Sammlung gilt.",
  "settings.lifecycleRuleLibrariesAll": "Alle Bibliotheken",
  "settings.lifecycleRuleCreate": "Lebenszyklusregel erstellen",
  "settings.lifecycleRuleUpdate": "Lebenszyklusregel aktualisieren",
  "settings.lifecycleRuleCopy": "Als neue Regel kopieren",
  "settings.lifecycleRuleCreateNew": "Neue Lebenszyklusregel erstellen",
  "settings.lifecycleRuleValidationRequired":
    "Name, Matcher-Quelltext und eine Aktion sind erforderlich.",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "Nicht gespeicherte Änderungen verwerfen?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "Der Lebenszyklusregel-Editor enthält nicht gespeicherte Änderungen, die verloren gehen.",
  "settings.lifecycleRuleDeleting": "Lebenszyklusregel {{name}} löschen?",
  "settings.noLifecycleRulesFound": "Noch keine Lebenszyklusregeln.",
  "settings.lifecycleActionDoNothing": "Nichts tun",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Bereich nicht mehr überwachen, Dateien behalten",
  "settings.lifecycleActionDeleteTitleAndFiles":
    "Titel und zugehörige Dateien löschen",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Titel nicht mehr überwachen, alle Dateien löschen",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Serie nicht mehr überwachen, vorhandene Dateien löschen",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Bereich nicht mehr überwachen, dessen Dateien löschen",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Staffel nicht mehr überwachen, deren Dateien löschen und die Serie löschen, wenn sie leer ist",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Staffel nicht mehr überwachen und die Serie nicht mehr überwachen, wenn sie leer ist",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Qualitätsprofil ändern und suchen, wenn es sich geändert hat",
  "settings.lifecyclePreviewTitle": "Vorschau",
  "settings.lifecyclePreviewSubtitle":
    "Führen Sie den Matcher gegen echte Titel aus. Die Vorschau liest nur: Sie meldet, was übereinstimmen würde, und ändert nichts.",
  "settings.lifecyclePreviewLibrary": "Bibliothek",
  "settings.lifecyclePreviewLibraryPlaceholder": "Bibliothek auswählen",
  "settings.lifecyclePreviewLimit": "Titel",
  "settings.lifecyclePreviewLimitHelp": "Bis zu {{max}} Titel pro Durchlauf.",
  "settings.lifecyclePreviewRun": "Vorschau ausführen",
  "settings.lifecyclePreviewRunning": "Vorschau läuft...",
  "settings.lifecyclePreviewNoTitles": "Es wurden keine Titel ausgewertet.",
  "settings.lifecyclePreviewColOutcome": "Ergebnis",
  "settings.lifecyclePreviewColReasons": "Begründungscodes",
  "settings.lifecyclePreviewOutcomeMatch": "TREFFER",
  "settings.lifecyclePreviewOutcomeNoMatch": "KEIN TREFFER",
  "settings.lifecyclePreviewOutcomeUnknown": "UNBEKANNT",
  "settings.lifecyclePreviewOutcomeError": "FEHLER",
  "settings.lifecyclePreviewMeta": "Ausgewertet {{time}} · Matcher {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Regel",
  "settings.lifecyclePreviewRuleSelectPlaceholder":
    "Gespeicherte Regel auswählen",
  "settings.lifecycleRuleUpdated": "Lebenszyklusregel aktualisiert.",
  "settings.lifecycleRuleCreated":
    "Lebenszyklusregel erstellt und deaktiviert gespeichert.",
  "settings.lifecycleRuleDeleted": "Lebenszyklusregel {{name}} gelöscht.",
  "settings.lifecycleRuleState": "Zustand",
  "settings.lifecycleRuleStateHelp":
    "Deaktivierte Regeln werden nie ausgewertet. Ein Probelauf erfasst Kandidaten, ohne zu handeln. Aktivierte Regeln handeln an ihren Kandidaten, sobald die jeweilige Schonfrist abgelaufen ist.",
  "settings.lifecycleRuleStateUpdated": "{{name}} aktualisiert.",
  "settings.lifecycleRuleStateDisabled": "Deaktiviert",
  "settings.lifecycleRuleStateDisabledHelp": "Wird nie ausgewertet.",
  "settings.lifecycleRuleStateDryRun": "Probelauf",
  "settings.lifecycleRuleStateDryRunHelp":
    "Erfasst Kandidaten; führt keine Aktion aus.",
  "settings.lifecycleRuleStateEnabled": "Aktiviert",
  "settings.lifecycleRuleStateEnabledHelp":
    "Handelt an Kandidaten, wenn ihre Schonfrist abläuft.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Seit der Aktivierung bearbeitet. Prüfe die Kandidaten und aktiviere sie erneut.",
  "settings.lifecycleRuleSystemOwned": "Integriert",

  // ── Lebenszyklusregeln — Instanzstatus ──

  // ── Lebenszyklusregeln — Instanzschalter ──

  // ── Lebenszyklusregeln — Modus und Scharfschaltung ──
  "settings.lifecycleArmDestructiveLoading":
    "Die Kandidaten dieser Regel werden gezählt…",
  "settings.lifecycleArmDestructiveCount":
    "Auf {{count}} Kandidaten könnte gewirkt werden.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Diese Regel hält derzeit keine Kandidaten, auf die gewirkt werden könnte.",
  "settings.lifecycleArmDestructiveCountChanged":
    "Die Anzahl hat sich beim Lesen geändert: Diese Regel hält jetzt {{count}}. Prüfen Sie die Zahl und bestätigen Sie erneut.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Mir ist bewusst, dass diese Regel Dateien von {{count}} Titeln löschen kann.",
  "settings.lifecycleArmDestructiveConfirm": "Aktivieren",
  "settings.lifecycleCandidatesTitle": "Bald entfernt",
  "settings.lifecycleCandidatesSubtitle":
    "Titel, auf die eine Regel zutrifft, die am frühesten fälligen zuerst. Hier wurde noch nichts ausgeführt.",

  // ── Lebenszyklusregeln — Kandidaten ──
  "settings.lifecycleCandidatesFilterRule": "Regel",
  "settings.lifecycleCandidatesFilterState": "Status",
  "settings.lifecycleCandidatesFilterLibrary": "Bibliothek",
  "settings.lifecycleCandidatesAllRules": "Alle Regeln",
  "settings.lifecycleCandidatesAllStates": "Alle Status",
  "settings.lifecycleCandidatesAllLibraries": "Alle Bibliotheken",
  "settings.lifecycleCandidatesColRule": "Regel",
  "settings.lifecycleCandidatesColState": "Status",
  "settings.lifecycleCandidatesColFirstMatched": "Erster Treffer",
  "settings.lifecycleCandidatesColDue": "Fällig",
  "settings.lifecycleCandidatesHeldSince": "Zurückgehalten seit {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Keine Kandidaten passen zu diesen Filtern.",
  "settings.lifecycleCandidateExclude": "Diesen Titel ausschließen",
  "settings.lifecycleCandidateStateObserving": "Beobachtend",
  "settings.lifecycleCandidateStatePendingAction": "Aktion ausstehend",
  "settings.lifecycleCandidateStateDue": "Fällig",
  "settings.lifecycleCandidateStateExecuting": "Wird ausgeführt",
  "settings.lifecycleCandidateStateSucceeded": "Erfolgreich",
  "settings.lifecycleCandidateStateFailed": "Fehlgeschlagen",
  "settings.lifecycleCandidateStateCanceled": "Abgebrochen",
  "settings.lifecycleCandidateStateExcluded": "Ausgeschlossen",
  "settings.lifecycleCandidateStateBlocked": "Blockiert",
  "settings.lifecycleCountdownDueNow": "Jetzt fällig",
  "settings.lifecycleCountdownInMinutes": "in {{count}} Min.",
  "settings.lifecycleCountdownInHours": "in {{count}} Std.",
  "settings.lifecycleCountdownInDays": "in {{count}} T.",
  "settings.lifecycleCountdownOverdueMinutes": "seit {{count}} Min. überfällig",
  "settings.lifecycleCountdownOverdueHours": "seit {{count}} Std. überfällig",
  "settings.lifecycleCountdownOverdueDays": "seit {{count}} T. überfällig",

  // ── Lebenszyklusregeln — Läufe und Verlauf ──
  "settings.lifecycleRunScope": "Umfang",
  "settings.lifecycleRunScopeAll": "Alle Regeln",
  "settings.lifecycleRunEvaluationNow": "Jetzt auswerten",
  "settings.lifecycleRunEvaluationRunning": "Wird ausgewertet…",
  "settings.lifecycleRunActionsNow": "Aktionen jetzt ausführen",
  "settings.lifecycleRunActionsRunning": "Aktionen laufen…",
  "settings.lifecycleRunActionsNeedsRule":
    "Wähle oben eine Regel, um sie jetzt auszuführen.",
  "settings.lifecycleRunActionsHeldHelp":
    "Beim sofortigen Ausführen wird die Regel zuerst ausgewertet, wie bei jedem geplanten Lauf, sodass zurückgehaltene Titel erneut betrachtet werden. Ein Titel, den die Auswertung hinzufügt und der bereits fällig ist, etwa bei einer Regel ohne Schonfrist, wird im selben Lauf behandelt, einschließlich Löschungen.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Wähle die Regel, die ausgeführt werden soll. Regeln handeln nur für sich selbst, daher braucht das sofortige Ausführen genau eine Regel.",
  "settings.lifecycleRunStarted": "Lauf gestartet.",
  "settings.lifecycleRunNotStarted": "Nichts gestartet: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Auswertungsläufe",
  "settings.lifecycleEvaluationRunsEmpty":
    "Noch keine Auswertungsläufe aufgezeichnet.",
  "settings.lifecycleActionRunsTitle": "Aktionsläufe",
  "settings.lifecycleActionRunsEmpty": "Noch keine Aktionsläufe aufgezeichnet.",
  "settings.lifecycleRunColStarted": "Gestartet",
  "settings.lifecycleRunColStatus": "Status",
  "settings.lifecycleRunColCounts": "Zählungen",
  "settings.lifecycleRunColDuration": "Dauer",
  "settings.lifecycleRunCounts":
    "{{evaluated}} ausgewertet · {{matched}} getroffen · {{noMatch}} kein Treffer · {{unknown}} unbekannt · {{errors}} Fehler",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "Rev. {{revision}}",
  "settings.lifecycleRunStatusRunning": "Läuft",
  "settings.lifecycleRunStatusSucceeded": "Erfolgreich",
  "settings.lifecycleRunStatusFailed": "Fehlgeschlagen",
  "settings.lifecycleRunStatusHeld": "Zurückgehalten",
  "settings.lifecycleRunStatusAlreadySatisfied": "Bereits erfüllt",
  "settings.lifecycleRunStatusSkipped": "Übersprungen",
  "settings.lifecycleActionRunColAttempt": "Versuch",

  // ── Lebenszyklusregeln — Ausschlüsse ──
  "settings.lifecycleExclusionsTitle": "Ausschlüsse",
  "settings.lifecycleExclusionsSubtitle":
    "Titel, auf die eine Lebenszyklusregel niemals wirken darf. Ein globaler Ausschluss gilt für jede Regel.",
  "settings.lifecycleExclusionsEmpty": "Keine Ausschlüsse.",
  "settings.lifecycleExclusionColScope": "Umfang",
  "settings.lifecycleExclusionColReason": "Grund",
  "settings.lifecycleExclusionColCreated": "Hinzugefügt",
  "settings.lifecycleExclusionScopeGlobal": "Alle Regeln",
  "settings.lifecycleExclusionRemove": "Ausschluss entfernen",
  "settings.lifecycleExclusionRemoved": "Ausschluss für {{title}} entfernt.",
  "settings.lifecycleExclusionRemoving": "Ausschluss für {{title}} entfernen?",
  "settings.lifecycleExcludeTitle": "Von Lebenszyklusregeln ausschließen",
  "settings.lifecycleExcludeBody":
    "{{title}} wird ab der nächsten Auswertung ausgeschlossen, und der zugehörige Kandidat wechselt auf ausgeschlossen.",
  "settings.lifecycleExcludeScope": "Umfang",
  "settings.lifecycleExcludeScopeGlobal": "Alle Regeln",
  "settings.lifecycleExcludeReason": "Grund",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Warum dieser Titel ausgeschlossen wird (optional)",
  "settings.lifecycleExcludeConfirm": "Ausschließen",
  "settings.lifecycleExcluded":
    "{{title}} von Lebenszyklusregeln ausgeschlossen.",
  "settings.refLifecycleTitle": "Referenz der Lebenszyklus-Eingabe",
  "settings.refLifecycleIntro":
    "Jede Lebenszyklusregel erhält ein input-Objekt pro Element: input.subject bezeichnet, was ausgewertet wird, input.library sagt, wo es liegt, input.facts enthält den Fakten-Snapshot, und die Auswertungshülle liegt direkt auf input. Ein Fakt ist ein einfacher Wert, und der Schlüssel fehlt einfach, wenn es nichts zu melden gibt — schreibe also input.facts.monitored, keine Statusprüfung. Liest eine Regel einen Fakt, den Scryer für dieses Element nicht beobachten konnte, hält Scryer das Element für dich zurück; diese Absicherung musst du nie selbst schreiben.",
  "settings.refLifecycleOutputTitle": "Regelausgabe",
  "settings.refLifecycleOutputIntro":
    "Eine Regel legt fest, was zu tun ist, indem sie actions definiert, dazu optional unknown und reasons. Ein Element trifft zu, wenn mindestens eine Aktion dafür gilt. Eine Entscheidung, die nicht genau diese Form hat, wird abgelehnt statt umgewandelt.",
  "settings.refLifecycleOutputUnknown":
    "unknown — Boolean. Setze es, wenn die Regel selbst nicht genug sieht, um zu entscheiden; unknown hat immer Vorrang vor einem Treffer. Fakten, die Scryer nicht beobachten konnte, werden bereits für dich behandelt, dies ist also nur für deine eigenen Einschätzungen.",
  "settings.refLifecycleOutputReasons":
    "reasons — eine Liste oder Menge von bis zu 32 kurzen Maschinencodes mit je höchstens 120 Zeichen, die die Entscheidung erklären. Sie werden beim Kandidaten gespeichert und in der Vorschau angezeigt.",
  "settings.refLifecycleOutputNoPackage":
    "Schreibe keine package- oder import-Zeile. Scryer fügt beide beim Speichern der Regel hinzu und entfernt sie für den Editor wieder.",
  "settings.refLifecycleSectionInput": "— Die Auswertungshülle",
  "settings.refLifecycleInputSchemaVersion":
    "Version des Lebenszyklus-Eingabedokuments, für das diese Regel geschrieben ist",
  "settings.refLifecycleInputEvaluationTime":
    "RFC3339-Zeitpunkt, einmal pro Lauf erfasst, sodass jedes Element mit derselben Uhr verglichen wird. Verwende ihn für Datumsberechnungen — time.now_ns() existiert, würde aber dasselbe Element bei einer Wiederholung anders entscheiden lassen.",
  "settings.refLifecycleSectionSubject":
    "— Der ausgewertete Titel, die Staffel oder die Folge",
  "settings.lifecycleFileSummary": "{{count}} Dateien · {{size}}",
  "settings.lifecycleTestTitle": "Titel zum Testen auswählen",
  "settings.lifecyclePreviewExcluded": "Von Aktionen ausgenommen",
  "settings.lifecyclePreviewEstimatedDue": "Bei Treffer jetzt: {{time}}",
  "settings.lifecyclePreviewDue": "Ende der Schonfrist: {{time}}",
  "settings.lifecyclePreviewSubject": "Testelement",
  "settings.lifecyclePreviewSample": "Bibliotheksstichprobe",
  "settings.lifecycleRuleTemplate": "Vorlage",
  "settings.lifecycleRuleTemplatePlaceholder": "Mit einer Vorlage beginnen",
  "settings.lifecycleFileDeleted": "Gelöscht",
  "settings.lifecycleFilePending": "Ausstehend",
  "settings.lifecycleFileColPath": "Datei",
  "settings.lifecycleFileResults": "Dateiergebnisse",
  "settings.lifecycleFileProgress":
    "{{completed}} gelöscht · {{remaining}} verbleibend",
  "settings.refLifecycleSubjectId":
    "Scryer-ID des Titels, der Sammlung oder der Folge für den gewählten Bereich",
  "settings.refLifecycleCollectionId":
    "ID der zugehörigen Staffelsammlung für Staffel- und Folgenelemente, falls bekannt",
  "settings.refLifecycleSubjectKind":
    "Ausgewertete Granularität: title, season oder episode",
  "settings.refLifecycleSubjectTitleId":
    "Scryer-Kennung des Titels, zu dem das Element gehört",
  "settings.refLifecycleSubjectSeasonNumber":
    "Staffelnummer für Staffel- und Folgenelemente, falls bekannt",
  "settings.refLifecycleSubjectEpisodeId":
    "Folgenkennung; nur bei Folgenelementen vorhanden",
  "settings.refLifecycleSubjectFacet":
    "Medienfacette des Titels (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Anzeigename des Titels, der Staffel oder der Folge",
  "settings.refLifecycleSubjectYear":
    "Erscheinungsjahr des Titels, falls bekannt",
  "settings.refLifecycleSectionLibrary":
    "— Die Bibliothek, in der das Element liegt",
  "settings.refLifecycleLibraryId":
    "Kennung der Bibliothek, die das Element enthält",
  "settings.refLifecycleLibraryName": "Anzeigename dieser Bibliothek",
  "settings.refLifecycleSectionQualityProfile":
    "— Das Qualitätsprofil, für das diese Auswertung gilt",
  "settings.refLifecycleQualityProfileId":
    "ID des Qualitätsprofils, sofern bekannt",
  "settings.refLifecycleQualityProfileName":
    "Name des Qualitätsprofils, sofern bekannt",
  "settings.refLifecycleQualityProfileMain":
    "Ob es das Hauptqualitätsprofil des Titels ist",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" entscheidet titelweite Aktionen über alle Dateien; "quality_profile" entscheidet Datei-, Such-, Qualitätsprofil- und Untertitelaktionen nur für die Dateien dieses Profils',
  "settings.refLifecycleSectionSeason": "Staffel (nur Staffel-Aktionsköpfe)",
  "settings.refLifecycleSeasonId": "ID der Staffel, über die entschieden wird.",
  "settings.refLifecycleSeasonFacts":
    "Die eigenen Fakten der Staffel, gelesen von Staffel-Aktionsköpfen wie delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Beobachtungshüllen für die Fakten der Staffel.",
  "settings.refLifecycleSectionEpisode": "Folge (nur Folgen-Aktionsköpfe)",
  "settings.refLifecycleEpisodeId":
    "ID der Episode, über die entschieden wird.",
  "settings.refLifecycleEpisodeNumber":
    "Folgennummer innerhalb der Staffel, falls bekannt.",
  "settings.refLifecycleEpisodeFacts":
    "Die eigenen Fakten der Folge, gelesen von Folgen-Aktionsköpfen wie delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Beobachtungshüllen für die Fakten der Folge.",
  "settings.refLifecycleFactsStorageRoots":
    "Ein Eintrag für jeden konfigurierten Stammordner, auf dem Dateien des Elements liegen, mit dem freien Speicher dieses Stammordners. Unbekannt, wenn einer dieser Stammordner nicht gelesen werden kann.",
  "settings.refLifecycleSectionStorageRoots": "Speicher-Stammordner",
  "settings.refLifecycleStorageRootId": "ID des eingerichteten Stammordners.",
  "settings.refLifecycleStorageRootPath":
    "Pfad des konfigurierten Stammordners.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Freie Bytes auf dem Volume des Stammordners.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Gesamte Bytes auf dem Volume des Stammordners.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Freier Speicher auf dem Volume des Stammordners in Prozent der Gesamtgröße.",
  "settings.refLifecycleFactsStorageRootsValue":
    "Die Stammordner, auf denen Dateien des Elements liegen, falls bekannt.",
  "settings.refLifecycleSectionFacts":
    "— Der Fakten-Snapshot; jeder Fakt ist ein einfacher Wert, und der Schlüssel fehlt, wenn der Fakt nicht vorhanden ist oder nicht beobachtet werden konnte",
  "settings.refLifecycleFactsMonitored": "Ob das Element überwacht wird",
  "settings.refLifecycleFactsTags":
    "Benutzerdefinierte Tags, vom zugehörigen Titel geerbt, in Kleinbuchstaben, aus der Tag-Registry, die ein Administrator in den Einstellungen pflegt; reservierte scryer:-Einstellungseinträge sind ausgenommen",
  "settings.refLifecycleFactsQualityProfileId":
    "Vom zugehörigen Titel geerbtes Qualitätsprofil",
  "settings.refLifecycleFactsAddedAt":
    "Wann das Element zur Bibliothek hinzugefügt wurde",
  "settings.refLifecycleFactsAddedByUserId":
    "Welcher Benutzer das Element hinzugefügt hat; fehlt, wenn ein Scan oder Entdecken es erstellt hat",
  "settings.refLifecycleFactsAddedByUsername":
    "Name des Benutzers, der das Element hinzugefügt hat",
  "settings.refLifecycleFactsRequested":
    "Ob eine Medienanfrage das Element erstellt hat",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Benutzer, die das Element angefragt haben: die einreichende Person plus weitere Anfragende",
  "settings.refLifecycleFactsRequestedByUsernames": "Namen dieser Anfragenden",
  "settings.refLifecycleFactsRequestedAt":
    "Wann der Titel zum ersten Mal angefragt wurde",
  "settings.refLifecycleFactsFirstImportedAt":
    "Wann zum ersten Mal eine Datei für das Element importiert wurde",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Wann das Element zuletzt ein Upgrade erhalten hat. Wird noch nicht erfasst, ist also immer unbekannt.",
  "settings.refLifecycleFactsHasFile":
    "Ob das Element mindestens eine Datei auf der Festplatte hat",
  "settings.refLifecycleFactsFileCount":
    "Wie viele Dateien das Element auf der Festplatte hat",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Gesamtgröße der Dateien des Elements auf der Festplatte",
  "settings.refLifecycleFactsFiles":
    "Die Dateien des Elements mit Mediendetails je Datei",
  "settings.refLifecycleFactsEpisodeCount":
    "Wie viele Folgen das Element umfasst",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Wie viele dieser Folgen eine Datei haben",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Wie viele dieser Folgen überwacht werden",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Wie viele dieser Folgen nicht überwacht werden, weil die Filler- oder Recap-Richtlinie sie überspringt",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Rang der Folge nach Ausstrahlungsdatum innerhalb ihrer Serie",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Rang der Staffel nach neuester geeigneter heruntergeladener Folge",
  "settings.refLifecycleFactsActiveDownloads":
    "Ob für das Element ein Download läuft. Wird noch nicht erfasst, ist also immer unbekannt.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Benutzer, die das Element gesehen haben. Bei einer Staffel oder ganzen Serie nur Benutzer, die jede ausgestrahlte Folge darin gesehen haben, einschließlich Folgen mit fehlenden Dateien. Künftige Folgen sind ausgenommen; ungeklärte Ausstrahlungsdaten oder unvollständige Signale sind unbekannt. Eine Staffel oder Serie ohne ausgestrahlte Folgen gilt nie als abgeschlossen.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Wann das Element zuletzt von irgendwem abgespielt wurde",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Namen der Benutzer, die das Element gesehen haben",
  "settings.refLifecycleFactsWatchedByUsers":
    "Jeder Benutzer, der das Element gesehen hat, mit seiner letzten Wiedergabe und der Anzahl seiner Wiedergaben",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Ob mindestens eine anfragende Person das Element abgespielt hat",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Ob jede anfragende Person das Element abgespielt hat",
  "settings.refLifecycleFactsRequestLeaseState":
    "Gesamtzustand der Anfrage-Reservierungen des Elements: none, dormant, active oder expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Wann die letzte aktive Reservierung des Elements abläuft",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Wie viele Anfrage-Reservierungen das Element noch halten",
  "move.dialogTitle": "Titel verschieben",
  "move.destinationLibrary": "Zielbibliothek",
  "move.destinationRoot": "Ziel-Stammverzeichnis",
  "move.destinationRootPlaceholder": "Stammverzeichnis wählen",
  "move.actionHeading": "Verschieben nach …",
  "move.actionDescription":
    "Die Dateien dieses Titels in einen anderen Stammordner oder in eine andere Bibliothek verschieben.",
  "move.actionButton": "Verschieben nach …",
  "move.kindRootHeading": "In einen anderen Stammordner verschieben",
  "move.kindLibraryHeading": "In eine andere Bibliothek verschieben",
  "move.noOtherRoots":
    "Diese Bibliothek hat keinen weiteren Stammordner als Ziel. Füge der Bibliothek einen hinzu oder verschiebe den Titel in eine andere Bibliothek.",
  "move.back": "Zurück",
  "move.next": "Weiter",
  "move.destinationNoSelection": "Es sind keine Titel ausgewählt.",
  "move.destinationMixedSourceLibraries":
    "Die Auswahl umfasst mehrere Bibliotheken; verschiebe jeweils nur eine Bibliothek.",
  "move.destinationCrossLibraryNotice":
    "Diese Titel verlassen ihre aktuelle Bibliothek und gehören danach zu {{library}}.",
  "move.transferIntoLibrary": "Wird nach {{library}} übertragen.",
  "move.sameNameWarning":
    "In {{library}} gibt es bereits einen Titel namens „{{title}}“. Scryer führt niemals anhand des Namens zusammen, daher bleiben nach dieser Übertragung zwei Titel mit diesem Namen bestehen.",
  "move.ambiguousDestinationHelp":
    "Mehrere Titel in der Zielbibliothek teilen die Identität dieses Titels, und Scryer rät nicht zwischen ihnen. Kläre die Identität zuerst in der Zielbibliothek und verschiebe diesen Titel dann erneut.",
  "move.ambiguousCandidateShared": "Teilt {{identities}}",
  "move.mergeStatement":
    "Wird mit „{{title}}“ zusammengeführt. Aus beiden wird ein Titel: Die Identität dieses Titels geht darin auf, und die Einstellungen von „{{title}}“ setzen sich durch.",
  "move.mergeSummaryHeading": "Was diese Zusammenführung bewirkt",
  "move.mergeNoDetails": "Diese Zusammenführung überträgt nichts weiter.",
  "move.mergeBlockedHeading":
    "Diese Zusammenführung kann nicht laufen: Diese Datensätze lassen sich nicht übertragen.",
  "move.mergeCarried":
    "{{files}} Mediendatei(en) und {{history}} Verlaufseinträge kommen mit.",
  "move.mergeDropped":
    "{{count}} weitere(r) Eintrag/Einträge des zusammengeführten Titels werden nicht übernommen und verfallen mit ihm.",
  "move.mergeRoleChangesHeading":
    "{{demotions}} Datei(en) werden zu zusätzlichen Kopien",
  "move.mergeRoleChangesHeadingPlain": "Dateirollen",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "„{{title}}“ hat für diese Episoden bereits eine Hauptdatei. Die ankommenden Dateien werden als zusätzliche Kopien behalten; nichts Vorhandenes wird ersetzt.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "„{{title}}“ hat bereits eine Hauptdatei. Die ankommende Datei wird als zusätzliche Kopie behalten; nichts Vorhandenes wird ersetzt.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Eine andere Datei dieser Verschiebung ist für diese Episoden bereits die Hauptdatei, daher werden diese als zusätzliche Kopien behalten.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Eine andere Datei dieser Verschiebung ist bereits die Hauptdatei, daher wird diese als zusätzliche Kopie behalten.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Diese Dateien sind hier unter zwei Episoden eingetragen, die am Ziel eine Episode sind. Dort wird jede nur einmal geführt.",
  "move.mergeRoleUnnamedFile": "Datei {{id}}",
  "move.catalogOnlyFastPath":
    "Diese Titel haben keine Dateien auf der Festplatte, daher ist dies eine reine Katalogzuordnung: nichts wird verschoben und es ist kein Modus nötig.",
  "move.selectDestinationPrompt":
    "Wähle ein Ziel-Stammverzeichnis, um den Plan zu sehen.",
  "move.previewLoading": "Plan wird erstellt…",
  "move.gatheringInfo": "Alle Informationen werden gesammelt …",
  "move.methodManaged": "Scryer verschiebt die Dateien",
  "move.methodManual": "Ich verschiebe die Dateien selbst",
  "move.manualLoading": "Ordneranweisungen werden geladen …",
  "move.manualInstructions":
    "Verschiebe die Dateien, komm dann zurück und klicke auf „Weiter“.",
  "move.changeDestination": "Ziel ändern",
  "move.manualMappingChanged":
    "Die Katalogorte haben sich geändert. Prüfe die aktualisierten Ordner, bevor du erneut auf „Weiter“ klickst.",
  "move.manualStructure":
    "Verwende die Zielordner unten und behalte Dateinamen und relative Verzeichnisse bei. „Weiter“ aktualisiert den Katalog und vertraut darauf, dass du die Dateien verschoben hast; Scryer prüft oder ändert sie nicht.",
  "move.manualSource": "Aktueller Ordner",
  "move.manualDestination": "Verschieben in Ordner",
  "move.retryInstructions": "Anweisungen neu laden",
  "move.previewFailed": "Vorschau des Verschiebens fehlgeschlagen.",
  "move.planChanged":
    "Der Plan hat sich seit deiner Vorschau geändert. Prüfe den neuen Plan vor dem Bestätigen.",
  "move.rePreview": "Erneut vorschauen",
  "move.summaryTitles": "Titel",
  "move.summaryFiles": "Dateien",
  "move.summarySize": "Gesamtgröße",
  "move.sampledItems": "Stichprobe",
  "move.blockedHeading": "{{count}} Titel können noch nicht verschoben werden",
  "move.blockedHelp":
    "Wähle sie ab, um den Rest zu verschieben, oder warte, bis ihre Arbeit fertig ist.",
  "move.deselect": "Abwählen",
  "move.deselectedCount": "{{count}} Titel aus diesem Verschieben entfernt.",
  "move.restoreSelection": "Auswahl wiederherstellen",
  "move.titleFileSummary": "{{files}} Datei(en) · {{size}}",
  "move.freeSpaceRequired":
    "Benötigt {{required}} am Ziel; {{available}} frei.",
  "move.freeSpaceUnknown": "unbekannt",
  "move.freeSpaceInsufficient": "Am Ziel ist nicht genug freier Speicher.",
  "move.startRefusedNoSpace":
    "Am Ziel ist nicht genug freier Speicher für diesen Verschiebevorgang. Geben Sie Speicher frei oder verschieben Sie weniger Titel und versuchen Sie es erneut.",
  "move.freeSpaceNotProbed":
    "Der Ziel-Datenträger konnte nicht gemessen werden.",
  "move.freeSpaceRecycleOtherVolume":
    "Der Papierkorb liegt auf einem anderen Datenträger und benötigt {{required}}.",
  "move.typedConfirmationPrompt": "Gib den Satz zum Bestätigen ein",
  "move.confirm": "Verschieben starten",
  "move.startFailed": "Das Verschieben konnte nicht gestartet werden.",
  "move.operationLoading": "Vorgang wird geladen…",
  "move.operationLoadFailed": "Der Vorgang konnte nicht geladen werden.",
  "move.operationMissing": "Diesen Vorgang gibt es nicht mehr.",
  "move.operationProgress": "Titel {{titles}} · Dateien {{files}} · {{bytes}}",
  "move.transferShowMore": "Mehr anzeigen",
  "move.groupShowing": "{{shown}} von {{total}} angezeigt",
  "move.groupShowMore": "{{count}} weitere anzeigen",
  "move.transferFilesForTitle": "Dateien für {{title}} anzeigen",
  "move.transferFilePath": "Datei",
  "move.transferCopyProgress": "Platzierung",
  "move.transferPlacementAwaitingComparison": "Wartet auf Vergleich",
  "move.transferVerifyProgress": "Prüfung",
  "move.transferNoFiles": "Keine Dateiübertragungen für diesen Titel.",
  "move.transferFileState.QUEUED": "In Warteschlange",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Wartet auf Speicher · Prüfung alle 2 Min.",
  "move.transferFileState.DUPLICATE": "Duplikat (keine Kopie)",
  "move.transferFileState.MOVING": "Wird verschoben",
  "move.transferFileState.VERIFYING": "Wird geprüft",
  "move.transferFileState.COMPARING": "Dateien werden verglichen",
  "move.transferFileState.RECORDING": "Ergebnis wird gespeichert",
  "move.transferFileState.DONE": "Fertig",
  "move.transferFileState.FAILED": "Fehler",
  "move.transferFileState.BLOCKED": "Blockiert",
  "move.transferFileState.CANCELED": "Abgebrochen",
  "move.transferFileState.NOT_PROCESSED": "Nicht verarbeitet",
  "move.transferShowLess": "Weniger anzeigen",
  "move.transferOverallProgress": "Gesamtfortschritt",
  "move.transferEstimating": "Wird geschätzt …",
  "move.transferDisconnected": "Verbindung wird wiederhergestellt …",
  "move.transferEta": "Noch etwa {{minutes}} Min.",
  "move.transferColumnTitle": "Titel",
  "move.transferColumnStatus": "Status",
  "move.transferColumnFiles": "Dateien fertig/gesamt",
  "move.transferColumnCurrentFile": "Aktuelle Datei",
  "move.transferColumnProgress": "Fortschritt",
  "move.transferRange": "{{from}}–{{to}} von {{total}}",
  "move.transferPrevious": "Zurück",
  "move.transferNext": "Weiter",
  "move.transferActive":
    "{{copying}} werden verschoben · {{verifying}} werden geprüft",
  "move.transferActiveRecording":
    "{{copying}} werden verschoben · {{verifying}} werden geprüft · {{recording}} werden gespeichert",
  "move.transferTitleRecording": "Ergebnisse werden gespeichert",
  "move.transferDetailPending": "Keine weiteren Details verfügbar.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} gegen {{to}} dedupliziert",
  "move.cancelAction": "Vorgang abbrechen",
  "move.cancelRequested":
    "Abbruch angefordert; der Vorgang stoppt beim nächsten Titel.",
  "move.cancelNotPossible": "Dieser Vorgang ist bereits abgeschlossen.",
  "move.cancelFailed": "Der Abbruch konnte nicht angefordert werden.",
  "move.cancelDraining": "Stoppt beim nächsten Titel",
  "move.resumeAction": "Fortsetzen",
  "move.resumeRequested": "Wird ab dem letzten geprüften Punkt fortgesetzt.",
  "move.resumeNotPossible": "Dieser Vorgang kann nicht fortgesetzt werden.",
  "move.resumeFailed": "Der Vorgang konnte nicht fortgesetzt werden.",
  "move.retryAction": "Erneut versuchen",
  "move.retryRequested": "Wird ab dem letzten geprüften Punkt erneut versucht.",
  "move.retryNotPossible": "Dieser Vorgang kann nicht erneut versucht werden.",
  "move.retryFailed": "Der Vorgang konnte nicht erneut versucht werden.",
  "move.abandonAction": "Aufgeben",
  "move.abandonRequested":
    "Aufgegeben. Seine Titel und Stammordner sind freigegeben; abgeschlossene Titel bleiben unverändert, und „Erneut versuchen“ verschiebt den Rest, sobald der Speicher wieder da ist.",
  "move.abandonNotPossible": "Dieser Vorgang wurde bereits gestoppt.",
  "move.abandonFailed": "Der Vorgang konnte nicht aufgegeben werden.",
  "move.stalledNoRunner": "Kein Ausführer",
  "move.stalledGuidance":
    "Kein Ausführer bearbeitet diesen Vorgang. Ist der Speicher wieder da, klicke auf „Fortsetzen“. Kommt er nicht zurück, klicke auf „Aufgeben“, um seine Titel und Stammordner freizugeben; danach steht „Erneut versuchen“ zur Verfügung.",
  "move.planAgainAction": "Neu planen",
  "move.planAgainTitleAction": "Diesen Titel neu planen",
  "move.planAgainFailed": "Der Verschiebedialog konnte nicht geöffnet werden.",
  "move.planAgainCatalogBlocked":
    "{{count}} Titel werden bei „Neu planen“ ausgelassen, weil ihre Katalogaktualisierung nach der Prüfung der Dateien nicht abgeschlossen wurde; „Erneut versuchen“ schließt sie ab.",
  "move.reason.ownership_conflict":
    "Ein anderer Vorgang hält noch einige dieser Titel oder Stammordner. Warte, bis er abgeschlossen ist (oder brich ihn ab), und versuche es dann erneut.",
  "move.reason.storage_error":
    "Eine Datei konnte nicht gelesen oder geschrieben werden. Aus der Quelle wurde nichts entfernt. Behebe das Speicherproblem (freier Speicher, Berechtigungen, Einhängepunkt) und versuche es dann erneut; bereits geprüfte Dateien werden nicht erneut kopiert.",
  "move.reason.verification_mismatch":
    "Eine kopierte Datei stimmte nicht mit ihrer Quelle überein. Die Quelle ist unangetastet, und der Kopie wird nicht vertraut. Versuche es erneut; schlägt dieselbe Datei wieder fehl, prüfe den Zieldatenträger.",
  "move.reason.stale_plan":
    "Nach der Vorschau hat sich etwas am Plan geändert. Abgeschlossene Titel sind konsistent. Plane die Verschiebung neu, um mit einer frischen Vorschau fortzufahren.",
  "move.reason.merge_unavailable":
    "Dieser Titel kann nicht mehr mit seinem Ziel zusammengeführt werden. Korrigiere den Zieltitel (oder wähle ihn ab) und plane die Verschiebung dann neu.",
  "move.reason.catalog_write_failed":
    "Die Dateien wurden kopiert und geprüft, aber die Katalogaktualisierung ist fehlgeschlagen. Aus der Quelle wurde nichts entfernt. Versuche es erneut, um die Katalogaktualisierung abzuschließen; plane keine neue Verschiebung für diesen Titel, bis sie gelingt.",
  "move.reason.source_cleanup_failed":
    "Die Verschiebung ist abgeschlossen, aber die alte Kopie konnte nicht entfernt werden. Versuche es erneut, um sie zu entfernen, oder bestätige, dass der Titel vom neuen Ort abgespielt wird, und lösche den alten Ordner selbst.",
  "move.reason.stranded":
    "Dieser Vorgang wurde angenommen, lief aber nie. Versuche es erneut oder plane die Verschiebung neu.",
  "move.reason.canceled":
    "An einer Titelgrenze abgebrochen. Abgeschlossene Titel bleiben unverändert; versuche es erneut, um den Rest zu verschieben.",
  "move.reason.abandoned":
    "Aufgegeben. Abgeschlossene Titel bleiben unverändert. Versuche es erneut, sobald der Speicher wieder da ist.",
  "move.reason.root_unavailable":
    "Ein Stammordner, den dieser Vorgang braucht, ist nicht verfügbar. Setze fort, sobald er wieder eingehängt ist, oder gib den Vorgang auf, um seine Titel freizugeben.",
  "move.class.ROOT_MOVE": "Verschieben in das Ziel-Stammverzeichnis",
  "move.class.CROSS_LIBRARY_TRANSFER": "Übertragung in eine andere Bibliothek",
  "move.class.CATALOG_ONLY": "Nur Katalog (keine Dateien auf der Festplatte)",
  "move.class.NO_OP": "Bereits am Ziel",
  "move.class.NEEDS_RESOLUTION": "Benötigt eine Entscheidung",
  "move.class.INCOMPATIBLE": "Kann dorthin nicht",
  "move.planKind.MOVE": "Verschiebungen",
  "move.planKind.RENAME": "Umbenennungen",
  "move.planKind.MERGE": "Zusammenführungen",
  "move.planKind.DEDUP": "Mögliche Zusammenführung identischer Dateien",
  "move.planKind.CATALOG_CHANGE": "Katalogänderungen",
  "move.planKind.ROLE_CHANGE": "Rollenänderungen",
  "move.planKind.NO_OP": "Ohne Änderung",
  "move.planKind.BLOCKED": "Blockiert",
  "move.planKind.UNMANAGED_CONTENT": "Nicht verwalteter Inhalt",
  "move.planKind.WARNING": "Warnungen",
  "move.operationState.QUEUED": "In Warteschlange",
  "move.operationState.PREPARING": "Vorbereitung",
  "move.operationState.MOVING": "Verschieben",
  "move.operationState.VERIFYING": "Prüfung",
  "move.transferDismiss": "Ausblenden",
  "move.operationState.RECONCILING": "Abgleich",
  "move.operationState.CLEANING_UP": "Aufräumen",
  "move.operationState.COMPLETED": "Abgeschlossen",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Mit Warnungen abgeschlossen",
  "move.operationState.CANCELED": "Abgebrochen",
  "move.operationState.FAILED": "Fehlgeschlagen",
  "move.checkpointState.PENDING": "Ausstehend",
  "move.checkpointState.MOVING": "Verschieben",
  "move.checkpointState.VERIFYING": "Prüfung",
  "move.checkpointState.RECONCILING": "Abgleich",
  "move.checkpointState.CLEANING_UP": "Aufräumen",
  "move.checkpointState.COMPLETED": "Abgeschlossen",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Mit Warnungen abgeschlossen",
  "move.checkpointState.SKIPPED": "Übersprungen",
  "move.checkpointState.BLOCKED": "Blockiert",
  "move.checkpointState.FAILED": "Fehlgeschlagen",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Wiederherstellung des Titelordners (Originale bleiben erhalten)",
  "move.operationType.FOLDER_REASSIGNMENT": "Ordnerneuzuordnung",
  "move.operationType.ROOT_MOVE": "Stammverzeichnis-Verschiebung",
  "move.operationType.ROOT_CHANGE": "Stammverzeichnis-Änderung",
  "move.operationType.ROOT_CONSOLIDATION": "Stammverzeichnis-Zusammenführung",
  "move.operationType.CROSS_LIBRARY_TRANSFER":
    "Bibliotheksübergreifende Übertragung",
  "move.toastPreparing": "Wird vorbereitet…",
  "move.toastTitlesProgress": "{{current}} / {{total}} Titel",
  "move.toastDoneSubtitle": "Verschieben abgeschlossen · {{count}} Titel",
  "move.toastWarningsSubtitle": "Mit Warnungen abgeschlossen · {{count}} Titel",
  "move.toastWarningsChip": "Einige Titel sollten in Aktivität geprüft werden.",
  "move.toastFailedSubtitle": "Verschieben fehlgeschlagen",
  "move.toastCanceledSubtitle": "Verschieben abgebrochen",
  "move.startedHeading":
    "Das Verschieben wurde gestartet. Verfolge es unter Aktivität.",
  "move.viewInActivity": "In Aktivität ansehen",
  "rootChange.rowAction": "Stammordner ändern",
  "rootChange.unavailableWhileUnsaved":
    "Speichern oder verwerfen Sie zuerst die offenen Änderungen an den Stammordnern.",
  "rootChange.dialogTitle": "Stammordner ändern",
  "rootChange.dialogDescription":
    "Alles auf {path} wird verschoben. Ein Vorgang über den gesamten Stammordner kann keinen Titel zurücklassen.",
  "rootChange.destinationHeading": "Wohin dieser Stammordner geht",
  "rootChange.destinationNewPath": "Ein neuer Pfad",
  "rootChange.destinationNewPathHelp":
    "Der Stammordner behält seine Identität und seine Titelzuordnungen; nur sein Pfad ändert sich.",
  "rootChange.destinationExistingRoot":
    "Ein anderer Stammordner dieser Bibliothek",
  "rootChange.destinationExistingRootHelp":
    "Dieser Stammordner wird in den gewählten überführt, und seine Konfiguration wird stillgelegt.",
  "rootChange.destinationNoOtherRoots":
    "Diese Bibliothek hat keinen weiteren Stammordner, in den überführt werden könnte.",
  "rootChange.destinationPathPlaceholder": "/mnt/neue-platte/filme",
  "rootChange.planChanged":
    "Der Plan hat sich seit der Vorschau geändert. Bitte erneut in der Vorschau ansehen, bevor Sie bestätigen.",
  "rootChange.previewFailed":
    "Vorschau dieser Stammordner-Änderung fehlgeschlagen.",
  "rootChange.previewing": "Der gesamte Stammordner wird gelesen.",
  "rootChange.preview": "Vorschau",
  "rootChange.confirm": "Starten",
  "rootChange.startFailed":
    "Diese Stammordner-Änderung konnte nicht gestartet werden.",
  "rootChange.startedHeading":
    "Die Stammordner-Änderung wurde gestartet. Verfolgen Sie sie unter Aktivität.",
  "rootChange.viewInActivity": "In Aktivität ansehen",
  "rootChange.identityKeepsRoot":
    "Dieser Stammordner behält seine Identität und alle {titles} Titelzuordnungen.",
  "rootChange.identityKeepsDefault":
    "Er bleibt der Standard-Stammordner dieser Bibliothek.",
  "rootChange.identityLosesDefault":
    "Er ist nicht mehr der Standard-Stammordner dieser Bibliothek.",
  "rootChange.consolidationStatement":
    "Alle {titles} Titel auf diesem Stammordner werden auf den gewählten Stammordner verschoben.",
  "rootChange.consolidationRetiresConfiguration":
    "Die Konfiguration des Quell-Stammordners wird stillgelegt, sobald alles angekommen ist und alle Papierkorb-Vorgänge abgeschlossen sind.",
  "rootChange.defaultTransfers":
    "Der Ziel-Stammordner wird zum Standard dieser Bibliothek, neue Inhalte landen also dort.",
  "rootChange.defaultStays":
    "Der Standard-Stammordner dieser Bibliothek ändert sich nicht.",
  "rootChange.accountingHeading": "Jeder Titel auf diesem Stammordner",
  "rootChange.accountingAssigned": "Zugeordnet",
  "rootChange.accountingRelocating": "Wird verschoben",
  "rootChange.accountingCatalogOnly": "Nur Katalog",
  "rootChange.accountingBlocked": "Blockiert",
  "rootChange.accountingDoesNotClose":
    "Die Zahlen ergeben nicht die Gesamtsumme. Bestätigen Sie diesen Plan nicht.",
  "rootChange.blockedTitlesHeading":
    "{count} Titel können nicht in diesen Vorgang aufgenommen werden.",
  "rootChange.blockedTitlesNoExclude":
    "Beheben Sie das vor dem Start. Ein Vorgang über den gesamten Stammordner kann keinen Titel zurücklassen.",
  "rootChange.groupsHeading": "Was diese Zusammenführung bewirkt",
  "rootChange.group.movingIntoUnusedFolders": "In freie Ordner",
  "rootChange.group.mergingWithDestinationTitles": "Zusammenführung",
  "rootChange.group.folderNameCollisions": "Ordnername belegt",
  "rootChange.group.mediaCollisions": "Mediendateiname belegt",
  "rootChange.group.dedupEligibleFiles": "Möglicherweise identisch",
  "rootChange.group.companionCollisions": "Begleitdateiname belegt",
  "rootChange.group.untrackedSourceEntries": "Unverfolgt in der Quelle",
  "rootChange.renamedFoldersHeading": "Ordner, deren Name sich ändert",
  "rootChange.renamedFoldersSampled":
    "Hier sind nur die ersten Ordner aufgeführt.",
  "rootChange.contentHeading": "Was auf diesem Stammordner liegt",
  "rootChange.contentManaged": "Verfolgte Medien",
  "rootChange.contentCompanions": "Begleitdateien",
  "rootChange.contentUnknown": "Unerklärt",
  "rootChange.contentSampled": "Hier sind nur die ersten Einträge aufgeführt.",
  "rootChange.unknownContentHelp":
    "{bytes} an Inhalten, die nichts verfolgt. Sie werden nie verschoben, nie gelöscht, und der alte Ort bleibt deshalb bestehen.",
  "rootChange.retirementHeading": "Der alte Ort danach",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Nur leere Verzeichnisse werden entfernt: {count} davon.",
  "rootChange.retirementVerificationFirst":
    "Nichts in der Quelle wird entfernt, bevor die Kopie am Ziel geprüft wurde.",
  "rootChange.retirementRetainedHeading": "Bleiben mit ihrem Inhalt bestehen:",
  "rootChange.retirementBlockedHeading":
    "Der alte Ort bleibt bestehen, bis das geklärt ist:",
  "rootChange.retirementPermitted":
    "Nichts hindert daran, den alten Ort stillzulegen.",
  "rootChange.verificationStatement":
    "{files} Dateien ({bytes}) werden am Ziel vollständig geprüft, bevor eine Quelle in den Papierkorb wandert.",
  "rootChange.insufficientSpace":
    "Am Ziel fehlen die dafür nötigen {required}.",
  "rootChange.typedConfirmationPrompt":
    "Geben Sie zur Bestätigung den Ausdruck ein",
  "rootChange.reason.root_identity_retained":
    "Der Stammordner behält seine Identität; nur sein Pfad ändert sich.",
  "rootChange.reason.catalog_only_root_change":
    "Keine verfolgten Dateien, also ist das eine reine Katalogzuordnung.",
  "rootChange.reason.title_blocked_for_root_change":
    "Dieser Titel kann noch nicht in die Stammordner-Änderung aufgenommen werden.",
  "rootChange.reason.unknown_root_content":
    "Inhalte am Stammordner, die kein Titel erklärt.",
  "rootChange.reason.source_retirement_blocked":
    "Der alte Ort kann noch nicht stillgelegt werden.",
  "rootChange.reason.file_outside_title_folder":
    "Eine verfolgte Datei außerhalb des Ordners ihres Titels.",
  "rootChange.reason.hardlinked_source":
    "Die Quelldatei hat weitere Hardlinks, die der Verschiebung nicht folgen.",
  "rootChange.reason.roots_consolidated":
    "Jeder Titel auf diesem Stammordner wird auf den Ziel-Stammordner verschoben.",
  "rootChange.reason.default_root_transferred":
    "Der Ziel-Stammordner wird zum Standard dieser Bibliothek.",
  "rootChange.reason.moves_into_unused_folder":
    "Wird in einen unbelegten Ordner verschoben.",
  "rootChange.reason.merges_with_destination_title":
    "Wird mit einem Zieltitel zusammengeführt, mit dem er eine Identität teilt.",
  "rootChange.reason.folder_name_uniqued":
    "Der Ordnername ist am Ziel belegt, daher wird dieser umbenannt.",
  "rootChange.reason.catalog_only_consolidation":
    "Keine verfolgten Dateien, also ist das eine reine Katalogzuordnung.",
  "rootChange.reason.destination_folder_exists":
    "Der Zielordner existiert bereits.",
  "rootChange.retirementBlocker.blocked_titles":
    "Einige Titel können nicht in den Vorgang aufgenommen werden.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Inhalte in der Quelle, die nichts erklärt.",
  "rootChange.refusal.root_change_path_not_absolute":
    "Geben Sie einen absoluten Pfad an.",
  "rootChange.refusal.root_change_paths_overlap":
    "Der neue Pfad liegt im alten oder umgekehrt.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Dieser Stammordner ist ein Symlink. Verweisen Sie ihn zuerst auf das echte Verzeichnis.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Dieser Stammordner ist gerade nicht lesbar, sein Inhalt lässt sich also nicht planen.",
  "rootChange.refusal.root_change_destination_not_empty":
    "Der neue Pfad enthält bereits Inhalte. Wählen Sie ein leeres oder ein neues Verzeichnis.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "Das übergeordnete Verzeichnis des neuen Pfads existiert nicht.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Dieser Pfad ist bereits als Stammordner einer anderen Bibliothek konfiguriert.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Dieser Pfad überschneidet sich mit dem benutzerdefinierten Papierkorb: Er darf den Papierkorb weder enthalten noch darin liegen.",
  "rootChange.refusal.root_change_mode_not_supported":
    "Bei einem Stammordnerwechsel werden die Dateien immer verschoben; „Dateien sind bereits dort“ wird hier nicht angeboten.",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Geben Sie einen absoluten Pfad an.",
  "rootChange.refusal.root_consolidation_same_root":
    "Ein Stammordner kann nicht in sich selbst überführt werden.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "Einer dieser Stammordner liegt im anderen.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Dieser Stammordner ist ein Symlink. Verweisen Sie ihn zuerst auf das echte Verzeichnis.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Dieser Stammordner ist gerade nicht lesbar, sein Inhalt lässt sich also nicht planen.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "Der Ziel-Stammordner ist gerade nicht lesbar, sein vorhandener Inhalt lässt sich also nicht berücksichtigen.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "Eine Zusammenführung verschiebt die Dateien immer; „Dateien sind bereits dort“ wird hier nicht angeboten.",
  "indexerSearch.queryPlaceholder":
    "Alle Indexer nach einem Release durchsuchen…",
  "indexerSearch.scope.indexers": "Indexer",
  "indexerSearch.scope.indexersAll": "Alle ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} ausgewählt",
  "indexerSearch.scope.indexersAllOption": "Alle Indexer",
  "indexerSearch.scope.categories": "Kategorien",
  "indexerSearch.advanced": "Erweitert",
  "indexerSearch.advanced.minSize": "Min. Größe",
  "indexerSearch.advanced.maxSize": "Max. Größe",
  "indexerSearch.advanced.minSeeders": "Min. Seeder",
  "indexerSearch.advanced.maxAge": "Max. Alter",
  "indexerSearch.advanced.limit": "Ergebnisgrenze",
  "indexerSearch.page.next": "Nächste Seite",
  "indexerSearch.page.localSort":
    "Sortierung und Filter gelten für diese Seite. Jede neue Seite folgt der Reihenfolge des Servers, neueste zuerst.",
  "indexerSearch.page.pending":
    "Einige Indexer suchen noch. Fahre fort, um nach weiteren Ergebnissen zu sehen.",
  "indexerSearch.error.capacity":
    "Der Suchcache ist voll. Starte eine neue Suche, nachdem andere Suchen abgeschlossen sind.",
  "indexerSearch.error.cursor":
    "Ein Indexer hat seinen Seitencursor wiederholt und kann diese Suche nicht fortsetzen.",
  "indexerSearch.error.offset":
    "Diese Suchfortsetzung ist ungültig. Starte die Suche erneut.",
  "indexerSearch.error.cancelled": "Diese Suche wurde abgebrochen.",
  "indexerSearch.error.expired":
    "Diese Seite ist abgelaufen. Starte die Suche erneut.",
  "indexerSearch.error.limited":
    "Alle ausgewählten Indexer pausieren gerade. Versuche es später erneut.",
  "indexerSearch.error.unavailable":
    "Kein ausgewählter Indexer konnte diese Suche beantworten.",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "Tage",
  "indexerSearch.unit.perIndexer": "pro Indexer",
  "indexerSearch.saveSearch": "Gespeichert",
  "indexerSearch.saveCurrentSearch": "Aktuelle Suche speichern",
  "indexerSearch.savedSearchesEmpty": "Noch keine gespeicherten Suchen.",
  "indexerSearch.health.releases": "{{count}} Releases",
  "indexerSearch.health.indexers": "{{answered}}/{{total}} Indexer",
  "indexerSearch.health.elapsed": "{{seconds}} s",
  "indexerSearch.health.stillSearching": "{{count}} von {{total}} suchen noch",
  "indexerSearch.health.failed": "fehlgeschlagen",
  "indexerSearch.health.coolingDown": "kühlt ab",
  "indexerSearch.health.partial": "{{count}} · teilweise",
  "indexerSearch.health.skipped": "übersprungen",
  "indexerSearch.skipReason.indexerDisabled": "Indexer ist deaktiviert",
  "indexerSearch.skipReason.temporarilyDisabled": "Vorübergehend deaktiviert",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Vorübergehend deaktiviert bis {{time}}",
  "indexerSearch.skipReason.backedOff": "Pausiert nach wiederholten Fehlern",
  "indexerSearch.skipReason.backedOffUntil": "Pausiert bis {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Unterstützt keine Textsuche",
  "indexerSearch.skipReason.queryBudget": "Abfragebudget überschritten",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Abfragebudget bis {{time}} überschritten",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Abfragebudget überschritten, kann in {{seconds}} s erneut abgefragt werden",
  "indexerSearch.queryBudget.partlySearched":
    "Teilweise durchsucht: Das Abfragebudget hat die restlichen Anfragen gestoppt. Ergebnisse der gesendeten Anfragen bleiben erhalten.",
  "indexerSearch.caps.fresh": "Fähigkeiten aus zwischengespeichertem Snapshot",
  "indexerSearch.caps.managed": "Fähigkeiten vom verwalteten Indexer",
  "indexerSearch.caps.refreshed": "Fähigkeiten aktualisiert",
  "indexerSearch.caps.stale": "Vorherige Fähigkeiten werden verwendet",
  "indexerSearch.caps.permissive":
    "Fähigkeiten unbekannt; angeforderte Suche wird versucht",
  "indexerSearch.caps.provider": "Vom Anbieter angegebene Fähigkeiten",
  "indexerSearch.caps.unknown": "Quelle der Fähigkeiten nicht verfügbar",
  "indexerSearch.caps.refreshFailed":
    "Aktualisierung der Fähigkeiten fehlgeschlagen",
  "indexerSearch.caps.refreshDeferred":
    "Aktualisierung der Fähigkeiten zurückgestellt",
  "indexerSearch.caps.refreshUnavailable":
    "Aktualisierung der Fähigkeiten nicht verfügbar",
  "indexerSearch.caps.retryAfter":
    "Wartezeit des Anbieters: {{seconds}} Sekunden",
  "indexerSearch.health.retryFailed": "Fehlgeschlagene wiederholen",
  "indexerSearch.refine.title": "Eingrenzen",
  "indexerSearch.refine.reset": "Zurücksetzen",
  "indexerSearch.facet.protocol": "Protokoll",
  "indexerSearch.facet.resolution": "Auflösung",
  "indexerSearch.facet.source": "Quelle",
  "indexerSearch.facet.videoCodec": "Videocodec",
  "indexerSearch.facet.audioCodec": "Audiocodec",
  "indexerSearch.facet.audioChannels": "Audiokanäle",
  "indexerSearch.facet.audio": "Audio & HDR",
  "indexerSearch.facet.flags": "Merkmale",
  "indexerSearch.facet.indexer": "Indexer",
  "indexerSearch.facet.size": "Größe",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× Upload",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}} angezeigt",
  "indexerSearch.sort.label": "Sortierung",
  "indexerSearch.column.release": "Release",
  "indexerSearch.column.indexer": "Indexer",
  "indexerSearch.column.size": "Größe",
  "indexerSearch.column.age": "Alter",
  "indexerSearch.column.peers": "Peers",
  "indexerSearch.row.select": "Release auswählen",
  "indexerSearch.row.grab": "Holen",
  "indexerSearch.row.download": "Datei herunterladen",
  "indexerSearch.download.unavailable":
    "Diese Veröffentlichung ist ein Magnet-Link und hat keine herunterladbare Datei",
  "indexerSearch.row.expand": "Details anzeigen",
  "indexerSearch.row.collapse": "Details ausblenden",
  "indexerSearch.row.grabs": "{{count}} Grabs",
  "indexerSearch.row.swarm":
    "{{seeders}} Seeder · {{leechers}} Leecher · {{peers}} Peers",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Release-Details",
  "indexerSearch.detail.publishDate": "Veröffentlicht",
  "indexerSearch.detail.releaseGroup": "Release-Gruppe",
  "indexerSearch.detail.openOnIndexer": "Beim Indexer öffnen",
  "indexerSearch.detail.notAvailable": "Nicht gemeldet",
  "indexerSearch.detail.leechers": "Leecher",
  "indexerSearch.detail.volumeFactors": "Download-/Upload-Faktor",
  "indexerSearch.detail.minimumSeedRatio": "Mindest-Seed-Verhältnis",
  "indexerSearch.detail.minimumSeedTime": "Mindest-Seed-Zeit",
  "indexerSearch.age.hours": "{{count}} Std.",
  "indexerSearch.age.days": "{{count}} T.",
  "indexerSearch.age.months": "{{count}} Mon.",
  "indexerSearch.age.years": "{{count}} J.",
  "indexerSearch.footer.selected": "{{count}} ausgewählt",
  "indexerSearch.footer.grabSelected": "Auswahl holen",
  "indexerSearch.footer.downloadSelected": "{{count}} herunterladen",
  "indexerSearch.empty.prompt":
    "Suchbegriff eingeben und die Indexer durchsuchen.",
  "indexerSearch.empty.searching": "Indexer werden durchsucht…",
  "indexerSearch.empty.noResults": "Keine passenden Releases.",
  "grabDialog.title.one": "Release holen",
  "grabDialog.title.many": "{{count}} Releases holen",
  "grabDialog.summary.mix": "MIX",
  "grabDialog.summary.mixed": "{{count}} ausgewählte Releases",
  "grabDialog.assign.label": "Titel zuordnen",
  "grabDialog.assign.placeholder": "Bibliothekstitel durchsuchen…",
  "grabDialog.assign.count": "{{shown}} von {{total}} Titeln",
  "grabDialog.assign.loading": "Titel werden gesucht…",
  "grabDialog.assign.empty": "Kein Bibliothekstitel gefunden.",
  "grabDialog.gap.missing": "{{count}} fehlen",
  "grabDialog.gap.complete": "Vollständig",
  "grabDialog.gap.wanted": "Gewünscht",
  "grabDialog.season": "Staffel",
  "grabDialog.episode": "Episode",
  "grabDialog.episodic.help":
    "Beide Felder leer lassen, dann liest Scryer Staffel und Episode aus dem Release-Namen.",
  "grabDialog.episodic.incomplete":
    "Gib Staffel und Episode zusammen an oder lass beide Felder leer.",
  "grabDialog.assign.suggested": "Vorgeschlagene Titel",
  "grabDialog.routing.loading": "Download-Clients werden ermittelt …",
  "grabDialog.routing.single": "1 Release",
  "grabDialog.routing.group": "{{count}} Releases",
  "grabDialog.category": "Kategorie",
  "grabDialog.category.default": "Client-Standard",
  "grabDialog.footer.partial": "{{count}} übermittelt",
  "grabDialog.cta.grab": "Holen",
  "grabDialog.client": "Download-Client",
  "grabDialog.client.placeholder": "Download-Client wählen",
  "grabDialog.client.none": "Kein Download-Client ist aktiviert.",
  "grabDialog.option.replace":
    "Die vorhandene Datei durch dieses Release ersetzen",
  "grabDialog.option.acknowledge":
    "Mir ist bewusst, dass dieses Release abgelehnt wurde durch {{codes}}",
  "grabDialog.conflict": "{{name}} hat bereits einen laufenden Download.",
  "grabDialog.status.unlinked": "{{name}} an {{client}} gesendet",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "Dieses Release ist in keiner laufenden Suche mehr enthalten. Führe die Suche erneut aus.",
  "grabDialog.error.additionalScope":
    "{{name}} umfasst mehr als eine Episode und kann daher nicht als zusätzliche Datei eingereiht werden. Das geht nur mit einem Film oder einer einzelnen Episode.",

  // ── Anfrageregeln ───────────────────────────────────────────────────
  "settings.requestRules": "Anfrageregeln",
  "settings.noRequestRulesFound": "Noch keine Anfrageregeln.",
  "settings.requestRulesDefault":
    "Ohne aktivierte Regel werden Anfragen von Mitgliedern mit automatischer Genehmigung genehmigt, und jede andere Anfrage wartet auf Prüfung.",
  "settings.requestRuleEnabledUpdated": "{{name}} aktualisiert.",
  "settings.requestRuleRequesterFieldsHint":
    "Diese Regel liest Felder zur anfragenden Person und benötigt zum Speichern die Berechtigung zur Rechteverwaltung.",
  "settings.requestRuleLibraries": "Bibliotheken",
  "settings.requestRuleLibrariesAll": "Alle Bibliotheken",
  "settings.requestRuleLibrariesHelp":
    "Lassen Sie alle Felder unmarkiert, damit diese Regel für Anfragen in jeder Bibliothek gilt.",
  "settings.requestRuleCopy": "Regel kopieren",
  "settings.requestRuleCreate": "Regel erstellen",
  "settings.requestRuleUpdate": "Regel aktualisieren",
  "settings.requestRuleCreateNew": "Neue Anfrageregel",
  "settings.requestRuleCreated":
    "Anfrageregel erstellt. Sie ist deaktiviert, bis Sie sie aktivieren.",
  "settings.requestRuleUpdated": "Anfrageregel aktualisiert.",
  "settings.requestRuleDeleted": "Anfrageregel {{name}} gelöscht.",
  "settings.requestRuleDeleting":
    "Die Anfrageregel {{name}} löschen? Ihre festgehaltenen Entscheidungen bleiben erhalten.",
  "settings.requestRuleValidationRequired":
    "Eine Anfrageregel braucht einen Namen und einen Matcher.",
  "settings.requestRuleConfirmDiscardTitle":
    "Ungespeicherte Änderungen verwerfen?",
  "settings.requestRuleConfirmDiscardDescription":
    "Der Matcher im Editor wurde nicht gespeichert. Fortfahren ersetzt ihn.",
  "settings.requestPreviewTitle": "Diese Regel an einer Anfrage ausprobieren",
  "settings.requestPreviewSubtitle":
    "Führt einen Matcher an einer von Ihnen beschriebenen Anfrage aus. Es wird nichts abgeschickt und nichts festgehalten.",
  "settings.requestPreviewRuleSelect": "Regel",
  "settings.requestPreviewRuleSelectPlaceholder": "Regel wählen",
  "settings.requestPreviewUser": "Anfragende Person",
  "settings.requestPreviewUserPlaceholder": "Konto wählen",
  "settings.requestPreviewLibrary": "Bibliothek",
  "settings.requestPreviewLibraryPlaceholder": "Bibliothek wählen",
  "settings.requestPreviewProfile": "Qualitätsprofil",
  "settings.requestPreviewProfilePlaceholder": "Profil wählen",
  "settings.requestPreviewMonitor": "Überwachung",
  "settings.requestPreviewLease": "Aufbewahren für",
  "settings.requestPreviewLeaseDays": "Tage",
  "settings.requestPreviewMedia": "Medien",
  "settings.requestPreviewMediaPlaceholder": "Nach einem Titel suchen",
  "settings.requestPreviewMediaSelected": "Verwendet {{title}}.",
  "settings.requestPreviewRun": "Vorschau ausführen",
  "settings.requestPreviewRunning": "Wird ausgeführt…",
  "settings.requestPreviewMetadataPartial": "Metadaten unvollständig",
  "settings.requestPreviewShowInput": "Eingabe des Matchers anzeigen",
  "settings.requestPreviewHideInput": "Eingabe ausblenden",
  "settings.requestPreviewInputUnavailable":
    "Das Eingabedokument konnte nicht gelesen werden.",
  "settings.requestPreviewUndefinedTags":
    "Definiere diese unter Einstellungen › Tags, bevor sie angewendet werden können.",
  "settings.requestDecisionsTitle": "Jüngste Entscheidungen",
  "settings.requestNavRules": "Regeln",
  "settings.requestNavTry": "Anfrage ausprobieren",
  "settings.requestNavDecisions": "Entscheidungen",
  "settings.requestDecisionsOutcomeFilter": "Ergebnis",
  "settings.requestDecisionsOutcomeAll": "Beliebiges Ergebnis",
  "settings.requestDecisionsColTime": "Ausgewertet",
  "settings.requestDecisionsColOutcome": "Ergebnis",
  "settings.requestDecisionsColVotes": "Stimmen",
  "settings.requestDecisionsColReasons": "Gründe",
  "settings.requestDecisionsEmpty": "Noch keine Entscheidungen festgehalten.",
  "settings.requestDecisionsPolicySaid": "Die Regeln sagten {{outcome}}.",
  "settings.requestDecisionNoVotes": "Keine Regel hat abgestimmt.",
  "settings.requestDecisionOtherRules":
    "Weitere ausgewertete Regeln: {{count}}",
  "settings.requestDecisionHeld": "zurückgehalten",
  "settings.requestTemplateGallery": "Einstiegsregeln",
  "settings.requestTemplateGalleryTagNote":
    "Eine Vorlage, die ein Tag ausgibt, braucht dieses Tag unter Einstellungen › Tags; nicht definierte Tags werden verworfen, wenn über eine Anfrage entschieden wird.",
  "settings.requestTemplateApply": "In den Editor laden",
  "settings.requestTemplatePersonTargetedBadge": "Nennt Personen",
  "settings.requestTemplateNamedRequestersTitle":
    "Benannte anfragende Personen, familientaugliche Medien",
  "settings.requestTemplateNamedRequestersDescription":
    "Genehmigt Anfragen von drei benannten Personen, wenn die Altersfreigabe familientauglich ist, und versieht die familienfreundlichsten davon mit einem Tag. Die Namen sind Platzhalter: Ersetze sie vor dem Speichern über die Kontoauswahl.",
  "settings.requestTemplateShortLeaseTitle":
    "Kurze Reservierungen von einer Person",
  "settings.requestTemplateShortLeaseDescription":
    "Genehmigt die Anfragen einer benannten Person, wenn sie die Medien höchstens zwei Wochen behalten möchte. Eine Anfrage, sie für immer zu behalten, hat keine Tageszahl und wird hier daher nicht genehmigt.",
  "settings.requestTemplateLowResolutionTitle":
    "Anfragen mit niedriger Auflösung",
  "settings.requestTemplateLowResolutionDescription":
    "Genehmigt die Anfragen einer benannten Person, wenn das gewählte Qualitätsprofil höchstens 720p erreicht.",
  "settings.requestTemplateDenyAdultTitle": "Inhalte für Erwachsene ablehnen",
  "settings.requestTemplateDenyAdultDescription":
    "Lehnt jede Anfrage nach Medien ab, die die Metadaten als Inhalte für Erwachsene kennzeichnen, und hält den Grund fest. Nennt niemanden und gilt daher für alle anfragenden Personen.",
  "settings.requestTemplateMonthlyQuotaTitle":
    "Monatliches Genehmigungskontingent",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Schickt eine Anfrage zur Prüfung, sobald die anfragende Person in den letzten dreißig Tagen fünf genehmigte Anfragen hatte. Lehnt nie ab; bittet eine Person, sie sich anzusehen.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Listenanfragen von Mitgliedern mit Genehmigungsrichtlinie zurückhalten",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Schickt eine Listenanfrage zur Prüfung, wenn für den Eigentümer der Liste die Listenrichtlinie „Genehmigung“ gilt. Manuelle Anfragen bleiben unangetastet.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Anfragen aus persönlichen Listen über 1080p ablehnen",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Lehnt eine Anfrage aus der persönlichen Liste eines Mitglieds ab, wenn ihr Qualitätsprofil über 1080p hinausgeht. Öffentliche Listen und manuelle Anfragen bleiben unangetastet.",
  "settings.refReqTitle": "Referenz der Anfrageeingabe",
  "settings.refReqIntro":
    "Eine Anfrageregel liest ein Dokument, das die Anfrage beschreibt, die Person, die sie gestellt hat, die Zielbibliothek und das, was Scryer über die Medien weiß. Fakten sind einfache Werte. Ein Fakt, den Scryer nicht beobachten konnte, fehlt einfach, und eine Regel, die einen fehlenden Fakt liest, hält die Anfrage für eine Person zurück, statt zu raten — diesen Schutz schreibst du nie selbst.",
  "settings.refReqOutputTitle": "Was eine Anfrageregel definiert",
  "settings.refReqOutputIntro":
    "Eine Regel muss eine Stimme, einen Wert, der die Genehmigung gestaltet, oder add_tags definieren; eine Regel, die nichts davon definiert, wird beim Speichern abgelehnt. Wertköpfe nehmen einfache Literale mit :=.",
  "settings.refReqOutputApprove":
    "approve — die Anfrage darf genehmigt werden, ohne dass eine Person sie sieht.",
  "settings.refReqOutputDeny":
    "deny — die Anfrage wird abgelehnt. Regelübergreifend schlägt eine Ablehnung jede andere Stimme; innerhalb einer Regel hat manual Vorrang vor deny.",
  "settings.refReqOutputManual":
    "manual — die Anfrage geht an eine Person, sofern keine andere Regel sie ablehnt. Eine Regel, die fehlschlägt oder zurückgehalten wird, zählt als manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — Tags für den Titel, die nur bei einer Genehmigung angewendet werden.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" — mit diesem Qualitätsprofil statt des angefragten genehmigen.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — mit dieser Reservierung genehmigen. 0 behält den Titel für immer; sonst 1 bis 3650 Tage.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — mit dieser Überwachung genehmigen: MONITORED oder UNMONITORED für Filme; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS oder NONE für Serien und Anime.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — genehmigen und nur diese Staffeln überwachen, für Serien und Anime. Ersetzt die angefragte Überwachung und lässt sich nicht mit set_monitor kombinieren.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] und set_preferred_audio_languages := ["jpn", "eng"] — ersetzen die angefragten Listen der Audiosprachen.',
  "settings.refReqOutputNotify":
    'notify := "…" — diese Benachrichtigung senden.',
  "settings.refReqOutputShapingOutcome":
    "Eine automatisch genehmigte Anfrage erhält diese Werte. Bei einer zur Prüfung zurückgehaltenen Anfrage sieht die genehmigende Person sie als Vorschläge, und eine abgelehnte führt sie nur in ihrem Ablaufprotokoll auf. Setzen zwei Regeln unterschiedliche Werte für dasselbe, wird die Anfrage zur Prüfung zurückgehalten.",
  "settings.refReqOutputNoSchedule":
    "Anfrageregeln haben keinen Zeitplan: Sie laufen bei jeder Anfrage und bei der Vorabprüfung der anfragenden Person.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — stabile Codes, die der anfragenden Person angezeigt werden.',
  "settings.refReqOutputNoPackage":
    "Schreib keine package- oder import-Zeile. Scryer erzeugt beide und entfernt sie wieder, wenn es den Matcher an diesen Editor übergibt.",
  "search.keepFor": "Aufbewahren für",
  "search.keepForForever": "Für immer",
  "search.keepForDays": "{{count}} Tage",
  "search.keepForCustom": "Eine Anzahl Tage…",
  "search.keepForCustomLabel": "Tage der Aufbewahrung",
  "search.keepForHelp":
    "Wie lange Scryer diese Medien für Sie aufbewahrt. Nach Ablauf kann eine Lebenszyklusregel sie entfernen; „für immer“ läuft nie ab.",
  "requests.preflightAutoApprove": "Dies wird automatisch genehmigt",
  "requests.preflightManualReview": "Dies muss genehmigt werden",
  "requests.preflightDeny": "Dies würde abgelehnt: {{reasons}}",
  "requests.preflightTags": "Es erhält die Tags {{tags}}.",
  "requests.shapingTitle": "Eine Genehmigung würde geändert zu",
  "requests.shapingSetBy": "gesetzt von {{rule}}",
  "requests.shapingConflict":
    "{{head}}: Regeln setzen unterschiedliche Werte, daher entscheidet eine Person",
  "requests.shapingSuggested": "Vorgeschlagen von Regel {{rule}}",
  "requests.shapingLeaseDays": "{{count}} Tage",
  "requests.shapingSeasons": "Staffeln {{seasons}}",
  "requests.fallbackShapingConflict":
    "Regeln setzen unterschiedliche Werte für dasselbe, daher entscheidet eine Person.",
  "requests.fallbackShapingInvalid":
    "Regeln würden genehmigen, aber ein von ihnen gesetzter Wert passt nicht zu dieser Anfrage, daher entscheidet eine Person.",
  "requests.fallbackReportConflict":
    "Meldungsregeln sind sich bei dieser Meldung uneinig, daher entscheidet eine Person.",
  "settings.refReqSectionReport":
    "— Die Meldung einer fehlerhaften Datei, über die eine Meldungsregel entscheidet; fehlt bei einer Medienanfrage",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality oder other",
  "settings.refReqReportRemediation":
    "Was die meldende Person verlangt hat: mark_bad oder recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed, wenn die Datei aus einem bekannten Grab stammt, sonst unknown",
  "settings.refReqReportHasDetails":
    "Ob die meldende Person das Problem beschrieben hat",
  "settings.refReqReportTitleId": "Der Titel der gemeldeten Datei",
  "settings.refReqReportMediaFileId":
    "Die gemeldete Datei; Pfade werden nicht offengelegt",
  "settings.refReqReportAffectedEpisodeIds":
    "Folgen, die die gemeldete Datei enthält",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Serien-Film-Verknüpfungen, die die gemeldete Datei bedient",
  "settings.refReqSectionReportFacts":
    "— Was Scryer über die meldende Person und die Medien weiß",
  "settings.refReqSectionReportObservations":
    "— Ob jeder Meldungsfakt bekannt ist",
  "settings.refReqReportFactsReporterRequestedMedia":
    "Wahr, wenn eine genehmigte Anfrage der meldenden Person den Titel angelegt und die gemeldeten Medien abgedeckt hat",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "Der Wert des Fakts, wenn bekannt",
  "settings.requestPreviewReportReview":
    "Das Einreichen dieser Beispielmeldung würde sie zur Prüfung liegen lassen.",
  "settings.requestPreviewReportReject":
    "Das Einreichen dieser Beispielmeldung würde sie ablehnen.",
  "settings.requestPreviewReportMarkBad":
    "Das Einreichen dieser Beispielmeldung würde die Datei als fehlerhaft markieren. Ein angefragtes Löschen und Suchen würde weiterhin auf einen Betreiber warten.",
  "requests.preflightReason": "Grund: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer konnte nicht alles über diesen Titel lesen, daher entscheidet eine Person.",
  "requests.leaseForever": "Für immer behalten",
  "requests.leaseRequested": "{{count}} Tage angefragt",
  "requests.leaseDormant": "{{count}} Tage ab dem ersten Import",
  "requests.leaseActive": "Behalten bis {{date}}",
  "requests.leaseExpired": "Reservierung abgelaufen",
  "requests.leaseReleased": "Reservierung freigegeben",
  "requests.decisionTitle": "Wie entschieden wurde",
  "requests.decisionPolicySaid":
    "Die Regeln ergaben {{outcome}}; entschieden hat etwas anderes.",
  "requests.decisionVotes": "Regelstimmen",
  "requests.decisionNothingToShow":
    "Keine Regel hatte etwas zu dieser Anfrage zu sagen.",
  "requests.decisionOutcomeAutoApprove": "Durch Regel genehmigt",
  "requests.decisionOutcomeManualReview": "Zur Prüfung geschickt",
  "requests.decisionOutcomeDeny": "Durch Regel abgelehnt",
  "requests.denyReason": "Abgelehnt, weil: {{reasons}}",
  "requests.policyTagsLabel": "Würde Tags erhalten",
  "requests.voteApprove": "genehmigen",
  "requests.voteDeny": "ablehnen",
  "requests.voteManual": "prüfen",
  "requests.voteAbstain": "keine Meinung",
  "requests.voteNone": "keine Stimme",
  "requests.voteFailed": "Ausführung fehlgeschlagen",
  "requests.fallbackRuleManual":
    "Eine Regel hat darum gebeten, dass eine Person sich das ansieht.",
  "requests.fallbackHeld":
    "Eine Regel konnte nicht entscheiden, weil etwas, das sie liest, unbekannt war.",
  "requests.fallbackError":
    "Eine Regel ist fehlgeschlagen, daher ging die Anfrage an eine Person.",
  "requests.fallbackErrorRules":
    "{{rules}} fehlgeschlagen, daher ging die Anfrage an eine Person.",
  "requests.fallbackNoRuleMatched": "Keine Regel traf auf diese Anfrage zu.",
  "requests.fallbackLibraryPermission":
    "Genehmigt durch die Berechtigung „Anfragen automatisch genehmigen“ der anfragenden Person.",
  "requests.approvedLease": "Behalten für",
  "requests.approvedLeaseKeepForever": "Für immer, wie angefragt",
  "requests.approvedLeaseKeepRequested": "{{count}} Tage, wie angefragt",
  "requests.approvedAudioLanguages": "Audiosprachen",
  "requests.approvedTags": "Tags",
  "requests.approvedTagsHelp":
    "Werden beim Genehmigen auf den Titel angewendet. Vorausgefüllt mit dem, was die Regeln ausgegeben haben; füge jedes Tag hinzu oder entferne es, das ein Administrator unter Einstellungen > Tags definiert hat.",
  "requests.approvedTagsNone": "Es werden keine Tags angewendet.",
  "requests.claimsShow": "Aufbewahrung",
  "requests.claimsHide": "Aufbewahrung ausblenden",
  "requests.claimsEmpty": "Nichts hält diesen Titel.",
  "requests.claimExpiresAt": "Gehalten bis {{date}}",
  "requests.claimDurationDays": "{{count}} Tage, ab dem ersten Import",
  "requests.claimReleasedReason": "Freigegeben: {{reason}}",
  "requests.claimStateDormant": "Wartet auf Import",
  "requests.claimStateActive": "Hält",
  "requests.claimStateExpired": "Abgelaufen",
  "requests.claimStateReleased": "Freigegeben",
  "requests.claimStateConverted": "Ersetzt",
  "requests.claimExtend": "Verlängern",
  "requests.claimExtendTitle": "Diese Aufbewahrung verlängern",
  "requests.claimExtendUntil": "Halten bis",
  "requests.claimMakePermanent": "Dauerhaft behalten",
  "requests.claimRelease": "Freigeben",
  "requests.claimReleaseTitle": "Diese Aufbewahrung freigeben",
  "requests.claimReleaseReason": "Grund",
  "requests.claimReleaseReasonPlaceholder":
    "Warum diese Aufbewahrung aufgehoben wird",
  "requests.claimReleaseReasonHelp":
    "Ein Grund ist erforderlich; er wird bei der Aufbewahrung festgehalten.",
  "status.requestApprovedClaimFailed":
    "{{name}} genehmigt, aber nichts hält den Titel: {{error}}",
  "status.claimExtended": "Aufbewahrung verlängert.",
  "status.claimMadePermanent": "Der Titel wird jetzt dauerhaft gehalten.",
  "status.claimReleased": "Aufbewahrung freigegeben.",
  "settings.refReqSectionInput": "— Die Anfrage, über die entschieden wird",
  "settings.refReqInputSchemaVersion":
    "Version der Struktur dieses Dokuments; ändert sich nur, wenn Felder hinzukommen",
  "settings.refReqInputEvaluationTime":
    "RFC3339-Zeitstempel der Auswertung der Anfrage",
  "settings.refReqSectionNow":
    "— Die Uhrzeit bei der Auswertung, für Regeln, die davon abhängen, wann eine Anfrage eintrifft",
  "settings.refReqNowWeekday":
    "Wochentag in UTC, kleingeschrieben und auf Englisch (monday … sunday)",
  "settings.refReqNowHourUtc": "Stunde des Tages in UTC, 0 bis 23",
  "settings.refReqSectionRequester":
    "— Die Person, die die Anfrage gestellt hat. Ein Matcher, der eines dieser Felder liest, braucht zum Speichern die Befugnis zur Rechteverwaltung",
  "settings.refReqRequesterUserId": "Kennung des anfragenden Kontos",
  "settings.refReqRequesterUsername": "Benutzername des anfragenden Kontos",
  "settings.refReqRequesterAccountKind":
    "Wie das Konto angelegt wurde: local oder external_auto_provisioned für ein Konto, das bei der ersten Anmeldung über einen Identitätsanbieter angelegt wurde",
  "settings.refReqRequesterAppPermissions":
    "Anwendungsweite Berechtigungen des Kontos",
  "settings.refReqRequesterLibraryPermissions":
    "Berechtigungen des Kontos für die Bibliothek, aus der angefragt wird",
  "settings.refReqRequesterLinkedProviders":
    "Medienserver- und Identitätsanbieter, die das Konto verknüpft hat",
  "settings.refReqRequesterCreatedAt":
    "Wann das Konto angelegt wurde; fehlt bei einem Konto, das angelegt wurde, bevor Scryer dies erfasste",
  "settings.refReqRequesterLastLoginAt":
    "Wann sich das Konto zuletzt angemeldet hat; fehlt, wenn Scryer keine Anmeldung erfasst hat",
  "settings.refReqRequesterAccountAgeDays":
    "Volle Tage seit dem Anlegen des Kontos; fehlt, wenn der Anlagezeitpunkt fehlt",
  "settings.refReqSectionLibrary":
    "— Die Bibliothek, auf die die Anfrage zielt",
  "settings.refReqLibraryId": "Kennung der Bibliothek",
  "settings.refReqLibraryName": "Name der Bibliothek",
  "settings.refReqLibraryFacet":
    "Art der Medien in der Bibliothek (movie, series oder anime)",
  "settings.refReqLibraryIsDefault":
    "Wahr, wenn dies die Standardbibliothek für ihre Art ist",
  "settings.refReqSectionRequest": "— Was angefragt wurde",
  "settings.refReqRequestOrigin":
    "Woher die Anfrage kam: manual, public_list oder personal_list",
  "settings.refReqRequestTitle":
    "Titel, wie er zum Zeitpunkt der Anfrage lautete",
  "settings.refReqRequestYear":
    "Erscheinungsjahr, wenn der Anbieter eines kannte",
  "settings.refReqRequestExternalIds":
    "Anbieterkennungen; siehe input.request.external_ids unten",
  "settings.refReqRequestQualityProfileId":
    "Kennung des Qualitätsprofils, das die anfragende Person gewählt hat",
  "settings.refReqRequestQualityProfileName": "Name dieses Profils",
  "settings.refReqRequestMonitorType":
    "Die angefragte Überwachung, kleingeschrieben und ohne Leerzeichen, Bindestriche und Unterstriche (zum Beispiel allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Wie viele Staffeln eine erweiterte Überwachungsauswahl genannt hat",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Staffelnummern, die eine erweiterte Überwachungsauswahl genannt hat, aufsteigend; null, wenn es keine Auswahl gibt",
  "settings.refReqRequestLeaseForever":
    "Wahr, wenn die anfragende Person die Medien für immer behalten möchte",
  "settings.refReqRequestLeaseDays":
    "Wie viele Tage die anfragende Person sie behalten möchte; null, wenn für immer angefragt wurde",
  "settings.refReqRequestRequiredAudioLanguages":
    "Audiosprachen, die der Titel laut anfragender Person haben muss. null überlässt es der Bibliothek; eine leere Liste fordert keine Vorgabe",
  "settings.refReqRequestPreferredAudioLanguages":
    "Audiosprachen, die die anfragende Person bevorzugt, in Reihenfolge. null überlässt es der Bibliothek",
  "settings.refReqRequestList":
    "Die Liste, die die Anfrage eingereicht hat; siehe input.request.list unten. Fehlt bei einer manuellen Anfrage",
  "settings.refReqSectionExternalIds":
    "— Anbieterkennungen in input.request.external_ids",
  "settings.refReqSectionRequestList":
    "— Die Liste hinter einer Listenanfrage, in input.request.list. Fehlt bei einer manuellen Anfrage und wenn die Liste nicht gelesen werden konnte",
  "settings.refReqRequestListSubscriptionId": "Kennung der Liste",
  "settings.refReqRequestListName":
    "Name der Liste; fehlt bei einer persönlichen Liste, die nie benannt wird",
  "settings.refReqRequestListScope": "public oder personal",
  "settings.refReqRequestListMode":
    "Was die Liste mit ihren Einträgen tut: add, hold, request oder discover",
  "settings.refReqRequestListProvider": "Der Listenanbieter",
  "settings.refReqRequestListOwnerIsRequester":
    "Wahr, wenn der Eigentümer der Liste die anfragende Person ist",
  "settings.refReqRequestListOwnerListPolicy":
    "Die Listenrichtlinie des Eigentümers: auto, approval oder none; approval, wenn keine gespeichert ist",
  "settings.refReqRequestListRank":
    "Der Rang des Eintrags auf der Liste; fehlt, wenn die Liste ihn nicht einordnet",
  "settings.refReqRequestListIsWatchlist":
    "Wahr, wenn die Liste die eigene Später-ansehen-Liste des Eigentümers auf einem verknüpften Konto ist",
  "settings.refReqRequestListSourceType":
    "Die Art der Liste beim Anbieter, kleingeschrieben (zum Beispiel watchlist, plantowatch oder list)",
  "settings.refReqExternalIdsTmdb":
    "TMDB-Kennung, wenn der Anbieter eine hatte",
  "settings.refReqExternalIdsImdb":
    "IMDb-Kennung, wenn der Anbieter eine hatte",
  "settings.refReqExternalIdsTvdb":
    "TVDB-Kennung, wenn der Anbieter eine hatte",
  "settings.refReqSectionFacts":
    "— Was Scryer über die Medien und den Anfrageverlauf dieser anfragenden Person weiß. Ein Fakt, den Scryer nicht beobachten konnte, fehlt, und das Lesen eines fehlenden Fakts hält die Anfrage für eine Person zurück",
  "settings.refReqFactsAgeRating":
    "Mindestalter, das die Altersfreigabe vorgibt",
  "settings.refReqFactsCertifications":
    "Alle Altersfreigaben in den Metadaten; siehe input.facts.certifications[] unten",
  "settings.refReqFactsCertificationLabel":
    "US-Altersfreigabe (zum Beispiel G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Diese Freigabe als Zahl, niedrigste zuerst, damit Regeln vergleichen können, statt Freigaben aufzulisten",
  "settings.refReqFactsCommonsenseRecommended":
    "Ob Common Sense Media den Titel für seine Altersgruppe empfiehlt",
  "settings.refReqFactsGenres": "Genrenamen des Titels",
  "settings.refReqFactsCanonicalTagKeys":
    "Scryers kanonische Tag-Schlüssel für den Titel",
  "settings.refReqFactsThemes": "Themennamen des Titels",
  "settings.refReqFactsIsAdult":
    "Ob die Metadaten den Titel als Inhalt für Erwachsene kennzeichnen",
  "settings.refReqFactsRating": "Kombinierte Metadatenbewertung",
  "settings.refReqFactsRatingsBySource":
    "Dieselben Bewertungen, nach ihrer Quelle geordnet",
  "settings.refReqFactsTmdbVoteAverage": "Durchschnittliche TMDB-Bewertung",
  "settings.refReqFactsTmdbVoteCount":
    "Aus wie vielen Stimmen sich dieser Durchschnitt ergibt",
  "settings.refReqFactsPopularity": "Popularitätswert des Anbieters",
  "settings.refReqFactsRuntimeMinutes": "Laufzeit in Minuten",
  "settings.refReqFactsOriginalLanguage": "Code der Originalsprache",
  "settings.refReqFactsCountry": "Herkunftsland",
  "settings.refReqFactsNetwork": "Sender, der ihn ausgestrahlt hat",
  "settings.refReqFactsStudio": "Studio, das ihn produziert hat",
  "settings.refReqFactsContentStatus":
    "Inhaltsstatus beim Anbieter (zum Beispiel Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Erscheinungsdatum, für Filme",
  "settings.refReqFactsFirstAired": "Erstausstrahlung, für Serien",
  "settings.refReqFactsReleaseAgeDays":
    "Vor wie vielen Tagen er erschienen ist oder erstmals ausgestrahlt wurde",
  "settings.refReqFactsAwardCount":
    "Wie viele Auszeichnungen die Metadaten erfassen",
  "settings.refReqFactsQualityProfileTiers":
    "Stufennamen im Qualitätsprofil, das die anfragende Person gewählt hat",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Höchste vertikale Auflösung, die dieses Profil zulässt, in Pixeln",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Ob dieses Profil nach einem ersten Grab weiter upgradet",
  "settings.refReqFactsExistsInLibraryIds":
    "Bibliotheken, die diesen Titel bereits enthalten",
  "settings.refReqFactsPreviousRequestCount":
    "Wie oft jemand diesen Titel bereits angefragt hat",
  "settings.refReqFactsPreviouslyDenied":
    "Ob eine dieser früheren Anfragen abgelehnt wurde",
  "settings.refReqFactsPreviouslyApproved":
    "Ob eine dieser früheren Anfragen genehmigt wurde",
  "settings.refReqFactsPendingRequestCount":
    "Wie viele Anfragen dieser anfragenden Person noch warten",
  "settings.refReqFactsApprovedLast30d":
    "Wie viele Anfragen dieser anfragenden Person in den letzten dreißig Tagen genehmigt wurden",
  "settings.refReqFactsDeniedLast30d":
    "Wie viele in den letzten dreißig Tagen abgelehnt wurden",
  "settings.refReqFactsTotalApproved":
    "Wie viele Anfragen dieser anfragenden Person insgesamt genehmigt wurden",
  "settings.refReqFactsActiveLeaseCount":
    "Für wie viele Titel diese anfragende Person derzeit eine Reservierung hält",
  "settings.refReqFactsDaysSinceLastRequest":
    "Tage seit der letzten Anfrage dieser anfragenden Person",
  "settings.refReqFactsLibraryTitleCount":
    "Wie viele Titel die Zielbibliothek enthält",
  "settings.refReqFactsSeasonCount":
    "Wie viele Staffeln die Serie hat, für Serien",
  "settings.refReqFactsEpisodeCount":
    "Wie viele reguläre Folgen die Serie hat, für Serien",
  "settings.refReqFactsAiredEpisodeCount":
    "Wie viele dieser Folgen bis zum Auswertungstag ausgestrahlt wurden",
  "settings.refReqFactsUnairedEpisodeCount":
    "Wie viele dieser Folgen noch nicht ausgestrahlt wurden",
  "settings.refReqFactsNextEpisodeAirDate":
    "Wann die nächste Folge ausgestrahlt wird",
  "settings.refReqFactsTheatricalReleaseDate": "Kinostart, für Filme",
  "settings.refReqFactsDigitalReleaseDate":
    "Digitales Erscheinungsdatum, für Filme",
  "settings.refReqFactsPhysicalReleaseDate":
    "Erscheinungsdatum auf Datenträger (Disc), für Filme",
  "settings.refReqFactsHomeReleaseAvailable":
    "Ob der Film digital oder auf Disc erschienen ist",
  "settings.refReqFactsDaysUntilRelease":
    "Tage bis zur ersten Veröffentlichung des Films",
  "settings.refReqFactsOtherRequesterCount":
    "Wie viele andere Mitglieder diesen Titel angefragt haben",
  "settings.refReqFactsPendingByOtherRequester":
    "Ob die Anfrage eines anderen Mitglieds für diesen Titel wartet",
  "settings.refReqFactsOnRequesterWatchlist":
    "Ob der Titel auf der eigenen Merkliste der anfragenden Person steht",
  "settings.refReqFactsRequesterWatchlistDays":
    "Wie lange der Titel schon auf der Merkliste der anfragenden Person steht",
  "settings.refReqFactsListExcluded":
    "Ob ein Listenausschluss diesen Titel abdeckt",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Wie viele Titel die Anfragen dieser anfragenden Person zur Zielbibliothek hinzugefügt haben",
  "settings.refReqFactsStorageRootId":
    "Der Stammordner, in dem der Titel gespeichert würde",
  "settings.refReqFactsStorageAvailableBytes":
    "Freier Speicher auf diesem Stammordner, in Bytes",
  "settings.refReqFactsStorageTotalBytes":
    "Gesamtgröße des Dateisystems dieses Stammordners, in Bytes",
  "settings.refReqFactsStorageAvailablePercent":
    "Freier Speicher auf diesem Stammordner, in Prozent",
  "settings.refReqSectionCertifications":
    "— Ein Eintrag pro Altersfreigabe in input.facts.certifications",
  "settings.refReqCertCountry": "Land, in dem die Altersfreigabe erteilt wurde",
  "settings.refReqCertValue": "Die Altersfreigabe selbst (zum Beispiel PG-13)",
  "settings.refReqCertSource": "Woher die Altersfreigabe stammt",
  "settings.refReqSectionObservations":
    "— Dieselben Fakten als vollständige Hüllen, für Regeln, die „fehlend“ von „unbekannt“ unterscheiden oder den Grund lesen müssen. Wer einen Fakt hier liest, nimmt ihn vom automatischen Zurückhalten aus: Du übernimmst die Verantwortung für die dreiwertige Antwort.",
  "settings.refReqObsStatus":
    "known, absent oder unknown. absent bedeutet, dass die Quelle geantwortet hat und es keinen Wert gibt; unknown bedeutet, dass Scryer es nicht herausfinden konnte. Prüfe dies, bevor du value liest — ein unbekannter Fakt wird nie zu false, 0 oder einer leeren Zeichenkette umgewandelt.",
  "settings.refReqObsObservedAt":
    "Wann der Wert beobachtet wurde, falls die Quelle einen Zeitpunkt erfasst hat",
  "settings.refReqObsReason":
    "Stabiler Maschinencode, der erklärt, warum der Fakt unbekannt ist oder warum ein fehlender Fakt keinen Wert hat",
  "settings.refReqSectionObsCertifications":
    "— Ein Eintrag pro Altersfreigabe in input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Mindestalter, das die Altersfreigabe vorgibt; absent mit Grund no_age_rating, wenn die Metadaten keines angeben",
  "settings.refReqFactsCertificationsValue":
    "Ein Eintrag pro Altersfreigabe; siehe input.observations.certifications.value[] unten",
  "settings.refReqFactsCertificationLabelValue":
    "Die US-Altersfreigabe; absent, wenn die Metadaten keine US-Freigabe enthalten",
  "settings.refReqFactsCertificationRankValue":
    "Diese Freigabe als Zahl, niedrigste zuerst; absent, wenn Scryer die Freigabe nicht einordnet",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "Wahr, wenn Common Sense Media den Titel für seine Altersgruppe empfiehlt",
  "settings.refReqFactsGenresValue":
    "Genrenamen ohne Duplikate; eine leere Liste, wenn die Metadaten keine nennen",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Kanonische Tag-Schlüssel ohne Duplikate",
  "settings.refReqFactsThemesValue": "Themennamen ohne Duplikate",
  "settings.refReqFactsIsAdultValue":
    "Wahr, wenn die Metadaten den Titel als Inhalt für Erwachsene kennzeichnen",
  "settings.refReqFactsRatingValue": "Die kombinierte Bewertung als Zahl",
  "settings.refReqFactsRatingsBySourceValue":
    "Ein Objekt mit dem Quellennamen als Schlüssel und der Bewertung dieser Quelle als Wert",
  "settings.refReqFactsTmdbVoteAverageValue":
    "Durchschnittliche TMDB-Bewertung als Zahl",
  "settings.refReqFactsTmdbVoteCountValue":
    "Aus wie vielen Stimmen sich dieser Durchschnitt ergibt",
  "settings.refReqFactsPopularityValue": "Der Popularitätswert als Zahl",
  "settings.refReqFactsRuntimeMinutesValue": "Laufzeit in ganzen Minuten",
  "settings.refReqFactsOriginalLanguageValue": "Originalsprache als Code",
  "settings.refReqFactsCountryValue": "Herkunftsland",
  "settings.refReqFactsNetworkValue": "Name des Senders",
  "settings.refReqFactsStudioValue": "Name des Studios",
  "settings.refReqFactsContentStatusValue":
    "Die Zeichenkette des Inhaltsstatus beim Anbieter",
  "settings.refReqFactsReleaseDateValue":
    "Erscheinungsdatum, wie die Quelle es meldet, RFC3339 oder YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Erstausstrahlung, wie die Quelle sie meldet, RFC3339 oder YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Volle Tage seit Erscheinen oder Erstausstrahlung",
  "settings.refReqFactsAwardCountValue":
    "Anzahl der erfassten Auszeichnungen; eine bestätigte Null, wenn es keine gibt",
  "settings.refReqFactsAwards":
    "Alle Auszeichnungen, die der Titel gewonnen hat; siehe input.facts.awards[] unten",
  "settings.refReqFactsAwardsValue":
    "Ein Eintrag pro gewonnener Auszeichnung; eine bekannte leere Liste, wenn er keine gewonnen hat. Siehe input.observations.awards.value[] unten",
  "settings.refReqSectionAwards":
    "— Ein Eintrag pro gewonnener Auszeichnung in input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— Ein Eintrag pro gewonnener Auszeichnung in input.observations.awards.value",
  "settings.refReqAwardName": "Name der Auszeichnung",
  "settings.refReqAwardId":
    "Wikidata-ID der Auszeichnung (zum Beispiel Q102427)",
  "settings.refReqAwardYear":
    "Jahr, in dem die Auszeichnung gewonnen wurde, falls bekannt",
  "settings.refReqAwardRecipient":
    "Wer sie gewonnen hat: der Titel selbst oder die Person, die sie für den Titel gewonnen hat",
  "settings.refReqAwardRecipientId": "Wikidata-ID des Preisträgers",
  "settings.refReqAwardGivenTo":
    "work, wenn der Titel sie gewonnen hat, person, wenn eine Person sie für den Titel gewonnen hat",
  "settings.refReqFactsQualityProfileTiersValue":
    "Stufennamen im gewählten Profil, in Profilreihenfolge",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Höchste vertikale Auflösung, die das Profil zulässt, in Pixeln",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "Wahr, wenn das Profil nach einem ersten Grab weiter upgradet",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Kennungen der Bibliotheken, die den Titel bereits enthalten; eine leere Liste, wenn keine ihn enthält",
  "settings.refReqFactsPreviousRequestCountValue":
    "Anzahl früherer Anfragen beliebiger anfragender Personen für diesen Titel",
  "settings.refReqFactsPreviouslyDeniedValue":
    "Wahr, wenn eine dieser früheren Anfragen abgelehnt wurde",
  "settings.refReqFactsPreviouslyApprovedValue":
    "Wahr, wenn eine dieser früheren Anfragen genehmigt wurde",
  "settings.refReqFactsPendingRequestCountValue":
    "Anzahl der Anfragen dieser anfragenden Person, die noch auf eine Entscheidung warten",
  "settings.refReqFactsApprovedLast30dValue":
    "Anzahl der Genehmigungen in den letzten dreißig Tagen, gemessen am Auswertungszeitpunkt",
  "settings.refReqFactsDeniedLast30dValue":
    "Anzahl der Ablehnungen in den letzten dreißig Tagen, gemessen am Auswertungszeitpunkt",
  "settings.refReqFactsTotalApprovedValue":
    "Anzahl der jemals genehmigten Anfragen dieser anfragenden Person",
  "settings.refReqFactsActiveLeaseCountValue":
    "Anzahl der Titel, für die diese anfragende Person derzeit eine Reservierung hält, ruhende Reservierungen eingeschlossen",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Volle Tage seit der vorherigen Anfrage der anfragenden Person; absent mit Grund no_previous_request, wenn dies ihre erste ist",
  "settings.refReqFactsLibraryTitleCountValue":
    "Anzahl der Titel in der Zielbibliothek",
  "settings.refReqFactsSeasonCountValue":
    "Anzahl der Staffeln; absent mit Grund not_a_series bei einem Film, unknown mit Grund metadata_unavailable, wenn die Anfrage keine Serienstruktur enthält",
  "settings.refReqFactsEpisodeCountValue":
    "Anzahl der regulären Folgen; absent und unknown wie bei season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Folgen, die zum Zeitpunkt der Anfrage ausgestrahlt waren, plus die am oder vor dem Auswertungstag geplanten",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count minus aired_episode_count, nie unter null",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "YYYY-MM-DD der ersten Folge nach dem Auswertungstag; absent mit Grund no_scheduled_episode, wenn keine geplant ist",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD; absent mit Grund no_theatrical_release_date, wenn es keines gibt, mit Grund not_a_movie bei einer Serie; unknown mit Grund not_yet_collected oder metadata_unavailable, wenn die Daten nicht erhoben wurden",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD; absent mit Grund no_digital_release_date, wenn es keines gibt; sonst wie theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD; absent mit Grund no_physical_release_date, wenn es keines gibt; sonst wie theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "Wahr, wenn ein digitales oder physisches Datum am oder vor dem Auswertungstag liegt",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Volle Tage bis zum frühesten bekannten Datum; absent mit Grund already_released, sobald er erschienen ist, oder no_release_date, wenn kein Datum bekannt ist",
  "settings.refReqFactsOtherRequesterCountValue":
    "Anzahl unterschiedlicher anderer anfragender Personen; unknown mit Grund catalog_unavailable, wenn Scryer seine Anfragen nicht lesen konnte",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "Wahr, wenn die Anfrage eines anderen Mitglieds noch auf eine Entscheidung wartet; unknown wie bei other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "Wahr, wenn eine synchronisierte Merkliste, die die anfragende Person verknüpft hat, den Titel enthält; absent mit Grund no_watchlist_linked, wenn sie keine verknüpft hat; unknown mit Grund watchlist_not_synced, watchlist_stale oder list_store_unreadable, wenn den Listen nicht vertraut werden kann",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Volle Tage, seit er dort zum ersten Mal auftauchte; absent mit Grund not_on_a_watchlist, wenn er auf keiner steht; sonst wie on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "Wahr, wenn ein Ausschluss für alle Listen oder für die Liste hinter dieser Anfrage den Titel nennt; unknown mit Grund list_exclusions_unavailable, wenn sie nicht gelesen werden konnten",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Anzahl der Titel in der Zielbibliothek, die aus Anfragen dieser anfragenden Person angelegt wurden; unknown mit Grund requester_titles_unavailable, wenn sie nicht gezählt werden konnten",
  "settings.refReqFactsStorageRootIdValue":
    "Kennung des Standard-Stammordners der Bibliothek oder ihres ersten Stammordners; unknown mit Grund storage_root_unavailable, wenn die Bibliothek keinen hat",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Freie Bytes bei der letzten Messung des Stammordners durch Scryer, höchstens zehn Minuten zuvor; observed_at gibt den Zeitpunkt an. Unknown, nie null, mit Grund storage_not_sampled, storage_sample_stale oder storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Gesamtbytes aus derselben Messung; unknown wie bei storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Verfügbare Bytes mal 100 geteilt durch die Gesamtbytes, aus derselben Messung; unknown wie bei storage_available_bytes",
  // Title tags: the administrator-defined registry in Settings, the per-title
  // picker, the bulk pickers, and the catalog filter.
  "settings.titleTags": "Tags",
  "settings.titleTagsExisting": "Definierte Tags",
  "settings.titleTagsHelp":
    "Nur die hier definierten Tags lassen sich überhaupt auf einen Titel anwenden. Wird eines umbenannt, werden alle Titel und Verzögerungsprofile umgeschrieben, die es tragen; wird es gelöscht, verschwindet es von jedem Titel.",
  "settings.titleTagsNone": "Es sind noch keine Tags definiert.",
  "settings.titleTagsLoadError": "Tags konnten nicht geladen werden.",
  "settings.titleTagLabelLabel": "Bezeichnung",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Wird in Kleinbuchstaben und ohne zusätzliche Leerzeichen gespeichert. Höchstens 64 Zeichen.",
  "settings.titleTagDescriptionLabel": "Beschreibung",
  "settings.titleTagDescriptionPlaceholder":
    "Wofür dieses Tag da ist (optional)",
  "settings.titleTagTitleCount": "Titel",
  "settings.titleTagCreate": "Tag definieren",
  "settings.titleTagCreateNew": "Neues Tag definieren",
  "settings.titleTagEdit": "Tag bearbeiten",
  "settings.titleTagSaved": "Tag gespeichert.",
  "settings.titleTagSaveError": "Das Tag konnte nicht gespeichert werden.",
  "settings.titleTagDeleteError": "Das Tag konnte nicht gelöscht werden.",
  "settings.titleTagDeleted": "{{label}} von {{count}} Titeln entfernt.",
  "settings.titleTagDeleteConfirmTitle": "Tag löschen",
  "settings.titleTagDeleteConfirm":
    "{{label}} ist auf {{count}} Titeln. Beim Löschen wird es von allen entfernt, ebenso aus jedem Verzögerungsprofil, das danach filtert. Regeln, die es nennen, greifen dann nicht mehr.",
  "settings.titleTagLabelRequired": "Gib eine Bezeichnung für das Tag ein.",
  "settings.titleTagLabelReserved":
    "Bezeichnungen dürfen nicht mit scryer: beginnen; dieses Präfix ist für Einstellungen reserviert, die Scryer selbst schreibt.",
  "settings.titleTagLabelTooLong":
    "Eine Bezeichnung darf höchstens 64 Zeichen lang sein.",
  "settings.titleTagLabelInvalid":
    "Eine Bezeichnung darf keine Steuerzeichen enthalten.",
  "settings.titleTagRenameSummary":
    "In {{label}} umbenannt. {{titles}} Titel, {{seriesMovies}} Serienfilme und {{delayProfiles}} Verzögerungsprofile umgeschrieben.",
  "settings.titleTagRenameWarning":
    "Regelquellen werden nie umgeschrieben, daher nennen {{count}} Regelverweise weiterhin die alte Bezeichnung {{label}} und greifen nicht mehr: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} Lebenszyklusregelsätze",
  "settings.titleTagReferenceReleaseRuleSets": "{{count}} Release-Regelsätze",
  "settings.titleTagReferenceManagedTagFilters":
    "{{count}} verwaltete Tag-Filter",
  "settings.titleTagReferenceRequestRuleSets": "{{count}} Anfrage-Regelsätze",
  "title.tagsLabel": "Tags",
  "title.tagsNone": "Keine Tags",
  "title.tagsAdd": "Tag hinzufügen…",
  "title.tagsRemove": "{{label}} entfernen",
  "title.tagsEmptyRegistry":
    "Es sind noch keine Tags definiert. Ein Administrator definiert sie unter Einstellungen > Tags.",
  "title.bulkAddTags": "Tags hinzufügen",
  "title.bulkAddedQualityProfiles":
    "Hinzugefügte Qualitätsprofile",
  "title.bulkQualityProfileSkipped":
    "{{count}} Titel unverändert: {{reason}}",
  "title.bulkQualityProfileSkippedOther":
    "Die Änderung gilt für sie nicht.",
  "title.bulkRemoveTags": "Tags entfernen",
  "title.catalogFilters.themes": "Themen",
  "title.catalogFilters.selectThemes": "Themen auswählen...",
  "title.catalogFilters.userTags": "Tags",
  "title.catalogFilters.selectUserTags": "Tags auswählen...",
  "title.catalogFilters.incompleteFiles": "Fehlend oder teilweise",
  "title.catalogFilters.onDiskFiles": "Vollständig oder braucht Aufmerksamkeit",
  "title.catalogFilters.presenceMissing": "Fehlend",
  "title.catalogFilters.presenceMissingHint":
    "Überhaupt nichts auf dem Datenträger.",
  "title.catalogFilters.presencePartial": "Teilweise",
  "title.catalogFilters.presencePartialHint":
    "Einige Dateien auf dem Datenträger und einige überwachte, bereits ausgestrahlte Folgen ohne Datei. Filme haben nur eine Datei und sind daher nie teilweise vorhanden.",
  "title.catalogFilters.presenceComplete": "Vollständig",
  "title.catalogFilters.presenceCompleteHint":
    "Alles Überwachte ist auf dem Datenträger: Jede überwachte, bereits ausgestrahlte Folge hat eine Datei, oder die Datei des Films ist vorhanden.",
  "title.catalogFilters.needsAttention": "Braucht Aufmerksamkeit",
  "title.catalogFilters.needsAttentionHint":
    "Enthält eine Datei, deren Scan fehlgeschlagen ist oder die geprüft werden muss; etwas muss angesehen werden, bevor sie nutzbar ist.",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "Serienfilme",
  "settings.lifecycleActionAddTags": "Tags hinzufügen",
  "settings.lifecycleActionRemoveTags": "Tags entfernen",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Zum Entfernen markiert",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    "Achtung: Diese Vorlage löscht den Titel und seine Dateien. Sie trifft nach einer Schonfrist von einer Woche auf alles zu, was das Tag „remove“ trägt; das manuelle Taggen eines Titels ist also der ganze Auslöser, und das Entfernen des Tags innerhalb der Woche sagt die Löschung ab. Definiere „remove“ zuerst unter Einstellungen > Tags.",
  "settings.lifecycleTemplateFlagForReviewTitle": "Zur Prüfung markieren",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Fügt das Tag needs-review zu allem hinzu, was vor mehr als einem Jahr importiert wurde, damit eine Person entscheiden kann, was damit geschehen soll. Es wird nichts gelöscht.",

  "mediaFile.allInfo": "Info",
  "mediaFile.noAnalysis":
    "Für diese Datei wurde noch keine native Analyse erfasst.",
  "mediaInfo.sectionFile": "Datei",
  "mediaInfo.sectionVideo": "Video",
  "mediaInfo.sectionAudio": "Audiospuren",
  "mediaInfo.sectionSubtitles": "Untertitelspuren",
  "mediaInfo.sectionCaptions": "Closed-Caption-Dienste",
  "mediaInfo.sectionRelease": "Release",
  "mediaInfo.sectionChapters": "Kapitel",
  "mediaInfo.sectionAttachments": "Anhänge",
  "mediaInfo.path": "Pfad",
  "mediaInfo.size": "Größe",
  "mediaInfo.container": "Container",
  "mediaInfo.duration": "Dauer",
  "mediaInfo.chapterCount": "Kapitel",
  "mediaInfo.scanStatus": "Scanstatus",
  "mediaInfo.role": "Rolle",
  "mediaInfo.added": "Hinzugefügt",
  "mediaInfo.originalPath": "Ursprünglicher Pfad",
  "mediaInfo.releaseHash": "Release-Hash",
  "mediaInfo.resolution": "Auflösung",
  "mediaInfo.videoCodec": "Codec",
  "mediaInfo.profile": "Profil",
  "mediaInfo.bitDepth": "Bittiefe",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Bildrate",
  "mediaInfo.videoBitrate": "Video-Bitrate",
  "mediaInfo.pixelFormat": "Pixelformat",
  "mediaInfo.fieldOrder": "Halbbildreihenfolge",
  "mediaInfo.aspectRatio": "Seitenverhältnis",
  "mediaInfo.rotation": "Drehung",
  "mediaInfo.color": "Farbprimärvalenzen / Transfer / Matrix",
  "mediaInfo.contentLight": "Inhaltshelligkeit MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Leuchtdichte des Mastering-Displays",
  "mediaInfo.dolbyVision": "Dolby-Vision-Profil",
  "mediaInfo.sceneName": "Szenename",
  "mediaInfo.releaseGroup": "Release-Gruppe",
  "mediaInfo.sourceType": "Quelle",
  "mediaInfo.parsedResolution": "Erkannte Auflösung",
  "mediaInfo.parsedVideoCodec": "Erkannter Videocodec",
  "mediaInfo.parsedAudioCodec": "Erkannter Audiocodec",
  "mediaInfo.edition": "Edition",
  "mediaInfo.indexer": "Indexer",
  "mediaInfo.grabbedTitle": "Geholtes Release",
  "mediaInfo.grabbedAt": "Geholt am",
  "mediaInfo.acquisitionScore": "Beschaffungsscore",
  "mediaInfo.sectionReleaseListing": "Release-Eintrag",
  "mediaInfo.listingPublishedAt": "Veröffentlicht",
  "mediaInfo.listingAgeAtGrab": "Alter beim Grab",
  "mediaInfo.listingAgeDay": "{{count}} Tag",
  "mediaInfo.listingAgeDays": "{{count}} Tage",
  "mediaInfo.listingThumbsUp": "Positive Stimmen",
  "mediaInfo.listingThumbsDown": "Negative Stimmen",
  "mediaInfo.listingPasswordProtected": "Passwortgeschützt",
  "mediaInfo.listingIndexerLanguages": "Indexer-Sprachen",
  "mediaInfo.listingCapturedAt": "Erfasst am",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Sprache",
  "mediaInfo.colCodec": "Codec",
  "mediaInfo.colProfile": "Profil",
  "mediaInfo.colChannels": "Kanäle",
  "mediaInfo.colBitrate": "Bitrate",
  "mediaInfo.colSampleRate": "Abtastrate",
  "mediaInfo.colSampleDepth": "Abtasttiefe",
  "mediaInfo.colRoles": "Rollen",
  "mediaInfo.colName": "Name",
  "mediaInfo.inferredLanguageFootnote":
    "Aus dem Spurnamen abgeleitet, da die Spur kein Sprachfeld hat.",
  "mediaInfo.colForced": "Erzwungen",
  "mediaInfo.colDefault": "Standard",
  "mediaInfo.colStart": "Beginn",
  "mediaInfo.colEnd": "Ende",
  "mediaInfo.colTitle": "Titel",
  "mediaInfo.colType": "Typ",
  "mediaInfo.colSize": "Größe",
  "mediaInfo.roleDefault": "Standard",
  "mediaInfo.roleForced": "Erzwungen",
  "mediaInfo.roleOriginal": "Original",
  "nav.lists": "Listen",
  "lists.commandDescription":
    "Öffentlichen Listen und Charts folgen und ihre Titel automatisch hinzufügen.",
  "lists.tab.public": "Öffentliche Listen",
  "lists.tab.exclusions": "Ausschlüsse",
  "lists.exclusions.commandDescription":
    "Titel, die keine Liste hinzufügen darf.",
  "lists.action.retry": "Erneut versuchen",
  "lists.action.syncAll": "Alle synchronisieren",
  "lists.action.syncNow": "Jetzt synchronisieren",
  "lists.action.unfollow": "Nicht mehr folgen",
  "lists.url.label": "Einer Liste per URL folgen",
  "lists.url.placeholder": "URL einer Liste oder eines Charts einfügen",
  "lists.url.submit": "Liste prüfen",
  "lists.url.help":
    "Füge die Adresse einer Liste eines unterstützten Anbieters ein.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Dieser Adresse kann Scryer nicht folgen. Unterstützte Listen findest du im Anbieterkatalog unten.",
  "lists.followed.heading": "Gefolgte Listen",
  "lists.followed.empty": "Noch werden keine öffentlichen Listen verfolgt.",
  "lists.followed.emptyManager":
    "Noch keine öffentlichen Listen. Füge oben eine Listen-URL ein oder wähle eine aus dem Katalog unten.",
  "lists.table.list": "Liste",
  "lists.table.coverage": "Abdeckung",
  "lists.table.mode": "Modus",
  "lists.table.lastSync": "Letzte Synchronisierung",
  "lists.table.neverSynced": "Noch nicht synchronisiert",
  "lists.catalog.heading": "Listen durchsuchen",
  "lists.catalog.providers": "Listenanbieter",
  "lists.catalog.empty": "Es sind keine Listenanbieter installiert.",
  "lists.catalog.follow": "Folgen",
  "lists.catalog.followed": "Gefolgt",
  "lists.catalog.every": "Synchronisiert alle {{interval}}",
  "lists.catalog.auth.memberAccount": "Mitgliedskonto",
  "lists.catalog.auth.serverKey": "Server-API-Schlüssel",
  "lists.interval.minutes": "{{count}} Min.",
  "lists.interval.hours": "{{count}} Std.",
  "lists.interval.days": "{{count}} T.",
  "lists.kind.movie": "Filme",
  "lists.kind.series": "Serien",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Hinzufügen",
  "lists.mode.hold": "Zur Freigabe zurückhalten",
  "lists.mode.request": "Anfragen",
  "lists.mode.discover": "Nur in Entdecken anzeigen",
  "lists.modeHelp.add":
    "Fügt neue Titel mit der je Art gewählten Überwachung hinzu. Überwachte Titel werden gesucht, nicht überwachte nicht.",
  "lists.modeHelp.hold":
    "Erstellt für jeden neuen Titel eine offene Anfrage, die jemand freigeben kann.",
  "lists.modeHelp.request": "Fragt neue Titel für ein Mitglied an.",
  "lists.modeHelp.discover":
    "Erfasst die Titel der Liste, ohne etwas hinzuzufügen.",
  "lists.mode.discoverUnavailable":
    "Verfügbar, sobald Listen in Entdecken erscheinen.",
  "lists.onLeave.keep": "Titel behalten",
  "lists.onLeave.log": "Protokollieren",
  "lists.onLeave.unmonitor": "Titel nicht mehr überwachen",
  "lists.onLeave.tag": "Titel taggen",
  "lists.syncState.ok": "Synchronisiert",
  "lists.syncState.new": "Noch nicht synchronisiert",
  "lists.syncState.waiting": "Wartet auf Synchronisierung",
  "lists.syncState.fail": "Synchronisierung fehlgeschlagen",
  "lists.syncState.off": "Pausiert",
  "lists.membershipState.inLibrary": "In der Bibliothek",
  "lists.membershipState.added": "Hinzugefügt",
  "lists.membershipState.requested": "Angefragt",
  "lists.membershipState.held": "Wartet auf Freigabe",
  "lists.membershipState.rejected": "Abgelehnt",
  "lists.membershipState.filtered": "Gefiltert",
  "lists.membershipState.excluded": "Ausgeschlossen",
  "lists.membershipState.unresolved": "Nicht zugeordnet",
  "lists.membershipState.blockedPermission": "Nicht erlaubt",
  "lists.membershipState.discover": "Nur Entdecken",
  "lists.membershipState.pending": "Wartend",
  "lists.reason.mediaTypeNotIncluded":
    "Diese Liste ist nicht so eingestellt, dass sie diese Art von Titel behält.",
  "lists.reason.noRoute":
    "Für diese Art von Titel ist keine Bibliothek gewählt.",
  "lists.reason.duplicateTarget":
    "Ein anderer Eintrag auf dieser Liste ist derselbe Titel.",
  "lists.reason.specials": "Specials werden aus dieser Liste nicht behalten.",
  "lists.reason.filler": "Durch die Filler-Einstellung ausgelassen.",
  "lists.reason.recap": "Durch die Rückblick-Einstellung ausgelassen.",
  "lists.reason.rating": "Seine Bewertung liegt unter dem Minimum.",
  "lists.reason.missingRating":
    "Er hat keine Bewertung, die mit dem Minimum verglichen werden kann.",
  "lists.reason.genre":
    "Er hat ein Genre oder Thema, das diese Liste auslässt.",
  "lists.reason.missingGenre":
    "Seine Genres sind noch nicht bekannt, daher kann ihn der Genrefilter nicht durchlassen.",
  "lists.reason.adult":
    "Es ist ein Titel für Erwachsene, den diese Liste auslässt.",
  "lists.reason.missingAdult":
    "Ob es ein Titel für Erwachsene ist, ist noch nicht bekannt, daher kann ihn der Erwachsenenfilter nicht durchlassen.",
  "lists.reason.releaseYear":
    "Sein Erscheinungsjahr liegt außerhalb des Bereichs.",
  "lists.reason.missingReleaseYear": "Sein Erscheinungsjahr ist nicht bekannt.",
  "lists.reason.format":
    "Sein Format gehört nicht zu denen, die diese Liste behält.",
  "lists.reason.language":
    "Seine Originalsprache gehört nicht zu denen, die diese Liste behält.",
  "lists.reason.missingLanguage": "Seine Originalsprache ist nicht bekannt.",
  "lists.reason.streamingService":
    "Er ist bei einem deiner Streamingdienste verfügbar.",
  "lists.reason.unreleased": "Er ist noch nicht erschienen.",
  "lists.reason.missingReleaseDate":
    "Sein Erscheinungsdatum ist nicht bekannt.",
  "lists.reason.directorCredit": "Es ist keine Regie-Nennung.",
  "lists.reason.sequelWithoutBase":
    "Es ist eine Fortsetzung eines Titels, der nicht in der Bibliothek ist.",
  "lists.reason.ambiguousSeriesMovie":
    "Er könnte mehr als ein Film einer Reihe sein und wurde daher nicht zugeordnet.",
  "lists.reason.notPermitted":
    "Der Eigentümer der Liste darf ihn nicht hinzufügen oder anfragen.",
  "lists.reason.refused": "Das Hinzufügen wurde abgelehnt.",
  "lists.reason.notFound": "Er wurde beim Hinzufügen nicht gefunden.",
  "lists.reason.actionFailed":
    "Das Hinzufügen ist fehlgeschlagen. Die nächste Synchronisierung versucht es erneut.",
  "lists.reason.requestRejected": "Die Anfrage dafür wurde abgelehnt.",
  "lists.runOutcome.succeeded": "Erfolgreich",
  "lists.runOutcome.failed": "Fehlgeschlagen",
  "lists.runOutcome.skipped": "Übersprungen",
  "lists.counts.inLibrary": "In der Bibliothek",
  "lists.counts.added": "Hinzugefügt",
  "lists.counts.requested": "Angefragt",
  "lists.counts.held": "Zurückgehalten",
  "lists.counts.filtered": "Gefiltert",
  "lists.counts.excluded": "Ausgeschlossen",
  "lists.counts.unresolved": "Nicht zugeordnet",
  "lists.counts.empty": "Noch nichts synchronisiert",
  "lists.follow.title": "Liste folgen",
  "lists.follow.editTitle": "Liste bearbeiten",
  "lists.follow.submit": "Liste folgen",
  "lists.follow.sourceHeading": "Listendetails",
  "lists.follow.order": "Reihenfolge der Liste",
  "lists.follow.orderHint":
    "Die Titel werden in dieser Reihenfolge aus der Liste gelesen.",
  "lists.follow.orderUnset": "Standardreihenfolge",
  "lists.follow.order.rank": "Eigene Rangfolge der Liste",
  "lists.follow.order.added": "Hinzugefügt am",
  "lists.follow.order.released": "Erscheinungsdatum",
  "lists.follow.name": "Name",
  "lists.follow.kinds": "Einbeziehen",
  "lists.follow.modeHeading": "Wenn ein neuer Titel erscheint",
  "lists.follow.routesHeading": "Wohin Titel gehen",
  "lists.follow.filtersHeading": "Filter",
  "lists.follow.syncHeading": "Synchronisierung",
  "lists.follow.maxPerSync": "Höchstens Titel pro Synchronisierung",
  "lists.follow.maxPerSyncPlaceholder": "Kein Limit",
  "lists.follow.onLeave": "Wenn ein Titel die Liste verlässt",
  "lists.follow.problem.name": "Gib der Liste einen Namen.",
  "lists.follow.problem.kinds": "Beziehe mindestens eine Titelart ein.",
  "lists.follow.problem.mode": "Wähle, was mit neuen Titeln passiert.",
  "lists.follow.problem.route":
    "Wähle für jede einbezogene Art eine Bibliothek.",
  "lists.follow.problem.maxPerSync": "Das Limit muss mindestens 1 sein.",
  "lists.follow.problem.params": "Fülle die erforderlichen Listendetails aus.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary": "Du verwaltest keine Bibliothek für diese Titelart.",
  "lists.filter.rating": "Mindestbewertung",
  "lists.filter.ratings": "Bewertungen",
  "lists.filter.all": "Alle",
  "lists.filter.any": "Mindestens eine",
  "lists.filter.match": "Bewertungsminima erfüllen",
  "lists.filter.canonical": "Ausgeschlossene Genres/Themen",
  "lists.filter.searchCanonical": "Genres und Themen suchen …",
  "lists.filter.vocabularyError":
    "Kanonische Genres und Themen sind nicht verfügbar.",
  "lists.filter.retry": "Erneut versuchen",
  "lists.filter.unavailable": "Nicht verfügbar: {{label}}",
  "lists.filter.unresolved": "Muss korrigiert werden: {{label}}",
  "lists.filter.excludeAdult": "Titel für Erwachsene ausschließen",
  "lists.filter.excludeAdultHelp":
    "Lässt Titel aus, die als Inhalt für Erwachsene gekennzeichnet sind. Ein Titel, dessen Details noch nicht bekannt sind, bleibt ausgelassen, bis sie es sind.",
  "title.tagsCreateSelect": "„{{label}}“ erstellen und auswählen",
  "title.tagsSearch": "Tag suchen oder erstellen …",
  "lists.filter.ratingScale": "Bewertungsquelle",
  "lists.filter.ratingPlaceholder": "Beliebig",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Erscheinungsjahr",
  "lists.filter.yearFrom": "Von",
  "lists.filter.yearTo": "Bis",
  "lists.filter.excludeGenres": "Genres überspringen",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "Originalsprachen",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Nur erschienene Titel",
  "lists.filter.releasedOnlyHelp":
    "Überspringt noch nicht erschienene Titel. Sie werden bei jeder Synchronisierung erneut geprüft.",
  "lists.preview.heading": "Vorschau",
  "lists.preview.nextSyncHeading":
    "Die nächste Synchronisierung würde hinzufügen",
  "lists.preview.run": "Vorschau",
  "lists.preview.failed":
    "Für diese Liste konnte keine Vorschau erstellt werden.",
  "lists.preview.total": "Auf der Liste",
  "lists.preview.inLibrary": "In der Bibliothek",
  "lists.preview.wouldAdd": "Würde hinzufügen",
  "lists.preview.filtered": "Gefiltert",
  "lists.preview.excluded": "Ausgeschlossen",
  "lists.preview.unresolved": "Keine Zuordnung",
  "lists.preview.unresolvedHelp":
    "{{count}} Titel konnten noch nicht zugeordnet werden. Sie werden bei jeder Synchronisierung erneut versucht.",
  "lists.preview.wouldAddHeading":
    "Titel, die die nächste Synchronisierung hinzufügen würde",
  "lists.preview.nothingToAdd": "Im Moment gibt es nichts Neues hinzuzufügen.",
  "lists.detail.coverage": "Abdeckung",
  "lists.detail.settings": "Einstellungen",
  "lists.detail.interval": "Zeitplan",
  "lists.detail.nextSync": "Nächste Synchronisierung",
  "lists.detail.noCap": "Kein Limit",
  "lists.detail.openAtProvider": "Beim Anbieter öffnen",
  "lists.detail.pausedUntil":
    "Der Anbieter hat Scryer gebeten, langsamer zu werden. Die Synchronisierung wird nach {{time}} fortgesetzt.",
  "lists.detail.titles": "Titel ({{count}})",
  "lists.detail.title": "Titel",
  "lists.detail.state": "Status",
  "lists.detail.noTitles": "Noch keine Titel erfasst.",
  "lists.detail.sourceRank": "Quellrang",
  "lists.detail.pageRange": "Einträge {{from}}–{{to}} von {{total}}",
  "lists.detail.previousPage": "Zurück",
  "lists.detail.nextPage": "Weiter",
  "lists.detail.history": "Synchronisierungsverlauf",
  "lists.detail.noRuns": "Noch keine Synchronisierungen.",
  "lists.detail.olderRuns": "Ältere Synchronisierungen anzeigen",
  "lists.detail.runCounts":
    "{{total}} auf der Liste · {{added}} hinzugefügt · {{held}} zurückgehalten",
  "lists.unfollow.title": "{{name}} nicht mehr folgen?",
  "lists.unfollow.description":
    "Scryer synchronisiert diese Liste nicht mehr. Titel bleiben in deiner Bibliothek, offene Anfragen bleiben unter Anfragen.",
  "lists.status.followed": "Du folgst jetzt {{name}}.",
  "lists.status.updated": "{{name}} gespeichert.",
  "lists.status.unfollowed": "Du folgst {{name}} nicht mehr.",
  "lists.status.syncQueued": "{{name}} wird synchronisiert.",
  "lists.status.syncAllQueued": "Alle Listen werden synchronisiert.",
  "lists.refusal.alreadyFollowed": "Dieser Liste wird bereits gefolgt.",
  "lists.refusal.sourceRequired":
    "Wähle einen Anbieter und eine Liste, oder füge einen Link ein.",
  "lists.refusal.linkNotRecognized":
    "Dieser Link ist keine Liste, der Scryer folgen kann.",
  "lists.refusal.providerNotInstalled":
    "Dieser Listenanbieter ist nicht installiert.",
  "lists.refusal.providerUnavailable":
    "Dieser Listenanbieter ist gerade nicht verfügbar.",
  "lists.refusal.sourceNotOffered":
    "Dieser Anbieter bietet diese Liste nicht an.",
  "lists.refusal.chartUnavailable": "Diese Rangliste ist nicht mehr verfügbar.",
  "lists.refusal.memberAccountOnly":
    "Diese Liste braucht das eigene Konto eines Mitglieds und kann nicht für alle gefolgt werden.",
  "lists.refusal.modeNotAllowed":
    "Diese Aktion ist für diese Art von Liste nicht verfügbar.",
  "lists.refusal.kindsRequired": "Wähle mindestens eine Art von Titel.",
  "lists.refusal.routeLibraryRequired":
    "Wähle für jede Art von Titel eine Bibliothek.",
  "lists.refusal.routeLibraryNotFound":
    "Eine gewählte Bibliothek existiert nicht mehr.",
  "lists.exclusions.addHeading": "Titel ausschließen",
  "lists.exclusions.titleLabel": "Titel",
  "lists.exclusions.titlePlaceholder": "Nach einem Titel suchen",
  "lists.exclusions.yearLabel": "Jahr",
  "lists.exclusions.kindLabel": "Art",
  "lists.exclusions.idsLabel": "Externe IDs",
  "lists.exclusions.idsHelp": "Mit Kommas trennen, als quelle:id.",
  "lists.exclusions.scopeLabel": "Gilt für",
  "lists.exclusions.scopeAll": "Alle Listen",
  "lists.exclusions.scopeList": "Nur {{name}}",
  "lists.exclusions.add": "Ausschließen",
  "lists.exclusions.added": "{{name}} ist von Listen ausgeschlossen.",
  "lists.exclusions.removed":
    "{{name}} kann wieder von Listen hinzugefügt werden.",
  "lists.exclusions.empty": "Keine Titel ausgeschlossen.",
  "lists.exclusions.created": "Hinzugefügt",
  "lists.exclusions.remove": "Ausschluss für {{name}} entfernen",
  "lists.exclusions.removeTitle": "Ausschluss für {{name}} entfernen?",
  "lists.exclusions.removeDescription":
    "Listen können diesen Titel bei ihrer nächsten Synchronisierung wieder hinzufügen.",
  "lists.exclusions.deleteCheckbox": "Auch von Listen ausschließen",
  "lists.exclusions.deleteNoIds":
    "{{name}} wurde entfernt, hat aber keine externen IDs zum Ausschließen von Listen.",
  "lists.exclusions.deleteFailed":
    "{{name}} wurde entfernt, aber der Ausschluss von Listen ist fehlgeschlagen. Füge den Ausschluss auf der Seite Listen hinzu.",
  "lists.exclusions.bulkDeleteNoIds":
    "{{count}} der entfernten Titel haben keine externen IDs, die von Listen ausgeschlossen werden könnten.",
  "lists.exclusions.bulkDeleteFailed":
    "Das Ausschließen von {{count}} der entfernten Titel aus Listen ist fehlgeschlagen. Füge diese Ausschlüsse auf der Seite „Listen“ hinzu.",
  "lists.policy.heading": "Listenrichtlinie für Mitglieder",
  "lists.policy.help":
    "Legt fest, wie persönliche Listen von Mitgliedern zu Anfragen werden.",
  "lists.policy.empty": "Keine Mitglieder vorhanden.",
  "lists.policy.member": "Mitglied",
  "lists.policy.requests30d": "Listenanfragen (30 Tage)",
  "lists.policy.policy": "Richtlinie",
  "lists.policy.policyFor": "Listenrichtlinie für {{name}}",
  "lists.policy.value.auto": "Automatisch freigeben",
  "lists.policy.value.approval": "Freigabe erforderlich",
  "lists.policy.value.none": "Listen nicht erlaubt",
  "settings.refLifecycleFactsListsAddedByList":
    "Ob eine Liste und nicht eine Person das Objekt zur Bibliothek hinzugefügt hat",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Ob eine aktivierte Liste, öffentlich oder persönlich, das Objekt noch enthält",
  "settings.refLifecycleFactsListsNames":
    "Namen der aktivierten öffentlichen Listen, die das Objekt noch enthalten",
  "settings.refLifecycleFactsListsLeftAll":
    "Ob jede Liste, die das Objekt je enthielt, es entfernt hat",
  "settings.refLifecycleFactsListsLeftAt":
    "Wann die letzte Liste das Objekt entfernt hat",
  "settings.refLifecycleFactsListsLastListName":
    "Die öffentliche Liste, aus der das Objekt zuletzt entfernt wurde",
  "settings.refLifecycleFactsListsEnabledIds":
    "Kennungen der aktivierten öffentlichen oder persönlichen Listen, die das Element noch führen",
  "settings.refLifecycleFactsListsPublicCount":
    "Wie viele öffentliche Listen das Element noch führen",
  "settings.refLifecycleFactsListsPersonalCount":
    "Wie viele persönliche Listen das Element noch führen",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Wann eine Liste, die das Element noch führt, es zuerst aufgeführt hat",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Wann eine Liste, die das Element noch führt, es zuletzt aufgeführt hat",
  "settings.refLifecycleFactsListsDaysOnList":
    "Ganze Tage, seit eine Liste, die das Element noch führt, es zuerst aufgeführt hat",
  "settings.refLifecycleFactsListsBestRank":
    "Der beste (niedrigste) Rang, den eine Liste, die das Element noch führt, ihm gibt",
  "settings.refLifecycleFactsListsOnLeave":
    "Was die aktivierten Listen, die das Element führen, tun, wenn sie es entfernen",
  "settings.refLifecycleFactsListsLeftHandled":
    "Ob für jedes Verlassen einer Liste die zugehörige Aktion angewendet wurde",
  "settings.refLifecycleFactsListsMembershipStates":
    "Zustände des Elements auf den Listen, die es noch führen",
  "settings.refLifecycleFactsRequestOrigin":
    "Woher die Anfrage kam, die den Titel erstellt hat",
  "settings.refLifecycleFactsRequestListName":
    "Die öffentliche Liste, die den Titel angefragt hat",
  "settings.refLifecycleObsStatus":
    "known, absent oder unknown. absent bedeutet, die Quelle hat geantwortet und es gibt keinen Wert; unknown bedeutet, Scryer konnte es nicht herausfinden. Prüfe dies, bevor du value liest — ein unbekannter Fakt wird nie in false, 0 oder eine leere Zeichenkette umgewandelt.",
  "settings.refLifecycleSectionObservations":
    "— Dieselben Fakten als vollständige Hüllen, für Regeln, die absent von unknown unterscheiden oder den Grund lesen müssen. Wird ein Fakt hier gelesen, ist er von der automatischen Zurückhaltung ausgenommen: Du übernimmst die Verantwortung für die dreiwertige Antwort.",
  "settings.refLifecycleSectionObsFiles":
    "— Ein Eintrag pro Datei in input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Wann der Wert beobachtet wurde, falls die Quelle eine Zeit erfasst hat",
  "settings.refLifecycleObsReason":
    "Stabiler Maschinencode, der erklärt, warum der Fakt unbekannt ist oder warum ein fehlender Fakt keinen Wert hat",
  "settings.refLifecycleFactsMonitoredValue":
    "True, wenn das Element überwacht wird",
  "settings.refLifecycleFactsTagsValue":
    "Benutzerdefinierte Tag-Namen in Kleinbuchstaben aus der Admin-Tag-Registry; nie reservierte scryer:-Einstellungseinträge",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Kennung des zugewiesenen Qualitätsprofils",
  "settings.refLifecycleFactsAddedAtValue":
    "RFC3339-Zeitstempel, zu dem das Element hinzugefügt wurde",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Kennung des Benutzers, der das Element hinzugefügt hat; der Grund ist title_added_by_system, wenn es niemand getan hat",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Benutzername dieses Benutzers; unbekannt mit Grund user_not_found, wenn das Konto nicht mehr existiert",
  "settings.refLifecycleFactsRequestedValue":
    "True, wenn mindestens eine Medienanfrage das Element erstellt hat; sonst ein bestätigtes false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Kennungen der Anfragenden, dedupliziert; eine leere Liste, wenn das Element nicht angefragt wurde",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Benutzernamen der Anfragenden; unbekannt mit Grund user_not_found, wenn eines dieser Konten nicht mehr existiert",
  "settings.refLifecycleFactsRequestedAtValue":
    "RFC-3339-Zeit der ältesten Anfrage, die den Titel erstellt hat; fehlt mit Grund title_not_requested, wenn keine Anfrage ihn erstellt hat",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "RFC3339-Zeitstempel des ersten Imports",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Immer unbekannt mit Grund not_yet_collected: Scryer erfasst Upgrades noch nicht, daher wird eine Regel, die dies liest, zurückgehalten",
  "settings.refLifecycleFactsHasFileValue":
    "True, wenn mindestens eine Datei auf der Festplatte liegt",
  "settings.refLifecycleFactsFileCountValue":
    "Anzahl der Dateien auf der Festplatte",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Gesamtgröße dieser Dateien in Byte",
  "settings.refLifecycleFactsFilesValue":
    "Ein Eintrag pro Datei; siehe input.observations.files.value[] unten",
  "settings.refLifecycleFactsEpisodeCountValue": "Anzahl der Folgen im Bereich",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Anzahl dieser Folgen mit einer Datei",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Anzahl dieser Folgen, die überwacht werden",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Anzahl dieser Folgen, die die Filler- oder Recap-Richtlinie unüberwacht lässt; immer 0 für einen Titel, der kein Anime ist",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "Rang 1 ist die neueste geeignete heruntergeladene, ausgestrahlte reguläre Folge. Bei gleichem Ausstrahlungsdatum entscheiden Staffel- und Folgennummer, dann stabile IDs.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "Rang 1 ist die Staffel mit der neuesten geeigneten heruntergeladenen, ausgestrahlten regulären Folge. Geschützte Dateien belegen trotzdem einen Rang.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Immer unbekannt mit Grund not_yet_collected: Der Download-Zustand wird noch nicht gelesen, daher wird eine Regel, die dies liest, zurückgehalten",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Kennungen aller, die es abgespielt haben, sortiert und dedupliziert; eine leere Liste bedeutet, niemand hat es. Bei einer Staffel oder Serie zählt eine Person erst, wenn sie jede ausgestrahlte Folge darin gesehen hat, einschließlich fehlender Dateien. Künftige Folgen sind ausgenommen; fehlender Folgenverlauf oder ungeklärte Ausstrahlungsdaten sind unbekannt. Wiedergabefakten sind unbekannt, wenn kein Medienserver verbunden ist (no_media_server_connection), wenn eine Verbindung nie fehlerfrei synchronisiert hat (signal_sync_never_succeeded), wenn die letzte fehlerfreie Synchronisierung über 48 Stunden alt ist (signals_stale), wenn niemand ein verifiziertes verknüpftes Medienserver-Konto hat (no_linked_participants), wenn verknüpfte Konten existieren, aber noch keine Synchronisierung sie gelesen hat (participants_not_yet_swept), und wenn eine Wiedergabe keinem Scryer-Benutzer zugeordnet werden kann (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Benutzernamen zu watched_by_user_ids in derselben Reihenfolge; unbekannt, wann immer diese IDs es sind, und unbekannt mit Grund user_not_found, wenn eines dieser Konten nicht mehr existiert",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Ein Eintrag pro Benutzer in watched_by_user_ids in derselben Reihenfolge, zusammengefasst über alle beobachteten Medienserver; unbekannt, wann immer watched_by_usernames es ist",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "RFC3339-Zeitstempel der letzten Wiedergabe; fehlt mit Grund never_watched, wenn es niemand abgespielt hat, und unbekannt mit Grund play_time_missing, wenn eine Wiedergabe keine erfasste Zeit hat",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "True, wenn mindestens eine anfragende Person es abgespielt hat; bekannt false für eine Staffel oder Serie ohne ausgestrahlte Folgen; fehlt mit Grund title_not_requested, wenn niemand das Element angefragt hat, und unbekannt mit Grund requester_not_linked, wenn eine anfragende Person kein verknüpftes Medienserver-Konto hat, oder requester_not_yet_swept, wenn das verknüpfte Konto einer anfragenden Person noch von keiner Synchronisierung gelesen wurde",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "True, wenn jede anfragende Person es abgespielt hat; bekannt false für eine Staffel oder Serie ohne ausgestrahlte Folgen; fehlt mit Grund title_not_requested, wenn niemand das Element angefragt hat, und unbekannt mit Grund requester_not_linked, wenn eine anfragende Person kein verknüpftes Medienserver-Konto hat, oder requester_not_yet_swept, wenn das verknüpfte Konto einer anfragenden Person noch von keiner Synchronisierung gelesen wurde",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none, wenn für das Element nie eine Anfrage-Reservierung geschrieben wurde, dormant, wenn eine Reservierung auf den ersten Import wartet, active, solange eine Reservierung läuft, und expired, sobald alle Reservierungen abgelaufen sind. Eine freigegebene oder umgewandelte Reservierung gilt als zurückgezogen statt verbraucht und macht den Zustand daher nicht expired. Der Ablauf wird an der Auswertungszeit gemessen, sodass eine Reservierung in dem Moment als abgelaufen gilt, in dem ihr Zeitfenster endet.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "RFC3339-Zeitstempel des spätesten Ablaufs unter den aktiven Reservierungen; fehlt mit Grund no_live_lease, wenn nichts das Element hält",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Anzahl der Reservierungen, die das Element noch halten, ruhende eingeschlossen",
  "settings.refLifecycleFactsListsAddedByListValue":
    "Wahr, wenn eine Listensynchronisierung den Titel angelegt hat; unbekannt mit Grund list_store_unreadable, wenn der Listenspeicher nicht lesbar war",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "Wahr, solange mindestens eine aktivierte Liste das Objekt enthält",
  "settings.refLifecycleFactsListsNamesValue":
    "Nur Namen öffentlicher Listen, sortiert; die persönliche Liste eines Mitglieds wird nie genannt",
  "settings.refLifecycleFactsListsLeftAllValue":
    "Wahr, sobald jede Liste, die das Objekt enthielt, es entfernt hat; falsch, solange eine es noch enthält oder wenn es nie auf einer Liste war",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339-Zeitstempel; fehlt mit Grund not_left_every_list, solange eine Liste das Objekt noch enthält",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Name dieser öffentlichen Liste; fehlt mit Grund no_public_list_left, wenn das Objekt nie eine öffentliche Liste verlassen hat",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Listenkennungen, sortiert; nie ein Listenname",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Anzahl öffentlicher Listen, aktiviert oder pausiert",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Anzahl persönlicher Listen, aktiviert oder pausiert",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339-Zeitstempel; fehlt mit Grund not_on_a_list, wenn keine Liste das Element führt",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339-Zeitstempel; fehlt mit Grund not_on_a_list, wenn keine Liste das Element führt",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Ganze Tage bis zur Auswertungszeit; fehlt mit Grund not_on_a_list, wenn keine Liste das Element führt",
  "settings.refLifecycleFactsListsBestRankValue":
    "Rangnummer; fehlt mit Grund no_list_rank, wenn keine Liste, die das Element führt, ihm einen Rang gibt",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Sortierte Werte aus keep, log, unmonitor und tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "True, sobald jedes Verlassen behandelt wurde; fehlt mit Grund no_list_left, wenn keine Liste das Element entfernt hat",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Sortierte Zustände wie in_library, added, requested oder held",
  "settings.refLifecycleFactsRequestOriginValue":
    "Einer der Werte manual, public_list oder personal_list; fehlt mit Grund title_not_requested, wenn keine Anfrage den Titel erstellt hat",
  "settings.refLifecycleFactsRequestListNameValue":
    "Name dieser öffentlichen Liste; fehlt mit Grund no_public_request_list bei manuellen Anfragen und Anfragen über persönliche Listen, da eine persönliche Liste nie benannt wird",
  "settings.refLifecycleSectionFiles":
    "— Ein Eintrag pro Datei in input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Größe der Datei in Byte",
  "settings.refLifecycleFileQuality":
    "Erkannte Qualität der Datei (zum Beispiel 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Video-Codec der Datei (zum Beispiel H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "True, wenn die Medienmetadaten 3D-Video angeben. False bedeutet nicht erkannt, auch bei noch nicht analysierten Dateien.",
  "settings.refLifecycleFileVideoWidth": "Videobreite in Pixeln",
  "settings.refLifecycleFileVideoHeight": "Videohöhe in Pixeln",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Laufzeit in Minuten, wie vom Metadatenanbieter angegeben",
  "settings.refLifecycleFactsOriginalLanguage": "Originalsprache des Titels",
  "settings.refLifecycleFactsSeriesStatus":
    "Status einer Serie laut Metadatenanbieter, etwa continuing oder ended",
  "settings.refLifecycleFactsFirstAired":
    "Datum der Erstausstrahlung der Serie (YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Sender, der die Serie ausstrahlt",
  "settings.refLifecycleFactsStudio": "Studio, das den Titel produziert hat",
  "settings.refLifecycleFactsCountry": "Herkunftsland",
  "settings.refLifecycleFactsPopularity":
    "Beliebtheitswert vom Metadatenanbieter",
  "settings.refLifecycleFactsReleaseDate":
    "Erscheinungsdatum eines Films (YYYY-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Ganze Tage seit dem Hinzufügen des Elements",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Höchster Videostream unter den Dateien des Elements, in Pixeln",
  "settings.refLifecycleFactsSeasonCount":
    "Anzahl der Staffeln der Serie, ohne Specials",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Anzahl der bereits ausgestrahlten regulären Folgen der Serie",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Anzahl der noch nicht ausgestrahlten regulären Folgen der Serie",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Anzahl der ausgestrahlten, überwachten Folgen der Serie ohne Datei",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Ausgestrahlte Folgen mit Datei, in Prozent der ausgestrahlten Folgen",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Nummer der neuesten Staffel der Serie",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Ausstrahlungsdatum der zuletzt ausgestrahlten Folge der Serie (YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Ausstrahlungsdatum der nächsten geplanten Folge der Serie (YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres":
    "Genrenamen aus den gespeicherten Metadaten des Titels",
  "settings.refLifecycleFactsRating":
    "Die gespeicherte Bewertungsübersicht des Titels",
  "settings.refLifecycleFactsRatings":
    "Jede externe Bewertung hinter der Bewertungsübersicht",
  "settings.refLifecycleFactsPlayCountTotal":
    "Wiedergaben des Elements durch alle Konten auf allen aktivierten Medienservern, summiert; nennt niemanden",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Benutzer, deren Merklisten den Titel enthalten",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Benutzernamen der Benutzer, deren Merklisten den Titel enthalten",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Ob die Merkliste irgendeines Benutzers den Titel enthält",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Ob die Merkliste einer der anfragenden Personen des Titels ihn enthält",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Wann Scryer den Titel zum ersten Mal auf einer Merkliste gesehen hat",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Anbieter, deren Merklisten den Titel jetzt enthalten",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Benutzer, die das Element auf Jellyfin oder Emby als Favorit markiert haben",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Benutzernamen der Benutzer, die das Element auf Jellyfin oder Emby als Favorit markiert haben",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Ob irgendein Benutzer das Element auf Jellyfin oder Emby als Favorit markiert hat",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Ob eine der anfragenden Personen des Titels das Element auf Jellyfin oder Emby als Favorit markiert hat",
  "settings.refLifecycleFactsSeasonProgress":
    "Ein Eintrag pro Staffel im Bereich mit dem Fortschritt ihrer Zuschauer, ohne Specials",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Staffel der am weitesten fortgeschrittenen Folge, die eine der anfragenden Personen des Titels abgespielt hat oder gerade abspielt",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Nummer der am weitesten fortgeschrittenen Folge, die eine der anfragenden Personen des Titels abgespielt hat oder gerade abspielt, innerhalb ihrer Staffel",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Anteil der ausgestrahlten Folgen dieser am weitesten fortgeschrittenen Staffel, die die anfragende Person abgespielt hat, von 0 bis 100; unbekannt, wenn die Staffel eine Folge hat, deren Ausstrahlung nicht bestimmt werden kann",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Staffel der Folge, die eine anfragende Person zuletzt abgespielt hat oder gerade abspielt",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Nummer der Folge, die eine anfragende Person zuletzt abgespielt hat oder gerade abspielt, innerhalb ihrer Staffel",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Ein Eintrag pro verknüpftem Benutzer, der eine Folge im Bereich abgespielt hat, mit seinem Fortschritt",
  "settings.refLifecycleFileAudioCodec":
    "Audio-Codec des Hauptaudiostreams der Datei",
  "settings.refLifecycleFileAudioChannels": "Anzahl der Audiokanäle",
  "settings.refLifecycleFileAudioBitrateKbps": "Audiobitrate in kbps",
  "settings.refLifecycleFileVideoBitrateKbps": "Videobitrate in kbps",
  "settings.refLifecycleFileVideoBitDepth": "Video-Bittiefe",
  "settings.refLifecycleFileVideoHdrFormat":
    "HDR-Format des Videos, etwa HDR10 oder Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— Ein Eintrag pro externer Bewertung in input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— Ein Eintrag pro externer Bewertung in input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— Ein Eintrag pro Zuschauer in input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— Ein Eintrag pro Zuschauer in input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID des Scryer-Benutzers.",
  "settings.refLifecycleWatcherUsername": "Benutzername des Scryer-Benutzers",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Wann er das Element zuletzt abgespielt hat; null, wenn eine seiner Wiedergaben keine Zeit hat",
  "settings.refLifecycleWatcherPlayCount":
    "Wie oft er das Element abgespielt hat, summiert über alle Medienserver",
  "settings.refLifecycleSectionSeasonProgress":
    "— Ein Eintrag pro Staffel in input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— Ein Eintrag pro Staffel in input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— Ein Eintrag pro Zuschauer in input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— Ein Eintrag pro Zuschauer in input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "Die Staffelnummer",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Bereits ausgestrahlte Folgen der Staffel; null, wenn bei einer ihrer Folgen die Ausstrahlung nicht bestimmt werden kann",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "Die meisten ausgestrahlten Folgen der Staffel, die eine anfragende Person abgespielt hat; null, wenn niemand den Titel angefragt hat oder die Zahl der ausgestrahlten Folgen null ist",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "Die höchste Folge der Staffel, die eine anfragende Person abgespielt hat oder gerade abspielt, unabhängig vom Ausstrahlungsdatum; null, wenn keine",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Ausgestrahlte Folgen der Staffel, die irgendein verknüpfter Benutzer abgespielt hat; null, wenn die Zahl der ausgestrahlten Folgen null ist",
  "settings.refLifecycleWatchProgressUserId": "ID des Scryer-Benutzers.",
  "settings.refLifecycleWatchProgressUsername":
    "Benutzername des Scryer-Benutzers",
  "settings.refLifecycleWatchProgressIsRequester":
    "Ob der Benutzer den Titel angefragt hat",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Folgen im Bereich, die der Benutzer abgespielt hat, ausgestrahlt oder nicht",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Staffel der am weitesten fortgeschrittenen Folge, die der Benutzer abgespielt hat oder gerade abspielt",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Nummer der am weitesten fortgeschrittenen Folge, die der Benutzer abgespielt hat oder gerade abspielt, innerhalb ihrer Staffel",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Staffel der letzten Wiedergabe des Benutzers, einschließlich einer gerade laufenden Folge; null, wenn eine seiner Wiedergaben keine Zeit hat",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Folgennummer der letzten Wiedergabe des Benutzers, einschließlich einer gerade laufenden Folge; null, wenn eine seiner Wiedergaben keine Zeit hat",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Wann der Benutzer zuletzt eine Folge im Bereich abgespielt hat oder zuletzt dabei gesehen wurde; null, wenn eine seiner Wiedergaben keine Zeit hat",
  "settings.refLifecycleRatingSource": "Quelle der Bewertung",
  "settings.refLifecycleRatingValue":
    "Die Bewertung auf der eigenen Skala der Quelle, sofern die Quelle eine liefert",
  "settings.refLifecycleRatingNormalized":
    "Die Bewertung auf der gemeinsamen Skala von Scryer, quellenübergreifend vergleichbar",
  "settings.refLifecycleRatingVotes":
    "Anzahl der Stimmen hinter der Bewertung, sofern die Quelle eine liefert",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Laufzeit in Minuten; fehlt, wenn der Metadatenanbieter keinen Wert geliefert hat",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Originalsprache; fehlt, wenn der Metadatenanbieter keinen Wert geliefert hat",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Serienstatus laut Anbieter; fehlt bei einem Film oder wenn der Anbieter keinen Wert geliefert hat",
  "settings.refLifecycleFactsFirstAiredValue":
    "Datum der Erstausstrahlung (YYYY-MM-DD), ein Datum und kein Zeitstempel; fehlt bei einem Film oder wenn der Anbieter keinen Wert geliefert hat",
  "settings.refLifecycleFactsNetworkValue":
    "Name des Senders; fehlt, wenn der Anbieter keinen Wert geliefert hat",
  "settings.refLifecycleFactsStudioValue":
    "Name des Studios; fehlt, wenn der Anbieter keinen Wert geliefert hat",
  "settings.refLifecycleFactsCountryValue":
    "Herkunftsland; fehlt, wenn der Anbieter keinen Wert geliefert hat",
  "settings.refLifecycleFactsPopularityValue":
    "Beliebtheitswert; fehlt, wenn der Anbieter keinen Wert geliefert hat",
  "settings.refLifecycleFactsReleaseDateValue":
    "Erscheinungsdatum (YYYY-MM-DD): das früheste Erscheinungsdatum, das Scryer für den Film kennt, jeder Art und aus jedem Markt. Fehlt bei einer Serie oder wenn die abgerufenen Erscheinungsdaten keines enthalten; unbekannt mit Grund not_yet_collected, solange der Film kein Datum hat und seine Erscheinungsdaten nicht abgerufen wurden",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Ganze Tage seit dem Hinzufügen des Elements, gemessen an der Auswertungsuhr",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Höhe in Pixeln des höchsten Videostreams unter den Dateien; fehlt, wenn keine Datei eine meldet. Unbekannt mit Grund not_yet_collected, bis jede Datei des Titels einen abgeschlossenen Scan hat, einschließlich einer Datei, deren Scan fehlgeschlagen ist oder geprüft werden muss",
  "settings.refLifecycleFactsSeasonCountValue":
    "Staffeln in der gesamten Folgenliste der Serie, ohne Specials, unabhängig vom Element; fehlt bei Filmen, unbekannt mit Grund episode_store_unreadable, wenn der Folgenspeicher nicht gelesen werden konnte, und mit Grund episode_list_empty, wenn für die Serie noch keine reguläre Folge gespeichert ist",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Reguläre Folgen, deren Ausstrahlungsdatum am oder vor dem Auswertungstag liegt; eine Folge ohne Ausstrahlungsdatum gilt als nicht ausgestrahlt. Fehlt bei Filmen, unbekannt mit Grund episode_store_unreadable, wenn der Folgenspeicher nicht gelesen werden konnte, und mit Grund episode_list_empty, wenn für die Serie noch keine reguläre Folge gespeichert ist",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Reguläre Folgen ohne Ausstrahlungsdatum oder mit einem nach dem Auswertungstag; fehlt bei Filmen, unbekannt mit Grund episode_store_unreadable, wenn der Folgenspeicher nicht gelesen werden konnte, und mit Grund episode_list_empty, wenn für die Serie noch keine reguläre Folge gespeichert ist",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Reguläre Folgen, die ausgestrahlt wurden, überwacht werden und keine Datei haben; fehlt bei Filmen, unbekannt mit Grund episode_store_unreadable, wenn der Folgenspeicher nicht gelesen werden konnte, und mit Grund episode_list_empty, wenn für die Serie noch keine reguläre Folge gespeichert ist",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Prozentsatz der ausgestrahlten Folgen mit Datei; fehlt mit Grund no_aired_episode, wenn noch nichts ausgestrahlt wurde, unbekannt mit Grund episode_store_unreadable, wenn der Folgenspeicher nicht gelesen werden konnte, und mit Grund episode_list_empty, wenn für die Serie noch keine reguläre Folge gespeichert ist",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Höchste reguläre Staffelnummer; fehlt bei Filmen oder einer Serie ohne Staffeln, unbekannt mit Grund episode_store_unreadable, wenn der Folgenspeicher nicht gelesen werden konnte, und mit Grund episode_list_empty, wenn für die Serie noch keine reguläre Folge gespeichert ist",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Ausstrahlungsdatum (YYYY-MM-DD) der zuletzt ausgestrahlten regulären Folge; fehlt mit Grund no_aired_episode, wenn noch nichts ausgestrahlt wurde, unbekannt mit Grund episode_store_unreadable, wenn der Folgenspeicher nicht gelesen werden konnte, und mit Grund episode_list_empty, wenn für die Serie noch keine reguläre Folge gespeichert ist",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Frühestes Ausstrahlungsdatum (YYYY-MM-DD) nach dem Auswertungstag; fehlt mit Grund no_scheduled_episode, wenn keine geplant ist, unbekannt mit Grund episode_store_unreadable, wenn der Folgenspeicher nicht gelesen werden konnte, und mit Grund episode_list_empty, wenn für die Serie noch keine reguläre Folge gespeichert ist",
  "settings.refLifecycleFactsGenresValue":
    "Genrenamen; unbekannt mit Grund metadata_unreadable, wenn die gespeicherten Metadaten nicht gelesen werden konnten",
  "settings.refLifecycleFactsRatingValue":
    "Bewertungsübersicht; fehlt, wenn keine Quelle den Titel bewertet hat, unbekannt mit Grund metadata_unreadable, wenn der Bewertungsspeicher nicht gelesen werden konnte",
  "settings.refLifecycleFactsRatingsValue":
    "Ein Eintrag pro externer Bewertung; unbekannt mit Grund metadata_unreadable, wenn der Bewertungsspeicher nicht gelesen werden konnte",
  "settings.refLifecycleFactsAgeRating":
    "Mindestalter aus den gespeicherten Altersfreigaben des Titels",
  "settings.refLifecycleFactsCertifications":
    "Jede Freigabe in den gespeicherten Altersfreigaben des Titels; siehe input.facts.certifications[] unten",
  "settings.refLifecycleFactsCertificationLabel":
    "US-Freigabekennzeichen (zum Beispiel G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Dieses Kennzeichen als Zahl, niedrigstes zuerst, damit Regeln vergleichen statt Kennzeichen aufzählen können",
  "settings.refLifecycleFactsAwardCount":
    "Wie viele Auszeichnungen der Titel laut gespeicherten Metadaten gewonnen hat",
  "settings.refLifecycleFactsAwards":
    "Jede Auszeichnung, die der Titel gewonnen hat; siehe input.facts.awards[] unten",
  "settings.refLifecycleFactsAgeRatingValue":
    "Mindestalter laut gespeicherten Altersfreigaben, die US-Freigabe zuerst; fehlt mit Grund no_age_rating, wenn keine eines angibt, unbekannt mit Grund metadata_not_stored, bis die Metadaten des Titels gespeichert wurden, seit Scryer sie aufbewahrt, oder erneut nach einer Neuzuordnung, und mit Grund metadata_unreadable, wenn der Speicher nicht gelesen werden konnte",
  "settings.refLifecycleFactsCertificationsValue":
    "Ein Eintrag pro Freigabe; fehlt mit Grund no_certifications, wenn es keine gibt, unbekannt mit Grund metadata_not_stored, bis die Metadaten des Titels gespeichert wurden, seit Scryer sie aufbewahrt, oder erneut nach einer Neuzuordnung, und mit Grund metadata_unreadable, wenn der Speicher nicht gelesen werden konnte",
  "settings.refLifecycleFactsCertificationLabelValue":
    "Das US-Freigabekennzeichen; fehlt mit Grund no_us_certification, wenn es keines gibt, unbekannt mit Grund metadata_not_stored, bis die Metadaten des Titels gespeichert wurden, seit Scryer sie aufbewahrt, oder erneut nach einer Neuzuordnung, und mit Grund metadata_unreadable, wenn der Speicher nicht gelesen werden konnte",
  "settings.refLifecycleFactsCertificationRankValue":
    "Dieses Kennzeichen als Zahl, niedrigstes zuerst; fehlt mit Grund no_us_certification, wenn es kein US-Kennzeichen gibt, und unrankable_certification, wenn Scryer es nicht einstuft, unbekannt mit Grund metadata_not_stored, bis die Metadaten des Titels gespeichert wurden, seit Scryer sie aufbewahrt, oder erneut nach einer Neuzuordnung, und mit Grund metadata_unreadable, wenn der Speicher nicht gelesen werden konnte",
  "settings.refLifecycleFactsAwardCountValue":
    "Anzahl gewonnener Auszeichnungen; eine bekannte Null, wenn keine gewonnen wurde, unbekannt mit Grund metadata_not_stored, bis die Metadaten des Titels gespeichert wurden, seit Scryer sie aufbewahrt, oder erneut nach einer Neuzuordnung, und mit Grund metadata_unreadable, wenn der Speicher nicht gelesen werden konnte",
  "settings.refLifecycleFactsAwardsValue":
    "Ein Eintrag pro gewonnener Auszeichnung; eine bekannte leere Liste, wenn keine gewonnen wurde, unbekannt mit Grund metadata_not_stored, bis die Metadaten des Titels gespeichert wurden, seit Scryer sie aufbewahrt, oder erneut nach einer Neuzuordnung, und mit Grund metadata_unreadable, wenn der Speicher nicht gelesen werden konnte",
  "settings.refLifecycleSectionCertifications":
    "— Ein Eintrag pro Freigabe in input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— Ein Eintrag pro Freigabe in input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— Ein Eintrag pro gewonnener Auszeichnung in input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— Ein Eintrag pro gewonnener Auszeichnung in input.observations.awards.value",
  "settings.refLifecycleCertCountry": "Land, in dem die Freigabe erteilt wurde",
  "settings.refLifecycleCertValue": "Die Freigabe selbst (zum Beispiel PG-13)",
  "settings.refLifecycleCertSource": "Woher die Freigabe stammt",
  "settings.refLifecycleAwardName": "Name der Auszeichnung",
  "settings.refLifecycleAwardId":
    "Wikidata-ID der Auszeichnung (zum Beispiel Q102427)",
  "settings.refLifecycleAwardYear":
    "Jahr, in dem die Auszeichnung gewonnen wurde, falls bekannt",
  "settings.refLifecycleAwardRecipient":
    "Wer sie gewonnen hat: der Titel selbst oder die Person, die sie für den Titel gewonnen hat",
  "settings.refLifecycleAwardRecipientId": "Wikidata-ID des Preisträgers",
  "settings.refLifecycleAwardGivenTo":
    "work, wenn der Titel sie gewonnen hat, person, wenn eine Person sie für den Titel gewonnen hat",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Wiedergaben durch alle Konten auf allen aktivierten Medienservern, mit einem Scryer-Benutzer verknüpft oder nicht, summiert. Unbekannt mit Grund audience_not_read, bis jedes Konto kürzlich gelesen wurde, und mit den üblichen Gründen für Wiedergabefakten, wann immer Wiedergabefakten unbekannt sind.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "IDs der Benutzer, deren Merklisten den Titel enthalten. Eine Merkliste ist die eigene aktivierte, angemeldete Merkliste eines Benutzers bei Plex, Trakt, TMDb oder MDBList, die Plan-to-Watch-Liste bei Simkl oder MyAnimeList oder die Planning-Liste bei AniList. Unbekannt mit Grund watchlist_not_synced, solange eine Merkliste nie synchronisiert hat, zuletzt fehlgeschlagen ist, ausgeschaltet ist, nicht synchronisieren soll oder ihr Konto verloren hat, und mit Grund watchlist_stale, solange eine nicht kürzlich synchronisiert hat.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Benutzernamen der Benutzer, deren Merklisten den Titel enthalten; unbekannt mit Grund user_not_found, wenn einer von ihnen nicht mehr existiert, und mit Grund watchlist_not_synced oder watchlist_stale, solange eine Merkliste nicht kürzlich synchronisiert hat",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "True, wenn die Merkliste irgendeines Benutzers den Titel enthält; unbekannt mit Grund watchlist_not_synced oder watchlist_stale, solange eine Merkliste nicht kürzlich synchronisiert hat",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "True, wenn die Merkliste einer anfragenden Person den Titel enthält; fehlt mit Grund title_not_requested, wenn niemand ihn angefragt hat, unbekannt mit Grund watchlist_not_synced oder watchlist_stale, solange eine Merkliste nicht kürzlich synchronisiert hat",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "RFC3339-Zeitstempel, wann Scryer den Titel zum ersten Mal auf einer Merkliste gesehen hat; fehlt mit Grund not_on_a_watchlist, wenn keine Merkliste ihn enthält, unbekannt mit Grund watchlist_not_synced oder watchlist_stale, solange eine Merkliste nicht kürzlich synchronisiert hat",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Anbieter, deren Merklisten den Titel jetzt enthalten; unbekannt mit Grund watchlist_not_synced oder watchlist_stale, solange eine Merkliste nicht kürzlich synchronisiert hat",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "IDs der Benutzer, die das Element auf einem aktivierten Jellyfin- oder Emby-Server als Favorit markiert haben. Ein Titel zählt jeden Favoriten von ihm; ein Serien- oder Staffelfavorit zählt für jede Staffel und Folge der Serie; ein Folgenfavorit zählt für diese Folge, ihre Staffel und die Serie. Scryer kann keine Plex-Favoriten lesen: unbekannt mit Grund favorites_unsupported, wenn jeder aktivierte Server Plex ist, und mit Grund favorite_member_unobservable, solange ein verknüpfter Benutzer nur über Plex sichtbar ist. Unbekannt mit Grund favorites_member_not_read, solange die Favoriten eines verknüpften Benutzers nicht kürzlich vollständig gelesen wurden, und mit Grund favorites_unreadable, wenn die gespeicherten Favoriten nicht gelesen werden konnten. Nach einem Upgrade bleiben die Favoritenfakten unbekannt, bis der erste Durchlauf Favoriten gelesen hat.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Benutzernamen der Benutzer, die das Element als Favorit markiert haben, gezählt wie bei favorited_by_user_ids; unbekannt mit Grund user_not_found, wenn einer von ihnen nicht mehr existiert, und aus denselben Gründen wie favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "True, wenn ein aus Jellyfin oder Emby gelesener Favorit das Element abdeckt, gezählt wie bei favorited_by_user_ids, unabhängig davon, ob das Konto mit einem Scryer-Benutzer verknüpft ist. False, sobald die Favoriten jedes Kontos auf jedem aktivierten Jellyfin- und Emby-Server kürzlich vollständig gelesen wurden und keiner das Element abdeckt. Unbekannt mit Grund audience_favorites_not_read, solange ein Konto auf einem solchen Server nicht kürzlich vollständig gelesen wurde, mit Grund audience_favorites_unsupported, solange ein Plex-Server aktiviert ist, da Plex-Konten Favoriten haben könnten, die Scryer nicht lesen kann, und mit Grund favorites_unsupported, favorite_member_unobservable oder favorites_unreadable wie bei favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "True, wenn eine anfragende Person das Element als Favorit markiert hat, gezählt wie bei favorited_by_user_ids; fehlt mit Grund title_not_requested, wenn niemand es angefragt hat, unbekannt mit Grund requester_not_linked, wenn eine anfragende Person kein verknüpftes Medienserver-Konto hat, mit Grund favorites_member_not_read, wenn die Favoriten einer anfragenden Person nicht kürzlich vollständig gelesen wurden, und mit Grund favorites_unsupported, favorite_member_unobservable oder favorites_unreadable wie bei favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Ein Eintrag pro Staffel im Bereich, nach Staffelnummer. Eine abgespielte Folge zählt dazu, wie weit ein Zuschauer gekommen ist, unabhängig von ihrem Ausstrahlungsdatum; eine Staffel mit einer Folge, deren Ausstrahlung nicht bestimmt werden kann, hat null als Zahl ausgestrahlter und gesehener Folgen. Die Werte für Anfragende sind die der besten einzelnen anfragenden Person und null, wenn niemand den Titel angefragt hat. Unbekannt mit Grund requester_not_linked oder requester_not_yet_swept, wenn eine anfragende Person nicht beobachtet werden kann. Unbekannt, solange Wiedergabesignale unvollständig oder veraltet sind oder ein abgespieltes Element keinen verknüpften Benutzer hat; fehlt mit Grund not_a_series bei einem Film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "Die höchste Staffel und Folge, die eine anfragende Person abgespielt hat oder gerade abspielt; das erneute Ansehen einer früheren Folge senkt sie nie. Fehlt mit Grund title_not_requested, wenn niemand den Titel angefragt hat, und mit Grund never_watched, wenn keine anfragende Person eine Folge im Bereich abgespielt hat oder abspielt; unbekannt mit Grund requester_not_linked oder requester_not_yet_swept, wenn eine anfragende Person nicht beobachtet werden kann. Unbekannt, solange Wiedergabesignale unvollständig oder veraltet sind oder ein abgespieltes Element keinen verknüpften Benutzer hat; fehlt mit Grund not_a_series bei einem Film.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "Die Folgennummer der am weitesten fortgeschrittenen Folge zu requester_furthest_season_number, innerhalb ihrer Staffel. Fehlt mit Grund title_not_requested, wenn niemand den Titel angefragt hat, und mit Grund never_watched, wenn keine anfragende Person eine Folge im Bereich abgespielt hat oder abspielt; unbekannt mit Grund requester_not_linked oder requester_not_yet_swept, wenn eine anfragende Person nicht beobachtet werden kann. Unbekannt, solange Wiedergabesignale unvollständig oder veraltet sind oder ein abgespieltes Element keinen verknüpften Benutzer hat; fehlt mit Grund not_a_series bei einem Film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "Die ausgestrahlten Folgen der am weitesten fortgeschrittenen Staffel, die die anfragende Person dort abgespielt hat, in Prozent der ausgestrahlten Folgen der Staffel. Eine gerade laufende Folge verschiebt die am weitesten fortgeschrittene Staffel, zählt aber erst als abgespielt, wenn ein Durchlauf die Wiedergabe erfasst hat. Unbekannt mit Grund episode_air_date_unresolved, wenn diese Staffel eine Folge hat, deren Ausstrahlung nicht bestimmt werden kann. Fehlt mit Grund title_not_requested, wenn niemand den Titel angefragt hat, und mit Grund never_watched, wenn keine anfragende Person eine Folge im Bereich abgespielt hat oder abspielt; unbekannt mit Grund requester_not_linked oder requester_not_yet_swept, wenn eine anfragende Person nicht beobachtet werden kann. Unbekannt, solange Wiedergabesignale unvollständig oder veraltet sind oder ein abgespieltes Element keinen verknüpften Benutzer hat; fehlt mit Grund not_a_series bei einem Film.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "Die Staffel der letzten Wiedergabe einer anfragenden Person, einschließlich einer gerade laufenden Folge. Unbekannt mit Grund episode_play_time_missing, wenn eine ihrer Wiedergaben keine Zeit hat. Fehlt mit Grund title_not_requested, wenn niemand den Titel angefragt hat, und mit Grund never_watched, wenn keine anfragende Person eine Folge im Bereich abgespielt hat oder abspielt; unbekannt mit Grund requester_not_linked oder requester_not_yet_swept, wenn eine anfragende Person nicht beobachtet werden kann. Unbekannt, solange Wiedergabesignale unvollständig oder veraltet sind oder ein abgespieltes Element keinen verknüpften Benutzer hat; fehlt mit Grund not_a_series bei einem Film.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "Die Folgennummer der letzten Wiedergabe einer anfragenden Person, einschließlich einer gerade laufenden Folge, innerhalb ihrer Staffel. Unbekannt mit Grund episode_play_time_missing, wenn eine ihrer Wiedergaben keine Zeit hat. Fehlt mit Grund title_not_requested, wenn niemand den Titel angefragt hat, und mit Grund never_watched, wenn keine anfragende Person eine Folge im Bereich abgespielt hat oder abspielt; unbekannt mit Grund requester_not_linked oder requester_not_yet_swept, wenn eine anfragende Person nicht beobachtet werden kann. Unbekannt, solange Wiedergabesignale unvollständig oder veraltet sind oder ein abgespieltes Element keinen verknüpften Benutzer hat; fehlt mit Grund not_a_series bei einem Film.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Ein Eintrag pro verknüpftem Benutzer, der eine Folge im Bereich abgespielt hat, nach Benutzer-ID. Unbekannt mit Grund user_not_found, wenn einer von ihnen nicht mehr existiert. Unbekannt, solange Wiedergabesignale unvollständig oder veraltet sind oder ein abgespieltes Element keinen verknüpften Benutzer hat; fehlt mit Grund not_a_series bei einem Film.",
  "settings.refLifecycleFileAudioLanguages":
    "In der Datei vorhandene Audiosprachen",
  "settings.refLifecycleFileSubtitleLanguages":
    "In der Datei vorhandene Untertitelsprachen",
  "settings.refLifecycleFileAddedAt":
    "RFC3339-Zeitstempel, zu dem die Datei hinzugefügt wurde",
  "settings.refLifecycleFactsSeriesMovies":
    "In die Zeitleiste dieser Serie verknüpfte Filme, jeweils mit eigenen Tags. Nur bei Serien vorhanden: Bei einem Film fehlt der Schlüssel ganz, bei einer Serie ohne verknüpfte Filme ist er bekannt leer. add_tags und remove_tags schreiben diese nie; sie wirken auf den Titel des Elements.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Ein Eintrag pro verknüpftem Film; siehe input.observations.series_movies.value[] unten",
  "settings.refLifecycleSectionSeriesMovies":
    "— Ein Eintrag pro verknüpftem Film in input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— Ein Eintrag pro verknüpftem Film in input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId":
    "Kennung der Serienfilm-Verknüpfung",
  "settings.refLifecycleSeriesMovieName": "Titel des verknüpften Films",
  "settings.refLifecycleSeriesMovieYear":
    "Erscheinungsjahr des verknüpften Films, falls bekannt",
  "settings.refLifecycleSeriesMovieMonitored":
    "Ob die Beschaffung für diesen verknüpften Film aktiviert ist",
  "settings.refLifecycleSeriesMovieHasFile":
    "Ob dieser verknüpfte Film eine Datei auf der Festplatte hat",
  "settings.refLifecycleSeriesMovieTags":
    "Benutzerdefinierte Tags dieses verknüpften Films aus derselben Registry wie Titel-Tags. Ein Serienfilm hat eigene Tags; er erbt nicht die der Serie.",
  "settings.ruleBuilderModeLabel": "Editor",
  "settings.ruleBuilderModeSimple": "Einfach",
  "settings.ruleBuilderUnavailable":
    "Die Quelle dieser Regel wurde von Hand bearbeitet oder stammt nicht aus dem einfachen Editor, daher kann sie nur als Rego bearbeitet werden.",
  "settings.ruleBuilderEditAsRego": "Als Rego bearbeiten",
  "settings.ruleBuilderEditAsRegoTitle": "Diese Regel als Rego bearbeiten?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Sobald du den Code bearbeitest, bleibt sie eine erweiterte Regel und kann nicht mehr im einfachen Editor geöffnet werden, auch nicht nach dem Speichern.",
  "settings.ruleBuilderIncomplete":
    "Einige Auswahlen sind unvollständig. Korrigiere die im Editor markierten Punkte und speichere dann.",
  "settings.ruleBuilderConditions": "Bedingungen",
  "settings.ruleBuilderJoinAll": "Alle Bedingungen treffen zu",
  "settings.ruleBuilderJoinAny": "Irgendeine Bedingung trifft zu",
  "settings.ruleBuilderAddCondition": "Bedingung hinzufügen",
  "settings.ruleBuilderActionSubject": "Wirkt auf",
  "settings.ruleBuilderAction": "Aktion",
  "settings.ruleBuilderActionPlaceholder": "Aktion wählen",
  "settings.ruleBuilderActionConditions": "Nur wenn",
  "settings.ruleBuilderActionConditionsHelp":
    "Diese Aktion läuft nur, wenn auch diese Bedingungen zutreffen, zusätzlich zu den Bedingungen der Regel. Andere Aktionen sind nicht betroffen.",
  "settings.ruleBuilderAddActionCondition":
    "Bedingung nur für diese Aktion hinzufügen",
  "settings.ruleBuilderAddAction": "Aktion hinzufügen",
  "settings.ruleBuilderProblemActionRequired": "Wähle eine Aktion.",
  "settings.ruleBuilderFact": "Fakt",
  "settings.ruleBuilderFactPlaceholder": "Fakt wählen",
  "settings.ruleBuilderOperator": "Vergleich",
  "settings.ruleBuilderValue": "Wert",
  "settings.ruleBuilderDays": "Tage",
  "settings.lifecycleBuilderActionsHelp":
    "Aktionen laufen in der aufgeführten Reihenfolge. Nicht kombinierbare Aktionen werden deaktiviert, sobald eine widersprüchliche gewählt ist.",
  "settings.ruleBuilderOutputConflict": "Nicht kombinierbar mit {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Qualitätsprofil wählen",
  "settings.ruleBuilderUserPlaceholder": "Benutzer wählen",
  "settings.ruleBuilderListPlaceholder": "Liste wählen",
  "settings.lifecycleBuilderLibraryPlaceholder": "Bibliothek wählen",
  "settings.lifecycleBuilderRootPlaceholder": "Stammordner wählen",
  "settings.ruleBuilderTagsPlaceholder": "Tags wählen",
  "settings.ruleBuilderNoTags": "Es wurden noch keine Tags erstellt.",
  "settings.ruleBuilderOpIsTrue": "ist wahr",
  "settings.ruleBuilderOpIsFalse": "ist falsch",
  "settings.ruleBuilderOpEquals": "ist gleich",
  "settings.ruleBuilderOpNotEquals": "ist ungleich",
  "settings.ruleBuilderOpGreaterThan": "ist größer als",
  "settings.ruleBuilderOpGreaterOrEqual": "ist mindestens",
  "settings.ruleBuilderOpLessThan": "ist kleiner als",
  "settings.ruleBuilderOpLessOrEqual": "ist höchstens",
  "settings.ruleBuilderOpContains": "enthält",
  "settings.ruleBuilderOpNotContains": "enthält nicht",
  "settings.ruleBuilderOpIsEmpty": "ist leer",
  "settings.ruleBuilderOpIsNotEmpty": "ist nicht leer",
  "settings.ruleBuilderOpMoreThanDaysAgo": "liegt mehr als N Tage zurück",
  "settings.ruleBuilderOpLessThanDaysAgo": "liegt weniger als N Tage zurück",
  "settings.ruleBuilderOpHasValue": "hat einen Wert",
  "settings.ruleBuilderOpHasNoValue": "hat keinen Wert",
  "settings.ruleBuilderProblemNoConditions":
    "Füge mindestens eine Bedingung hinzu.",
  "settings.ruleBuilderOpIsOneOf": "ist einer von",
  "settings.ruleBuilderOpIsNotOneOf": "ist keiner von",
  "settings.ruleBuilderOpContainsAny": "enthält einen von",
  "settings.ruleBuilderOpContainsNone": "enthält keinen von",
  "settings.ruleBuilderValues": "Werte",
  "settings.ruleBuilderValuesPerLine": "Ein Wert pro Zeile",
  "settings.ruleBuilderProblemNoOutputs": "Wähle mindestens ein Ergebnis.",
  "settings.ruleBuilderProblemFactRequired": "Wähle einen Fakt.",
  "settings.ruleBuilderProblemFactUnknown":
    "Dieser Fakt ist für diese Regel nicht verfügbar.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Wähle einen Vergleich für diesen Fakt.",
  "settings.ruleBuilderProblemValueRequired": "Gib einen Wert ein.",
  "settings.ruleBuilderProblemValueNotNumber": "Gib eine Zahl ein.",
  "settings.ruleBuilderProblemValueNotDays":
    "Gib eine ganze Zahl von Tagen bis 100000 ein.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Dieser Wert enthält Zeichen, die eine Regel nicht aufnehmen kann.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Jeder Eintrag darf nur einmal vorkommen.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Diese Option ist für diese Regel nicht verfügbar.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Diese Option kann nicht mit einer anderen gewählten Option kombiniert werden.",
  "settings.ruleBuilderProblemOutputRequired": "Wähle eines von: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Gib eine ganze Zahl ein.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Diese Zahl liegt außerhalb des erlaubten Bereichs.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Wähle einen der angebotenen Werte.",
  "settings.ruleBuilderProblemValueInvalid":
    "Dieser Wert enthält Zeichen, die hier nicht erlaubt sind.",
  "settings.ruleBuilderProblemValueTooLong": "Dieser Wert ist zu lang.",
  "settings.ruleBuilderProblemValueTooMany":
    "Diese Liste hat zu viele Einträge.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Diese Regel nennt eine Option, die diese Version nicht kennt.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Diese Option braucht außerdem {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Nicht mehr angeboten: {{values}}. Die Regel behält es, bis du etwas anderes wählst.",
  "settings.ruleBuilderSchemaLoading":
    "Der einfache Editor wird geladen. Der Rego-Editor funktioniert in der Zwischenzeit.",
  "settings.ruleBuilderSchemaFailed":
    "Der einfache Editor konnte nicht geladen werden. Bearbeite die Regel als Rego oder öffne die Seite erneut, um es noch einmal zu versuchen.",
  "settings.scoringBuilderOutputs": "Punktzahl",
  "settings.scoringBuilderOutputsHelp":
    "Wähle eins: Punkte zur Punktzahl des Release hinzufügen oder das Release sperren. Der Code benennt den Bewertungseintrag in Entscheidungsprotokollen.",
  "settings.scoringBuilderAdjustScore": "Punktzahl anpassen",
  "settings.scoringBuilderBlock": "Release sperren",
  "settings.scoringBuilderCode": "Code",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Punkte",
  "settings.requestBuilderOutputs": "Entscheidung und Änderungen",
  "settings.requestBuilderOutputsHelp":
    "Wähle höchstens eine Stimme: genehmigen, ablehnen oder zur Prüfung zurückhalten. Eine Regel kann außerdem ändern, was eine Genehmigung schreibt, Tags hinzufügen oder eine Benachrichtigung senden, mit oder ohne Stimme. Begründungscodes können jede dieser Optionen begleiten.",
  "settings.requestBuilderMonitorPlaceholder": "Überwachung wählen",
  "settings.requestBuilderLanguagesPlaceholder": "Sprachen wählen",
  "settings.requestDeclaredActionsTitle": "Was diese Regel tun kann",
  "settings.requestDeclaredActionsNone": "Nichts deklariert",
  "settings.requestRuleWarningsTitle": "Warnungen",
  "settings.requestRuleWarningLocation": "Zeile {{line}}, Spalte {{column}}:",
  "settings.requestBuilderOriginManual": "Von Hand angefragt",
  "settings.requestBuilderOriginPublicList": "Aus einer öffentlichen Liste",
  "settings.requestBuilderOriginPersonalList": "Aus einer persönlichen Liste",
  "settings.lifecycleDeclaredActionsNone": "Keine Aktionen",
  "settings.lifecycleDecidedActionsNone": "Keine Aktionen",
  "settings.lifecycleRuleWarningsTitle": "Warnungen",
  "settings.lifecycleRuleWarningLocation": "Zeile {{line}}, Spalte {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Aktionen ohne Wert sind Booleans: Definiere sie mit if, und die Aktion gilt, wenn der Rumpf zutrifft. Für den Titel: unmonitor, monitor, search, fetch_subtitles, delete_files und delete_title. Für eine Staffel einer Serie: monitor_season, unmonitor_season, delete_season_files und fetch_season_subtitles. Für eine Folge: monitor_episode, unmonitor_episode, delete_episode_files und fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Aktionen mit Wert weisen mit := ein Literal zu. set_quality_profile, move_to_library, move_to_root, notify, notify_season und notify_episode nehmen eine Zeichenkette; add_tags und remove_tags nehmen eine Liste von Zeichenketten. Eine else-Kette darf zwischen Literalen wählen; ein berechneter Wert wird abgelehnt.",
  "settings.refLifecycleOutputHelpers":
    "Jeder andere Regelname ist eine eigene Hilfsregel. Sie wirkt nur, wenn eine Aktion, unknown oder reasons sie verwendet.",
  "settings.refLifecycleActionsTitle": "Aktionen",
  "settings.refLifecycleActionsOrder":
    "Scryer wendet die Aktionen eines Elements in dieser Reihenfolge an, egal in welcher Reihenfolge die Quelle sie aufführt: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) gibt die ganzen Tage zwischen einem RFC3339-Zeitstempel und der Auswertungszeit zurück, days_since(input.facts.added_at) > 180 bedeutet also vor mehr als 180 Tagen hinzugefügt.",
  "settings.refLifecycleActionsNotify":
    "notify sendet seine Nachricht einmal, nachdem die anderen Aktionen der Regel tatsächlich etwas geändert haben, oder sofort, wenn notify die einzige Aktion der Regel ist. Es wird nichts gesendet, wenn jede Aktion bereits umgesetzt war. Vorschauen und Probeläufe senden nie.",
  "settings.refLifecycleActionsConflicts":
    "Widersprüchliche Aktionen werden mit einem Grund zurückgehalten, statt eine davon anzuwenden. Das gilt für ein einzelnes Element, etwa monitor zusammen mit unmonitor oder dasselbe Tag hinzugefügt und entfernt, und auch für einen Titel gegenüber seinen Staffeln oder Folgen und eine Staffel gegenüber ihren Folgen, etwa wenn eine Serie überwacht wird, während die Dateien einer ihrer Staffeln gelöscht werden.",
  "settings.refLifecycleTagActionsTitle": "Tag-Aktionen",
  "settings.refLifecycleTagActionsNote":
    "add_tags und remove_tags schreiben Benutzer-Tags auf den getroffenen Titel. Jedes Label muss in der Tag-Registry existieren, die ein Administrator in den Einstellungen pflegt, und Labels werden in Kleinbuchstaben gespeichert — eine Regel, die ein später gelöschtes Tag nennt, wird mit tag_not_defined zurückgehalten, statt es zu schreiben.",
  "settings.refLifecycleTagOscillationNote":
    "Zwei Regeln, die für dasselbe Label auf demselben Titel gegensätzliche Änderungen schreiben, halten beide Kandidaten mit tag_patch_conflict zurück, statt die zuletzt gelaufene gewinnen zu lassen. Eine Regel, die ein Label hinzufügt, und eine andere, die es in einem späteren Lauf entfernt, wird so nicht erkannt: Das ist ein Fehler beim Schreiben, der das Tag endlos hin- und herschaltet, also grenze die beiden so ein, dass sie nicht beide zutreffen können.",
  "settings.lifecycleTemplateGallery": "Startvorlagen",
  "settings.lifecycleTemplateApply": "Vorlage verwenden",
  "settings.lifecycleTemplateFacetMovie": "Filme",
  "settings.lifecycleTemplateFacetShow": "Serien",
  "settings.lifecycleTemplateGraceBadge": "{{count}} Tage Schonfrist",
  "settings.lifecycleTemplateNoGraceBadge": "Keine Schonfrist",
  "settings.lifecycleTemplateNeedsProfileBadge": "Zielprofil angeben",
  "settings.lifecycleTemplateDeadWantedTitle": "Tote Gesucht-Einträge",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Titel, die du noch überwachst, für die aber nie eine Datei eingetroffen ist. Fakten sind einfache Werte, daher wird ein Titel, dessen Überwachungs- oder Dateistatus Scryer nicht sehen kann, zurückgehalten statt getroffen. Nach einer Schonfrist von 30 Tagen wird die Überwachung des Bereichs aufgehoben, und bereits vorhandene Dateien bleiben unangetastet.",
  "settings.lifecycleTemplateLibraryAgingTitle": "Bibliotheksalterung",
  "settings.lifecycleTemplateLibraryAgingDescription":
    "Achtung: Diese Vorlage löscht den Titel und seine Dateien. Alles mit einer Datei altert aus, sofern es nicht das Tag „keep“ trägt. Zuerst läuft eine Schonfrist von 180 Tagen, und die Instanzschalter sowie die eigene Scharfschaltung dieser Regel müssen noch zustimmen, bevor etwas entfernt wird.",
  "settings.lifecycleTemplateAddedLongAgoTitle":
    "Vor über 180 Tagen hinzugefügt",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Trifft auf Titel zu, die vor mehr als 180 Tagen hinzugefügt wurden. Die Überwachung des Bereichs wird aufgehoben, die Dateien bleiben. Ein Titel ohne erfasstes Hinzufügedatum trifft nicht zu.",
  "settings.lifecycleTemplateOversizedTitle": "Übergroße Releases",
  "settings.lifecycleTemplateOversizedDescription":
    "Titel, deren Dateien zusammen mehr als 40 GB groß sind. Setzt den Titel auf ein benanntes Qualitätsprofil und sucht erneut. Ersetze vor dem Speichern den Platzhalter „Compact 1080p“ durch eines deiner Profile.",
  "settings.lifecycleTemplateFourKPurgeTitle": "4K-Bereinigung",
  "settings.lifecycleTemplateFourKPurgeDescription":
    "Jeder Titel mit einer 2160p-Datei. Nach einer Schonfrist von 7 Tagen wechselt er auf ein benanntes Qualitätsprofil und sucht erneut. Ersetze vor dem Speichern den Platzhalter „Compact 1080p“ in der Quelle durch eines deiner Profile.",
  "settings.lifecycleTemplateRequestedExpiryTitle": "Ablauf angefragter Medien",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    "Achtung: Diese Vorlage löscht den Titel und seine Dateien. Titel, die über eine Anfrage kamen, altern nach 120 Tagen aus, sofern sie nicht das Tag „keep“ tragen.",
  "settings.lifecycleTemplateDepartedRequesterTitle":
    "Ausgeschiedene anfragende Person",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    "Achtung: Diese Vorlage löscht den Titel und seine Dateien. Sie trifft auf Titel zu, die von einem benannten Benutzer angefragt wurden — ändere den Platzhalter „departed-user“ vor dem Speichern in den gemeinten Benutzernamen, sonst trifft sie auf nichts zu.",
  "settings.lifecycleTemplateSystemAddedTitle":
    "Bereinigung vom System hinzugefügter Titel",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Titel, die ein Scan entdeckt hat, statt dass eine Person sie hinzugefügt hat, und die eine Datei haben. Nach 60 Tagen wird die Überwachung des Bereichs aufgehoben, und die Dateien bleiben, wo sie sind.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Von allen Anfragenden gesehen",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Achtung: Diese Vorlage löscht den Titel und seine Dateien. Sie trifft nach einer Schonfrist von 30 Tagen auf angefragte Filme zu, die jede ihrer anfragenden Personen inzwischen abgespielt hat. Nur Filme: Scryer erfasst Wiedergaben pro Film und pro Folge, nie pro Serie, daher wird eine Serie zurückgehalten statt getroffen. Sie wird auch zurückgehalten, wenn eine anfragende Person kein verknüpftes Medienserver-Konto hat oder die letzte Signalsynchronisierung über 48 Stunden alt ist — ein unvollständiges Bild der Wiedergaben ist kein Grund zum Löschen.",
  "settings.lifecycleTemplateExpiredLeasesTitle":
    "Abgelaufene Anfrage-Reservierungen",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Achtung: Diese Vorlage löscht den Titel und seine Dateien. Sie trifft nach einer Schonfrist von 7 Tagen auf Titel zu, deren Anfrage-Reservierungen alle abgelaufen sind. Eine noch nicht begonnene Reservierung — der Titel wurde noch nicht importiert — bleibt unangetastet, ebenso ein Titel, der nie eine Reservierung hatte.",
  "settings.lifecycleTemplateNoProfileTitle": "Kein Qualitätsprofil",
  "settings.lifecycleTemplateNoProfileDescription":
    "Titel ohne zugewiesenes Qualitätsprofil. Fügt das Tag needs-review hinzu, damit eine Person ein Profil wählen kann; sonst ändert sich nichts.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Neueste 3 heruntergeladene Folgen behalten",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Achtung: Diese folgenbezogene Vorlage hebt die Überwachung heruntergeladener Folgen auf und löscht sie, wenn sie nach Ausstrahlungsdatum älter als die neuesten drei sind. Specials, künftige Folgen, fehlende Dateien und ungeklärte Daten erhalten keinen Rang und treffen daher nicht zu. Geschützte Folgen belegen trotzdem Plätze unter den neuesten drei.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Neueste 2 heruntergeladene Staffeln behalten",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Achtung: Diese staffelbezogene Vorlage hebt die Überwachung von Staffeln auf und löscht deren Dateien, wenn sie – gemessen an der neuesten berechtigten heruntergeladenen Folge jeder Staffel – älter als die neuesten zwei sind. Specials, künftige Folgen, fehlende Dateien und ungeklärte Daten erhalten keinen Rang; geschützte Staffeln belegen trotzdem Plätze.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Von allen Listen entfernt",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Titel, die jede Liste entfernt hat, öffentlich oder persönlich, sobald jeder Abgang bearbeitet wurde und der letzte mehr als 30 Tage zurückliegt. Die Überwachung des Bereichs wird aufgehoben, und die Dateien bleiben, wo sie sind.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Von einer Liste hinzugefügt und nie gesehen",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Fügt das Tag needs-review zu Titeln hinzu, die eine Liste vor mehr als 90 Tagen hinzugefügt hat und die niemand abgespielt hat. Hält zurück, wann immer das Bild der Wiedergaben unvollständig ist. Es wird nichts gelöscht.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Nächste Staffel, sobald eine anfragende Person 80 % geschafft hat",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Überwacht eine Staffel, sobald eine anfragende Person 80 % der ausgestrahlten Folgen der vorherigen Staffel erreicht hat, etwa Folge 8 von 10; dabei wird auch danach gesucht. Das geschieht innerhalb von etwa 15 Minuten, nachdem die anfragende Person diese Folge gestartet hat. Frag nur die erste Staffel an, und jede weitere folgt, während sie geschaut wird. Eine Staffel, die die anfragende Person bereits beendet hat, bleibt unangetastet. Hält zurück, wann immer das Bild der Wiedergaben unvollständig ist. Es wird nichts gelöscht.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Für Serien, die mit dem Überwachungstyp „Pilotfolge“ hinzugefügt wurden. Sobald irgendein Zuschauer die Pilotfolge startet, wird der Rest von Staffel 1 überwacht, und jede weitere Staffel wird überwacht, sobald irgendein Zuschauer zwei Folgen vor dem Ende der vorherigen Staffel ist. Das Überwachen einer Staffel sucht auch danach. Das geschieht innerhalb von etwa 15 Minuten nach dem Start dieser Folge. Eine Staffel, die jemand bereits beendet hat, bleibt unangetastet. Hält zurück, wann immer das Bild der Wiedergaben unvollständig ist. Es wird nichts gelöscht.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "Für Serien, die mit dem Überwachungstyp „Erste Staffel“ hinzugefügt wurden. Jede weitere Staffel wird überwacht, sobald irgendein Zuschauer zwei Folgen vor dem Ende der vorherigen Staffel ist; dabei wird auch danach gesucht. Das geschieht innerhalb von etwa 15 Minuten nach dem Start dieser Folge. Eine Staffel, die bereits vollständig überwacht ist oder die jemand bereits beendet hat, bleibt unangetastet. Hält zurück, wann immer das Bild der Wiedergaben unvollständig ist. Es wird nichts gelöscht.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Für Serien, die mit dem Überwachungstyp „Erste Folge jeder Staffel“ hinzugefügt wurden. Sobald irgendein Zuschauer die erste Folge einer Staffel startet, wird der Rest dieser Staffel überwacht; dabei wird auch danach gesucht. Das geschieht innerhalb von etwa 15 Minuten nach dem Start dieser Folge. Eine Staffel, die jemand bereits beendet hat, bleibt unangetastet. Hält zurück, wann immer das Bild der Wiedergaben unvollständig ist. Es wird nichts gelöscht.",
  "lists.providerSettings.heading": "Anbietereinstellungen",
  "lists.providerSettings.copy":
    "Gilt für alle Listen dieses Anbieters auf diesem Server.",
  "lists.providerSettings.required": "Erforderlich",
  "lists.providerSettings.secretStored": "Gespeichert",
  "lists.providerSettings.secretEmpty": "Nicht gesetzt",
  "lists.providerSettings.secretPlaceholder":
    "Leer lassen, um den gespeicherten Wert zu behalten",
  "lists.providerSettings.clearSecret": "Löschen",
  "lists.providerSettings.keepSecret": "Behalten",
  "lists.providerSettings.save": "Einstellungen speichern",
  "lists.providerSettings.saved": "Anbietereinstellungen gespeichert.",
  "title.listProvenance.added": "Hinzugefügt durch Liste {{name}}",
  "title.listProvenance.left": "Nicht mehr auf der Liste {{name}}",
  "script.editor.jobNamePlaceholder": "z. B. Nächtliche Bereinigung",
  "script.editor.inline": "Inline",
  "script.editor.interpreter": "Interpreter",
  "script.editor.interpreterHelp":
    "Der Interpreter, der das Skript ausführt. Lege Interpreterpfade unter Einstellungen > Skripte fest.",
  "script.editor.format": "Einrückung formatieren",
  "script.editor.formatHelp":
    "Das Skript mit der gewählten Sprache neu einrücken (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Space: Vorschläge · Tab: Einrücken · Shift+Alt+F: Einrückung formatieren",
  "script.editor.injectedVariable": "Scryer-Umgebungsvariable",
  "script.editor.snippet": "Sprach-Snippet",
  "script.editor.env.SCRYER_METADATA":
    "JSON-Metadaten, die diesen Import oder geplanten Job beschreiben. Lies sie aus der Umgebung und parse sie als JSON.",
  "script.editor.env.SCRYER_EVENT":
    "Das Ereignis, das das Skript gestartet hat: post_import oder scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Vollständiger Pfad zur importierten Mediendatei.",
  "script.editor.env.SCRYER_FACET":
    "Die Medienkategorie des importierten Titels: movie, series oder anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Name des importierten Titels.",
  "script.editor.env.SCRYER_TITLE_ID":
    "Scryer-Kennung des importierten Titels.",
  "script.editor.env.SCRYER_JOB_ID": "Scryer-Kennung des geplanten Jobs.",
  "script.editor.env.SCRYER_JOB_NAME": "Name des geplanten Jobs.",
  "script.editor.env.SCRYER_RUN_ID": "Kennung dieses Laufs des geplanten Jobs.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Wie dieser Joblauf gestartet wurde, etwa manual, startup oder schedule.",
  "script.editor.inlineHelp":
    "Das Skript läuft mit der oben gewählten Sprache.",
  "script.editor.filePathHelp":
    "Absoluter Pfad zu einem Skript auf dem Scryer-Host.",
  "script.editor.selectFile": "Skriptdatei auswählen",
  "script.editor.fileRequired": "Wähle vor dem Speichern eine Skriptdatei aus.",
  "script.editor.required": "Ein Name und ein Skript sind erforderlich.",
  "script.editor.schedule": "Zeitplan",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Ausgabestrom",
  "script.output.filter.combined": "Kombiniert",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Läuft",
  "script.schedule.kind.manual": "Manuell",
  "script.schedule.kind.interval": "Intervall",
  "script.schedule.kind.daily": "Täglich",
  "script.schedule.kind.weekly": "Wöchentlich",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Auch beim Start von Scryer ausführen",
  "script.schedule.manualHelp":
    "Der Job läuft nur, wenn du „Jetzt ausführen“ wählst.",
  "script.schedule.every": "Alle",
  "script.schedule.unit": "Einheit",
  "script.schedule.unit.minutes": "Minuten",
  "script.schedule.unit.hours": "Stunden",
  "script.schedule.unit.days": "Tage",
  "script.schedule.minimumInterval": "Das kürzeste Intervall ist eine Minute.",
  "script.schedule.time": "Uhrzeit",
  "script.schedule.days": "Tage",
  "script.schedule.day.monday": "Mo",
  "script.schedule.day.tuesday": "Di",
  "script.schedule.day.wednesday": "Mi",
  "script.schedule.day.thursday": "Do",
  "script.schedule.day.friday": "Fr",
  "script.schedule.day.saturday": "Sa",
  "script.schedule.day.sunday": "So",
  "script.schedule.cronExpression": "Cron-Ausdruck",
  "script.schedule.cronHelp":
    "Fünf Felder: Minute, Stunde, Tag des Monats, Monat, Wochentag.",
  "script.schedule.cronUnreadable":
    "Dieser Ausdruck kann nicht beschrieben werden.",
  "script.schedule.invalid": "Ungültiger Zeitplan",
  "script.schedule.nextRuns": "Nächste Läufe",
  "script.schedule.describe.everySeconds": "Alle {{count}} Sekunden",
  "script.schedule.describe.everyMinute": "Jede Minute",
  "script.schedule.describe.everyMinutes": "Alle {{count}} Minuten",
  "script.schedule.describe.everyHour": "Jede Stunde",
  "script.schedule.describe.everyHours": "Alle {{count}} Stunden",
  "script.schedule.describe.everyDay": "Jeden Tag",
  "script.schedule.describe.everyDays": "Alle {{count}} Tage",
  "script.schedule.describe.daily": "Jeden Tag um {{time}}",
  "script.schedule.describe.weekly": "{{days}} um {{time}}",
  "settings.scriptInterpreters.title": "Skript-Interpreter",
  "settings.scriptInterpreters.description":
    "Programme, mit denen Scryer Skripte in der jeweiligen Sprache ausführt. Lass ein Feld leer, um das im PATH gefundene Programm zu verwenden.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "Das Scryer-Container-Image enthält keine Interpreter. Installiere die benötigten und lass diese Pfade auf sie zeigen.",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell-Skripte laufen mit pwsh, also PowerShell 7.",
  "settings.scriptInterpreters.saved": "Interpreterpfade gespeichert",
  "lists.tab.personal": "Persönlich",
  "lists.accounts.heading": "Deine Konten",
  "lists.accounts.copy":
    "Verbinde ein Konto, um deinen privaten Listen und Merkliste zu folgen. Nur du kannst deine Konten und persönlichen Listen sehen.",
  "lists.accounts.connect": "Verbinden",
  "lists.accounts.installProviders":
    "Installiere und aktiviere unten einen Anbieter für persönliche Listen und verbinde dann hier dein Konto.",
  "lists.plugins.heading": "Listenanbieter-Plugins",
  "lists.accounts.askForProviders":
    "Bitte einen Administrator, ein Listenanbieter-Plugin zu installieren und zu aktivieren, damit du dein Konto verbinden und privaten Listen oder Merklisten folgen kannst.",
  "profile.listAccounts": "Konten für persönliche Listen",
  "profile.mediaServerAccounts": "Medienserver-Konten",
  "lists.accounts.connected": "Verbunden",
  "lists.accounts.reconnect": "Erneut verbinden",
  "lists.accounts.connectAnother": "Weiteres Konto verbinden",
  "lists.accounts.connectAnotherHint":
    "Der Anbieter verbindet das Konto, das dort gerade angemeldet ist. Um ein anderes hinzuzufügen, melde dich im Anbieterfenster damit an.",
  "lists.accounts.notConnected": "Nicht verbunden",
  "lists.accounts.needsReconnect": "Muss neu verbunden werden",
  "lists.accounts.waiting":
    "Schließe die Autorisierung im Anbieterfenster ab. Die Bestätigung wird automatisch geprüft.",
  "lists.accounts.key.checking": "Schlüssel wird beim Anbieter geprüft …",
  "lists.accounts.key.where": "Wo du ihn findest",
  "lists.accounts.key.private":
    "Dein Schlüssel wird verschlüsselt auf diesem Server gespeichert, nur für deine eigenen Listen verwendet und nie wieder angezeigt.",
  "lists.accounts.key.replace":
    "Das Speichern eines neuen Schlüssels ersetzt den für dieses Konto gespeicherten.",
  "lists.accounts.key.approval":
    "Nachdem der Schlüssel akzeptiert wurde, öffnet sich ein Anbieterfenster, in dem du die Verbindung genehmigst.",
  "lists.accounts.key.missing": "Gib zuerst deinen Schlüssel ein.",
  "lists.accounts.linkFailed":
    "Das Konto konnte nicht verbunden werden. Starte die Verbindung erneut.",
  "lists.accounts.pollRetrying":
    "Die Freigabe konnte gerade nicht geprüft werden. Es wird weiter versucht, bis die Sitzung abläuft.",
  "lists.accounts.originNotAllowed":
    "Unter dieser Adresse können keine Konten verbunden werden. Wenn Scryer über einen veröffentlichten Container-Port, einen Reverse-Proxy oder einen Hostnamen erreicht wird, bitte einen Administrator, die öffentliche URL von Scryer festzulegen; andernfalls öffne Scryer über localhost oder die Adresse, auf der es lauscht.",
  "lists.accounts.linkExpired":
    "Diese Sitzung ist abgelaufen. Starte unter Listen eine neue Verbindung.",
  "lists.accounts.popupBlocked":
    "Erlaube Pop-ups, um dieses Konto zu bestätigen, und verbinde es erneut.",
  "lists.accounts.finishing": "Kontoverbindung wird abgeschlossen…",
  "lists.accounts.linked": "Konto verbunden.",
  "lists.accounts.returnToLists": "Zurück zu deinen persönlichen Listen",
  "lists.accounts.unlink": "Kontoverknüpfung aufheben",
  "lists.accounts.confirmUnlink": "Aufheben bestätigen",
  "lists.accounts.unlinkHelp":
    "Das Aufheben entfernt Abonnements dieses Kontos. Deine Bibliotheksdateien bleiben erhalten.",
  "lists.accounts.unlinked": "Kontoverknüpfung aufgehoben.",
  "lists.providerApps.heading": "Eigenes OAuth",
  "lists.providerApps.copy":
    "Die Projekt-Apps funktionieren ohne Registrierung. Optional kannst du eine eigene Trakt-, AniList- oder MyAnimeList-App für die direkte Verbindung dieser Instanz registrieren.",
  "lists.providerApps.simklDefault": "Simkl verwendet die Projekt-App.",
  "lists.providerApps.useOwn": "Eigene Anbieter-App verwenden",
  "lists.providerApps.clientId": "Client-ID",
  "lists.providerApps.clientSecret": "Client-Geheimnis",
  "lists.providerApps.traktSecretHint":
    "Für Trakt optional. Trakt meldet Mitglieder per PKCE an; nur ältere Trakt-Apps benötigen ein Geheimnis.",
  "lists.providerApps.redirectUri": "Weiterleitungs-URI",
  "lists.providerApps.redirectHelp":
    "Registriere die URL /lists/oauth/callback dieser Instanz beim Anbieter. Lasse das Geheimnis leer, um den gespeicherten Wert zu behalten.",
  "episodeAssign.action": "Neu zuweisen",
  "episodeAssign.dialogTitle": "Episode zuweisen",
  "episodeAssign.dialogDescription":
    "Wähle die Episode, zu der {{name}} gehört. Scryer benennt die Datei für diese Episode um und verschiebt sie an ihren Platz.",
  "episodeAssign.pendingDescription":
    "Scryer konnte nicht erkennen, welche Episode {{name}} ist. Wähle die Episode, und Scryer importiert die Datei dorthin.",
  "episodeAssign.unnamed": "diese Datei",
  "episodeAssign.targetLabel": "Episode",
  "episodeAssign.loadingEpisodes": "Episoden werden geladen…",
  "episodeAssign.loadFailed": "Episoden konnten nicht geladen werden.",
  "episodeAssign.unchanged": "Die Datei ist dieser Episode bereits zugewiesen.",
  "episodeAssign.apply": "Zuweisen & umbenennen",
  "episodeAssign.originalReleaseName": "Ursprünglicher Release-Name",
  "episodeAssign.applying": "Wird zugewiesen…",
  "episodeAssign.replaceTitle": "Diese Episode hat bereits eine Datei",
  "episodeAssign.replaceDescription":
    "Durch die Zuweisung wird diese Datei zur primären Datei der Episode. Die bisherige Datei bleibt als zusätzliche Datei auf dem Datenträger.",
  "episodeAssign.replaceApply": "Ersetzen und zuweisen",
  "episodeAssign.success": "Datei zugewiesen und umbenannt.",
  "episodeAssign.failed": "Die Datei konnte nicht zugewiesen werden.",
  "episodeAssign.seasonGroup": "Staffel {{season}}",
  "episodeAssign.filterPlaceholder": "Episoden filtern…",
  "episodeAssign.filterLabel": "Episoden filtern",
  "episodeAssign.listLabel": "Episoden",
  "episodeAssign.noMatches": "Keine passenden Episoden.",
  "episodeAssign.selectPlaceholder": "Episode auswählen…",
  "episodeAssign.refusal.noEpisodes": "Wähle mindestens eine Episode.",
  "episodeAssign.refusal.outsideTitle":
    "Diese Episode gehört zu einem anderen Titel.",
  "episodeAssign.refusal.primaryConflict":
    "Diese Episode hat bereits eine primäre Datei.",
  "episodeAssign.refusal.notEpisodic":
    "Nur Serien- und Anime-Dateien können Episoden zugewiesen werden.",
  "episodeAssign.refusal.unsupportedFile":
    "Diese Datei kann nicht zwischen Episoden verschoben werden. Serienfilm-Dateien und Disc-Images bleiben an ihrem Platz.",
  "episodeAssign.refusal.destinationOccupied":
    "Eine andere Datei trägt bereits den Namen, den diese Episode ergibt. Verschiebe oder entferne sie und versuche es erneut.",
  "episodeAssign.refusal.renameRefused":
    "Scryer konnte die Datei für diese Episode nicht benennen. Prüfe den Bibliotheksordner und die Benennungsvorlage des Titels.",
  "episodeAssign.refusal.renameFailed":
    "Das Verschieben der Datei unter ihren neuen Namen ist fehlgeschlagen. Datei und Episoden blieben unverändert.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Episodennummerierung ist mehrdeutig",
  "pendingImports.reason.library_layout_choice_required":
    "Diese Dateien könnten entweder den offiziellen oder den Community-Staffeln folgen",
  "pendingImports.layoutChoice.official":
    "Dateien verwenden offizielle Staffeln",
  "pendingImports.layoutChoice.community":
    "Dateien verwenden Community-Staffeln",
  "pendingImports.layoutChoice.failed":
    "Die Bibliotheksnummerierung konnte nicht gespeichert werden.",
  "settings.lifecycleExecutionReason.playbackHold":
    "Angehalten: Dieser Titel wird gerade auf einem Medienserver abgespielt.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "Angehalten: Ein Medienserver konnte nicht gefragt werden, ob gerade etwas abgespielt wird.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "Angehalten: Der Medienserver zeigt eine Wiedergabe, die neuer ist als der gespeicherte Wiedergabeverlauf.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "Angehalten: Der Verlauf des Medienservers zeigt eine Wiedergabe durch ein Konto, das der Wiedergabeverlauf nicht berücksichtigt.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "Angehalten: Der Medienserver konnte den Wiedergabeverlauf vor der Aktion nicht bestätigen.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "Angehalten: Ein verbundener Medienserver hat kein passendes Element, daher konnte der Wiedergabeverlauf vor der Aktion nicht geprüft werden.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Diese Regel löscht, hat aber kein Limit für Titel pro Lauf, daher werden ihre Aktionen nicht ausgeführt. Sie wird weiterhin ausgewertet und als Vorschau angezeigt; setze ein Limit, damit sie handeln kann.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Angehalten: Seit die Favoriten zuletzt gelesen wurden, hat ein Konto auf dem Medienserver dieses Element oder die Serie bzw. eine Staffel der geprüften Folgen als Favorit markiert.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Angehalten: Bevor die Aktion lief, wurde die Regel deaktiviert, auf Probelauf gesetzt oder entschärft, oder ihr Sicherheitstor hat geschlossen.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Nicht ausgeführt: Bei der erneuten Prüfung unmittelbar vor der Aktion trifft die Regel nicht mehr auf den Titel zu.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Angehalten: Bei der erneuten Prüfung unmittelbar vor der Aktion konnte die Regel nicht entscheiden. Sie wird beim nächsten Lauf erneut geprüft.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Angehalten: Für den Titel läuft ein Grab, Download oder Import.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Angehalten: Scryer konnte nicht feststellen, ob für den Titel ein Grab, Download oder Import läuft.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Angehalten: Eine Speicherplatzbereinigung löscht gerade Dateien. Die Aktion wartet, bis sie abgeschlossen ist.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Angehalten: Diese Aktion kann für dieses Element nicht ausgeführt werden, etwa eine Aktion für den ganzen Titel auf einer Staffel oder Folge.",
  "settings.lifecycleExecutionReason.titleMissing":
    "Der Titel ist nicht mehr in der Bibliothek, daher wurde nichts getan.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Angehalten: Die Dateien des Titels werden gerade verschoben oder umbenannt. Die Aktion läuft, sobald das abgeschlossen ist.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Angehalten durch einen früheren Lauf, der seine Aktionsschritte aufgebraucht hatte. Läufe haben dieses Limit nicht mehr; die Aktion läuft beim nächsten Lauf.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Angehalten: In diesem Lauf sind Löschungen wiederholt fehlgeschlagen, daher warten die übrigen Löschungen auf den nächsten Lauf.",
  "settings.lifecycleExecutionReason.actionSucceeded":
    "Die Aktion wurde abgeschlossen.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Nichts zu ändern: Der Titel war bereits so, wie die Aktion ihn hinterlassen würde.",
  "settings.lifecycleExecutionReason.retryPending":
    "Die Aktion ist aus einem Grund fehlgeschlagen, der sich erledigen kann. Sie wird erneut versucht.",
  "settings.lifecycleExecutionReason.actionFailed":
    "Die Aktion ist fehlgeschlagen und wird nicht erneut versucht. Der Aktionsverlauf enthält den Fehler.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "Die Aktion wurde vor ihrem Abschluss gestoppt, zum Beispiel als Scryer neu gestartet wurde. Sie wurde für einen erneuten Lauf freigegeben.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Angehalten: Einige Dateien lassen sich nicht den Folgen dieser Staffel oder Folge zuordnen, daher ist ihr Löschen nicht sicher.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Angehalten: Das Qualitätsprofil, das diese Regel setzt, benennt nicht mehr genau ein Profil. Es wurde umbenannt oder entfernt, oder zwei Profile tragen denselben Namen.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Angehalten: Die für dieses Element entschiedenen Aktionen können nicht zusammen ausgeführt werden, etwa dasselbe Tag hinzufügen und entfernen.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Angehalten: Bei der erneuten Prüfung unmittelbar vor der Aktion entscheidet die Regel jetzt andere Aktionen. Die nächste Auswertung ersetzt diesen Kandidaten.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Angehalten: Dieser Kandidat trägt eine Aktion, die der aktuelle Quelltext der Regel nicht mehr deklariert, daher läuft er nie.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Titel pro Lauf",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "Die Höchstzahl an Titeln, auf die diese Regel in einem Lauf wirkt. Eine Regel, die Dateien oder Titel löscht, braucht dieses Limit.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Kein Limit",
  "settings.lifecycleRuleLoadRefused":
    "Diese Regel kann so, wie sie gespeichert ist, nicht laufen.",
  "settings.lifecycleSequenceStepMonitor": "Überwachen",
  "settings.lifecycleSequenceStepFetchSubtitles": "Untertitel abrufen",
  "settings.lifecycleSequenceStepMoveToLibrary": "In Bibliothek verschieben",
  "settings.lifecycleSequenceStepMoveToRoot": "In Stammordner verschieben",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Lebenszyklusregel hat benachrichtigt",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Angehalten: Ein Tag, das diese Regel schreibt, ist unter Einstellungen › Tags nicht mehr definiert.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Angehalten: Eine andere Regel würde ein Tag hinzufügen, das diese Regel entfernt, oder eines entfernen, das sie hinzufügt.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Angehalten: Eine andere Regel hat kürzlich das Gegenteil mit der Überwachung dieses Titels gemacht.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Angehalten: Die Regel hat Aktionen entschieden, die nicht zusammen ausgeführt werden können, daher wurde nichts angewendet.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Angehalten: Die Bibliothek, die diese Verschiebung nennt, entspricht nicht mehr genau einer Bibliothek.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Angehalten: Die Bibliothek, die diese Verschiebung nennt, enthält eine andere Art von Titel.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Angehalten: Der Stammordner, den diese Verschiebung nennt, ist kein Stammordner der Bibliothek des Titels.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Angehalten: Die Verschiebung wurde abgelehnt oder ihr Plan ist veraltet. Die Dateien bleiben, wo sie sind, und die Verschiebung wird erneut versucht.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Nicht ausgeführt: Das Qualitätsprofil, für das entschieden wurde, gehört nicht mehr zum Titel. Es wurde entfernt oder ausgeschaltet.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "Die Dateien einer Staffel oder Folge können für ein zusätzliches Qualitätsprofil nicht gelöscht werden. Nur die Dateien des ganzen Titels in diesem Profil können gelöscht werden.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "Der Verschiebeplan hat sich geändert, bevor er starten konnte. Er wird beim nächsten Durchlauf neu geplant.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Einige Dateien brauchen eine Entscheidung, bevor sie verschoben werden können.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "Das Ziel hat keinen Platz für diese Dateien.",
  "error.ruleActionRequired":
    "Definiere mindestens eine Aktion, etwa unmonitor, delete_files oder add_tags, damit diese Regel etwas tun kann.",
  "error.ruleActionHeadFunction":
    "Eine Aktion kann nicht als Funktion geschrieben werden. Schreib sie stattdessen als Regel.",
  "error.ruleMixesReportAndRequestHeads":
    "Eine Regel entscheidet über Medienanfragen oder Meldungen fehlerhafter Dateien, nicht über beides. Verschiebe die Meldungsköpfe (mark_bad, reject_report) in eine eigene Regel.",
  "error.ruleForeignDataReference":
    "Diese Regel liest Daten außerhalb ihres eigenen Pakets. Verwende stattdessen input.",
  "error.ruleWithTargetNotAllowed":
    "Diese Regel kann {{path}} nicht mit „with“ ersetzen. Ihre Entscheidung muss auf dem beruhen, was Scryer beobachtet hat.",
  "error.ruleHeadDefinedAsFunction":
    "{{path}} hat für Scryer eine Bedeutung und kann keine Funktion sein. Schreib es stattdessen als Regel.",
  "error.ruleQualityProfileUnknown":
    "Kein Qualitätsprofil hat diesen Namen, daher kann die Regel es nicht anwenden.",
  "error.ruleQualityProfileAmbiguous":
    "Mehr als ein Qualitätsprofil hat diesen Namen. Benenne eines um, damit die Regel ein einziges Profil nennt.",
  "error.ruleAddedQualityProfileUnknown":
    "Keine Bibliothek, für die diese Regel gilt, fügt ein Qualitätsprofil mit diesem Namen hinzu, daher kann die Regel es nicht ausschalten.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Eine Bibliothek, für die diese Regel gilt, fügt mehr als ein Qualitätsprofil mit diesem Namen hinzu. Benenne eines um, damit die Regel ein einziges Profil nennt.",
  "error.ruleMonitorUnsupported":
    "Keine Bibliothek, für die diese Regel gilt, akzeptiert diesen Überwachungstyp.",
  "error.ruleAudioLanguageUnknown": "Scryer kennt diese Audiosprache nicht.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Lege die Titel pro Lauf fest. Diese Aktionen der Regel brauchen es: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "Die Regel definiert keine Aktion und könnte daher nie etwas tun.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "Die Bibliothek, die diese Verschiebung nennt, enthält eine andere Art von Titel als die Bibliotheken der Regel.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "Die Bibliothek, die diese Verschiebung nennt, existiert nicht.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "Der Stammordner, den diese Verschiebung nennt, ist kein konfigurierter Bibliotheks-Stammordner.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "Die Regel hat diesem Element weder eine Entscheidung noch einen Fehler gegeben.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "Das Qualitätsprofil, das diese Regel setzt, existiert nicht.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Die Titel pro Lauf müssen mindestens 1 sein.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Lege die Titel pro Lauf fest: Diese Regel kann löschen.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Ein anderes Speichern hat diese Regel zuerst geändert. Es wurde nichts gespeichert; lade die Regel neu und versuche es erneut.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Diese Regel wurde gespeichert, bevor Regeln ihre eigenen Aktionen deklarierten, daher läuft sie nie. Ersetze ihren Quelltext, damit sie wieder läuft.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Ob irgendjemand mit einem Konto auf einem verbundenen Medienserver den Eintrag abgespielt hat, mit Scryer verknüpft oder nicht; nennt niemanden",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Wann irgendjemand mit einem Konto auf einem verbundenen Medienserver den Eintrag zuletzt abgespielt hat",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True, wenn ein beliebiges Konto auf einem aktivierten Medienserver ihn abgespielt hat, unabhängig davon, ob das Konto mit einem Scryer-Benutzer verknüpft ist; bei Staffeln und Serien zählt jede ausgestrahlte Episode. Unbekannt mit Grund audience_not_read, bis eine Synchronisierung in den letzten 48 Stunden jedes Konto auf jeder aktivierten Verbindung gelesen hat, und mit den üblichen Gründen, wann immer Wiedergabe-Fakten unbekannt sind.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "RFC3339-Zeitstempel der letzten Wiedergabe durch ein beliebiges Konto; fehlt mit Grund never_watched, wenn niemand ihn abgespielt hat, und ist unbekannt mit Grund play_time_missing (episode_play_time_missing bei Staffeln und Serien), wenn eine Wiedergabe keine erfasste Zeit hat, oder audience_not_read, wenn nicht alle Konten gelesen wurden",
  "settings.lifecyclePreviewFacts": "Vom Regelwerk gelesene Fakten",
  "uiText.tables": "Tabellen",
  "uiText.table": "Tabelle",
  "uiText.rows": "Zeilen",
  "uiText.restoreWarnings": "Warnungen zur Wiederherstellung",
  "uiText.libraryTitle": "Bibliothekstitel",
  "uiText.sizeGiBOptional": "Größe (GiB, optional)",
  "uiText.inputsChangedResultIsStale":
    "Eingaben geändert; Ergebnis ist veraltet.",
  "uiText.incompleteScoringPreview": "Unvollständige Bewertungsvorschau",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Dieses Ergebnis enthält Auswertungsfehler und kann daher nicht bestimmen, ob der Download zugelassen wird.",
  "uiText.profile": "Profil:",
  "uiText.context": "Kontext:",
  "uiText.tags": "Tags:",
  "uiText.evaluationErrors": "Auswertungsfehler",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Erstelle in Weaver einen Integrations-API-Schlüssel:",
  "uiText.openWeaverSecuritySettings": "Weaver-Sicherheitseinstellungen öffnen",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "vervollständige die Weaver-URL oben, um den Link zu erzeugen.",
  "uiText.discoveringProwlarrIndexers": "Prowlarr-Indexer werden ermittelt …",
  "uiText.sponsor": "Sponsern",
  "uiText.social": "Soziale Medien",
  "uiText.kbps": "kbps",
  "uiText.forced": "[Erzwungen]",
  "uiText.default": "[Standard]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Dateien Folgen oder Serienfilmen zuordnen für",
  "uiText.openDownloadClientsSettings":
    "Einstellungen für Download-Clients öffnen",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Dieser Download enthält Archive. Entpacke sie, bevor du Mediendateien zuordnest.",
  "uiText.extractArchivesPreview": "Archive entpacken & Vorschau",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "Die Videodateien in diesem Download haben keine erkannte Endung.",
  "uiText.queueing": "Wird eingereiht …",
  "uiText.more": "mehr",
  "uiText.noSubs": "Keine Untertitel",
  "uiText.mON": "Überw.",
  "uiText.oAuthApplications": "OAuth-Anwendungen",
  "uiText.jellyfinPluginOAuth": "OAuth für das Jellyfin-Plugin",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Erstelle einen eigenständigen OAuth-Client für das Jellyfin-Plugin. Dafür sind weder eine Jellyfin-Medienserververbindung noch eine Kontoverknüpfung nötig.",
  "uiText.oAuthClient": "OAuth-Client:",
  "uiText.automaticAccountLinking": "Automatische Kontoverknüpfung:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "Die Kontoverknüpfung kann diese öffentliche URL nicht verwenden:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "Das Plugin meldet sich weiterhin an; bis dies behoben ist, gewährt es nur Bibliothekszugriff.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Mehr als ein OAuth-Client ist als Jellyfin-Plugin registriert. Lösche alle bis auf einen, bevor sich das Plugin anmeldet.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Für diesen Client ist keine Callback-URL registriert. Bearbeite ihn, um den Plugin-Callback hinzuzufügen.",
  "uiText.publicJellyfinBaseURL": "Öffentliche Jellyfin-Basis-URL",
  "uiText.createJellyfinPluginClient": "Jellyfin-Plugin-Client erstellen",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Abgleich des OAuth-Clients für das Jellyfin-Plugin ausstehend",
  "uiText.retryClientList": "Clientliste erneut laden",
  "uiText.managedApplications": "Verwaltete Anwendungen",
  "uiText.managedByScryer": "Von Scryer verwaltet",
  "uiText.customApplications": "Eigene Anwendungen",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Es sind keine eigenen OAuth-Anwendungen registriert.",
  "uiText.displayName": "Anzeigename",
  "uiText.hTTPSCallbackURLs": "HTTPS-Callback-URLs",
  "uiText.oneExactHTTPSURLPerLine": "Eine exakte HTTPS-URL pro Zeile.",
  "uiText.multiFactorAuthentication": "Mehrfaktor-Authentifizierung",
  "uiText.local": "· lokal",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "Der gewählte Emby-Connect-Benutzer muss für die Einrichtung ein lokaler Administrator sein.",
  "uiText.embyConnectUsernameOrEmail": "Emby-Connect-Benutzername oder E-Mail",
  "uiText.embyServer": "Emby-Server",
  "uiText.remote": "· entfernt",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Benutzern die Anmeldung über Emby Connect erlauben",
  "uiText.testConnect": "Connect testen",
  "uiText.defaultPermissions": "Standardberechtigungen",
  "uiText.allowed": "Erlaubt",
  "uiText.denied": "Verweigert",
  "uiText.aPIKeys": "API-Schlüssel",
  "uiText.copyThisKeyNow": "Kopiere diesen Schlüssel jetzt",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Zu deiner Sicherheit zeigt Scryer ihn nicht noch einmal an.",
  "uiText.copyKey": "Schlüssel kopieren",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "Das Erstellen von API-Schlüsseln ist durch die aktuelle Sicherheitsrichtlinie deaktiviert.",
  "uiText.loadingAPIKeys": "API-Schlüssel werden geladen …",
  "uiText.noAPIKeysYet": "Noch keine API-Schlüssel.",
  "uiText.expires": "Läuft ab",
  "uiText.sponsorButton": "Sponsor-Schaltfläche",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Den Sponsor-Link in der Fußzeile der Navigation anzeigen.",
  "uiText.connectedApps": "Verbundene Apps",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "OAuth-Integrationen, die berechtigt sind, in deinem Namen auf Scryer zuzugreifen.",
  "uiText.noConnectedApps": "Keine verbundenen Apps.",
  "uiText.authorized": "Autorisiert:",
  "uiText.lastUsed": "Zuletzt verwendet:",
  "uiText.revoke": "Widerrufen",
  "uiText.linkEmbyAccount": "Emby-Konto verknüpfen",
  "uiText.verifyAccountSecurity": "Kontosicherheit bestätigen",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Bestätige einen aktuellen Faktor, bevor du Passkeys, TOTP oder Wiederherstellungscodes verwaltest.",
  "uiText.tOTPOrRecoveryCode": "TOTP oder Wiederherstellungscode",
  "uiText.verifyPassword": "Passwort bestätigen",
  "uiText.verifyWithPasskey": "Mit Passkey bestätigen",
  "uiText.verifyCode": "Code bestätigen",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Für dieses Konto ist kein Faktor zur erneuten Authentifizierung verfügbar. Melde dich ab und wieder an und versuche die Änderung der Kontosicherheit dann erneut.",
  "uiText.managedByThePackAuthor": "Vom Autor des Pakets verwaltet.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Um einen Medienserver (z. B. Jellyfin) zu benachrichtigen, erstelle zuerst eine",
  "uiText.mediaServerConnection": "Medienserververbindung",
  "uiText.enterDetailsManually": "Details manuell eingeben",
  "uiText.bundle": "Paket",
  "uiText.filesystem": "Dateisystem",
  "uiText.serviceHealth": "Dienstzustand",
  "uiText.datastore": "Datenspeicher",
  "uiText.migration": "Migration",
  "uiText.indexerStatsLast24h": "Indexer-Statistiken (letzte 24 Std.)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "Die Zahlen umfassen Anfragen, die Scryer sendet. Die Zahlen der Prowlarr-Unterindexer enthalten keine Anfragen, die Prowlarr intern stellt.",
  "uiText.lastQuery": "Letzte Abfrage:",
  "uiText.observedCallsToday": "Beobachtete Aufrufe heute:",
  "uiText.since": "(seit",
  "uiText.observedSince": "Beobachtet seit",
  "uiText.searchRuns": "Suchläufe:",
  "uiText.failed": "fehlgeschlagen)",
  "uiText.providerAPIUsage": "API-Nutzung beim Anbieter:",
  "uiText.providerGrabUsage": "Grab-Nutzung beim Anbieter:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Keine Indexer-Aktivität in den letzten 24 Stunden.",
  "uiText.eventsLoaded": "Ereignisse geladen",
  "uiText.movie": "Film",
  "uiText.wantedItem": "Gesuchter Eintrag",
  "uiText.confirmItSYou": "Bestätige, dass du es bist",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Schließe einen eingerichteten Authentifizierungsfaktor ab, um die Anmeldung zu beenden.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Stattdessen einen Authenticator- oder Wiederherstellungscode verwenden",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Kannst du deinen Passkey nicht verwenden? Wende dich an einen Administrator, um dein Konto wiederherzustellen.",
  "uiText.backToSignIn": "Zurück zur Anmeldung",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Schütze dein Konto mit einem Passkey oder einer Authenticator-App.",
  "uiText.createAPasskey": "Passkey erstellen",
  "uiText.useAnAuthenticatorAppInstead":
    "Stattdessen eine Authenticator-App verwenden",
  "uiText.keepMeSignedIn": "Angemeldet bleiben",
  "uiText.signInWithEmby": "Mit Emby anmelden",
  "uiText.completingAuthorization": "Autorisierung wird abgeschlossen …",
  "uiText.scopes": "Bereiche",
  "uiText.libraryAccess": "Bibliothekszugriff",
  "uiText.jellyfinAccountLinking": "Jellyfin-Kontoverknüpfung",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Kontoverknüpfung nicht gewährt: keine geeignete Jellyfin-Verbindung.",
  "uiText.retryValidation": "Prüfung wiederholen",
  "uiText.deny": "Ablehnen",
  "uiText.isReadyToApply": "ist bereit zum Anwenden.",
  "uiText.installedRulePacks": "Installierte Regelpakete",
  "uiText.pack": "Paket",
  "uiText.lastUpdated": "Zuletzt aktualisiert",
  "uiText.autoUpdate": "Automatisch aktualisieren",
  "uiText.available": "verfügbar",
  "uiText.updateFailed": "Aktualisierung fehlgeschlagen",
  "uiText.check": "Prüfen",
  "uiText.removedUpstream": "Upstream entfernt",
  "uiText.serviceIsRestarting": "Dienst wird neu gestartet …",
  "uiText.noArt": "Kein Bild",
  "uiText.loadingView": "Ansicht wird geladen …",
  "uiText.loadingLibrary": "Bibliothek wird geladen …",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Deine Titel und die Bibliothekseinrichtung werden geprüft.",
  "uiText.currentDownload": "Aktueller Download:",
  "uiText.state": "Zustand:",
  "uiText.pageNotFound": "Seite nicht gefunden",
  "uiText.thePageYouRequestedDoesNotExist":
    "Die angeforderte Seite existiert nicht.",
  "uiText.goToHome": "Zur Startseite",
  "uiText.liveServiceOutput": "Live-Ausgabe des Dienstes",
  "uiText.buffered": "gepuffert",
  "uiText.line": "Zeile",
  "uiText.shown": "angezeigt ·",
  "uiText.matching": "passend",
  "uiText.noLogsAvailableYet": "Noch keine Logs verfügbar.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Diese alte Text-Logzeile hat keine JSON-Ereignisdaten.",
  "uiText.aPIExplorerIsUnavailable": "Der API-Explorer ist nicht verfügbar.",
  "uiText.home": "Start",
  "uiText.managedTRaSHGuides": "Verwaltete TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "reines Bewertungs-Sprachpaket für",
  "routeError.notFoundDetail":
    "Die gesuchte Seite existiert nicht oder wurde verschoben.",
  "routeError.requestFailed": "Anfrage fehlgeschlagen",
  "routeError.serverStatus":
    "Der Server hat einen Fehler zurückgegeben ({{status}}).",
  "routeError.somethingWrong": "Etwas ist schiefgelaufen",
  "routeError.unexpected": "Unerwarteter Fehler",
  "routeError.unknownDetail":
    "Beim Laden dieser Seite ist ein unbekannter Fehler aufgetreten.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Nur Bewertungsvorschau. Dies speichert diese Regel nicht, lässt keinen Download zu und erzeugt keinen Verlauf.",
  "rules.previewDraftSafety":
    "Nur Bewertungsvorschau. Dies speichert diesen Entwurf nicht, lässt keinen Download zu und erzeugt keinen Verlauf.",
  "uiAttr.18_and_over": "Ab 18",
  "uiAttr.My_Indexer": "Mein Indexer",
  "uiAttr.Select_provider": "Anbieter auswählen",
  "uiAttr.My_Download_Client": "Mein Download-Client",
  "uiAttr.Social_links": "Social-Media-Links",
  "uiAttr.Cancel_import": "Import abbrechen",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Dies stoppt den wartenden oder laufenden Import. Die Quelldateien bleiben erhalten, und nur die temporäre Importausgabe wird entfernt.",
  "uiAttr.Calendar_monitoring_filter": "Überwachungsfilter des Kalenders",
  "uiAttr.Calendar_media_types": "Medientypen des Kalenders",
  "uiAttr.Refresh_requests": "Anfragen aktualisieren",
  "uiAttr.Request_filters": "Anfragefilter",
  "uiAttr.Level": "Stufe",
  "uiAttr.Filter_log_text": "Logtext filtern …",
  "uiAttr.App": "App",
  "uiAttr.Replace_in_progress_download": "Laufenden Download ersetzen?",
  "uiAttr.API_explorer": "API-Explorer",
  "uiAttr.Search_movies_shows_and_anime": "Filme, Serien und Anime suchen",
  "uiAttr.Library_title": "Bibliothekstitel",
  "uiAttr.Episode": "Folge",
  "uiAttr.Unknown": "Unbekannt",
  "uiAttr.New_API_key": "Neuer API-Schlüssel",
  "uiAttr.e_g_Home_automation": "z. B. Hausautomation",
  "uiAttr.Expires": "Läuft ab",
  "uiAttr.Revoke_API_key": "API-Schlüssel widerrufen?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Callback-URL des Jellyfin-Plugins kopieren",
  "uiAttr.Example_integration": "Beispielintegration",
  "uiAttr.Enabled": "Aktiviert",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "Das Deaktivieren widerruft sofort alle bestehenden Berechtigungen und Tokens für diese Anwendung.",
  "uiAttr.Delete_OAuth_application": "OAuth-Anwendung löschen?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "Das Löschen dieser Anwendung widerruft sofort ihre bestehenden OAuth-Berechtigungen und Tokens. Dies kann nicht rückgängig gemacht werden.",
  "uiAttr.Copy_OAuth_client_ID": "OAuth-Client-ID kopieren",
  "uiAttr.Current_password": "Aktuelles Passwort",
  "uiAttr.TOTP_or_recovery_code": "TOTP oder Wiederherstellungscode",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "API-Schlüssel auf Benutzer mit Systemeinstellungen beschränken",
  "uiAttr.Require_MFA_for_Emby_login": "MFA für die Emby-Anmeldung verlangen",
  "uiAttr.Show_Sponsor_button": "Sponsor-Schaltfläche anzeigen",
  "uiAttr.Permissions": "Berechtigungen",
  "uiAttr.Block_releases_over_100_GiB": "Releases über 100 GiB blockieren",
  "uiAttr.My_Webhook": "Mein Webhook",
  "uiAttr.Installed_rule_packs": "Installierte Regelpakete",
  "uiAttr.Apply_rule_pack_update": "Regelpaket-Update anwenden",
  "uiAttr.Uninstall_rule_pack": "Regelpaket deinstallieren",
  "uiAttr.Select_a_server": "Server auswählen",
  "uiAttr.Preparing_authorization": "Autorisierung wird vorbereitet",
  "uiAttr.Granted_scopes": "Gewährte Bereiche",
  "uiAttr.Authenticator_or_recovery_code":
    "Authenticator- oder Wiederherstellungscode",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Gib einen Code aus deiner Authenticator-App oder einen Wiederherstellungscode ein.",
  "catalog.summary.movie": "{{formattedCount}} Titel",
  "catalog.summary.movies": "{{formattedCount}} Titel",
  "catalog.summary.series": "{{formattedCount}} Serien",
  "catalog.summary.anime": "{{formattedCount}} Anime",
  "requests.queueTitle": "Anfragewarteschlange",
  "requests.myTitle": "Meine Anfragen",
  "requests.status.dismissed": "Verworfen",
  "label.movie": "Film",
  "label.all": "Alle",
  "calendar.locale": "de",
  "calendar.today": "Heute",
  "calendar.month": "Monat",
  "calendar.week": "Woche",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Film",
  "calendar.type.series": "Serie",
  "calendar.seasonEpisode": "Staffel {{season}}, Folge {{episode}}",
  "calendar.episode": "Folge {{episode}}",
  "calendar.library": "Bibliothek: {{library}}",
  "calendar.typeLabel": "Typ: {{type}}",
  "calendar.notMonitored": "(Nicht überwacht)",
  "calendar.dateAtTime": "{{date}} um {{time}}",
  "oauth.ui.OAuth_application_updated": "OAuth-Anwendung aktualisiert.",
  "oauth.ui.OAuth_application_created": "OAuth-Anwendung erstellt.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Gib eine gültige öffentliche HTTPS-Basis-URL für Jellyfin ein.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Mehrere eigene OAuth-Clients verwenden genau diesen Jellyfin-Callback. Entferne die Duplikate, bevor du fortfährst.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Der OAuth-Client für das Jellyfin-Plugin ist bereits konfiguriert.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "Das Ergebnis des Erstellens ist unsicher. Die OAuth-Anwendungen werden neu geladen, bevor ein weiteres Erstellen erlaubt ist.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "OAuth-Client für das Jellyfin-Plugin erstellt.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "OAuth-Anwendung gelöscht und ihre Berechtigungen widerrufen.",
  "oauth.ui.reconciling_the_created_client":
    "erstellter Client wird abgeglichen",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "mehrdeutig: mehrere eigene Clients verwenden genau diesen Callback; entferne die Duplikate, bevor du fortfährst",
  "oauth.ui.not_configured_for_this_callback":
    "für diesen Callback nicht konfiguriert",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "mehrdeutig: mehr als eine geeignete Jellyfin-Verbindung passt zu dieser öffentlichen URL",
  "oauth.ui.connection_status_unavailable": "Verbindungsstatus nicht verfügbar",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "gib eine öffentliche HTTPS-URL ein, um die Verbindungszuordnung zu prüfen",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "erfordert genau eine aktivierte Jellyfin-Verbindung mit Verknüpfung, einem API-Schlüssel und genau dieser öffentlichen URL",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Gib eine öffentliche HTTPS-URL ein, um den exakten Callback abzuleiten.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Verwendet Scryers eingebaute native Callback-Richtlinie.",
  "oauth.ui.Register_an_application": "Anwendung registrieren",
  "oauth.ui.Save_application": "Anwendung speichern",
  "oauth.ui.Create_application": "Anwendung erstellen",
  "oauth.ui.Delete_application": "Anwendung löschen",
  "rules.template.freeleech-bonus.title": "Freeleech-Releases bevorzugen",
  "rules.template.freeleech-bonus.description":
    "500 Punkte für Freeleech-Releases von Torznab-Indexern hinzufügen",
  "rules.template.halfleech-bonus.title": "Half-Leech-Releases bevorzugen",
  "rules.template.halfleech-bonus.description":
    "200 Punkte für Half-Leech-Releases (50 % Download) hinzufügen",
  "rules.template.well-seeded-bonus.title": "Gut geseedete Torrents bevorzugen",
  "rules.template.well-seeded-bonus.description":
    "Releases mit 10+ Seedern aufwerten, solche mit weniger als 3 abwerten. Es zählen die Zahlen, die der Indexer beim Finden oder Holen des Releases angegeben hat",
  "rules.template.block-exe-torrents.title": "Keine .exe-Torrents",
  "rules.template.block-exe-torrents.description":
    "Torrents stark abwerten, deren Titel eine Endung für ausführbare Dateien nennt",
  "rules.template.prefer-web-dl.title": "WEB-DL gegenüber WEBRip bevorzugen",
  "rules.template.prefer-web-dl.description":
    "Releases mit Quelle WEB-DL um 100 Punkte aufwerten",
  "rules.template.prefer-hevc.title": "HEVC bevorzugen",
  "rules.template.prefer-hevc.description":
    "HEVC-Releases um 100 Punkte aufwerten und x264 bei 4K um 200 abwerten",
  "rules.template.size-limits.title":
    "Kompakte Releases bevorzugen, übergroße abwerten",
  "rules.template.size-limits.description":
    "Releases unter 5 GiB aufwerten; über 100 GiB -10000 anwenden",
  "rules.template.prefer-atmos-audio.title": "Atmos-Audio bevorzugen",
  "rules.template.prefer-atmos-audio.description":
    "Einen kleinen Bonus für Atmos-Releases und einen leichten Abzug, wenn Atmos fehlt",
  "rules.template.release-group-scores.title": "Release-Gruppen bevorzugen",
  "rules.template.release-group-scores.description":
    "Releases der von dir aufgeführten Gruppen aufwerten; verwende einen negativen Score, um sie stattdessen abzuwerten",
  "rules.template.block-old-releases.title":
    "Releases älter als 1 Jahr abwerten",
  "rules.template.block-old-releases.description":
    "Releases stark abwerten, die beim Finden oder Holen älter als 365 Tage waren. Das Alter wird beim Grab eingefroren, eine Datei wird also nicht alt, nur weil sie in der Bibliothek liegt. Ein Release mit unbekanntem Alter wird nicht abgewertet",
  "rules.template.block-obfuscated-retagged.title":
    "Verschleierte oder umgetaggte Releases abwerten",
  "rules.template.block-obfuscated-retagged.description":
    "Releases mit normalisierten Signalen für Verschleierung oder Umtaggen stark abwerten",
  "rules.template.block-hardcoded-subs.title":
    "Eingebrannte Untertitel abwerten",
  "rules.template.block-hardcoded-subs.description":
    "Releases mit fest eingebrannten (hardcoded) Untertiteln stark abwerten",
  "rules.category.All": "Alle",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Qualität",
  "rules.category.Size": "Größe",
  "rules.category.Audio": "Audio",
  "rules.category.Groups": "Gruppen",
  "rules.category.Penalties": "Abzüge",
  "jobs.builtin.LibraryScanMovies.name": "Bibliotheksscan: Filme",
  "jobs.builtin.LibraryScanMovies.description":
    "Die Filmbibliothek scannen und fehlende Filmdateien importieren.",
  "jobs.builtin.LibraryScanSeries.name": "Bibliotheksscan: Serien",
  "jobs.builtin.LibraryScanSeries.description":
    "Die Serienbibliothek scannen und Folgendateien abgleichen.",
  "jobs.builtin.LibraryScanAnime.name": "Bibliotheksscan: Anime",
  "jobs.builtin.LibraryScanAnime.description":
    "Die Anime-Bibliothek scannen und Folgendateien abgleichen.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Bibliotheksaktualisierung im Hintergrund: Filme",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Leichte Aktualisierung der Filmbibliothek für neu entdeckte Ordner oder Dateien.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Bibliotheksaktualisierung im Hintergrund: Serien",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Leichte Serienaktualisierung, die neue Ordner und hinzugekommene Dateiänderungen entdeckt.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Bibliotheksaktualisierung im Hintergrund: Anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Leichte Anime-Aktualisierung, die neue Ordner und hinzugekommene Dateiänderungen entdeckt.",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr-Synchronisierung",
  "jobs.builtin.ProwlarrSync.description":
    "Aktivierte verwaltete Prowlarr-Instanzen synchronisieren und untergeordnete Indexer abgleichen.",
  "jobs.builtin.RssSync.name": "RSS-Synchronisierung",
  "jobs.builtin.RssSync.description":
    "RSS-Feeds aktivierter Indexer abrufen und neue Releases bewerten.",
  "jobs.builtin.SubtitleSearch.name": "Untertitelsuche",
  "jobs.builtin.SubtitleSearch.description":
    "Fehlende Untertitel für überwachte Medien suchen.",
  "jobs.builtin.PluginRegistryRefresh.name":
    "Aktualisierung des Plugin-Katalogs",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Die Metadaten des installierten Plugin-Katalogs aktualisieren.",
  "jobs.builtin.Housekeeping.name": "Aufräumen",
  "jobs.builtin.Housekeeping.description":
    "Veraltete Datensätze bereinigen und abgelaufene Artefakte löschen.",
  "jobs.builtin.HealthChecks.name": "Zustandsprüfungen",
  "jobs.builtin.HealthChecks.description":
    "Konfigurierte Zustandsprüfungen des Systems ausführen.",
  "jobs.builtin.AutoBackup.name": "Automatische Sicherung",
  "jobs.builtin.AutoBackup.description":
    "Täglich einen Sicherungs-Snapshot erstellen und die neuesten erfolgreichen automatischen Sicherungen behalten.",
  "jobs.builtin.PendingReleaseProcessing.name":
    "Verarbeitung ausstehender Releases",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Kompatibilitätsjob; ausstehende Releases werden während der RSS-Synchronisierung neu bewertet.",
  "jobs.builtin.StagedNzbPrune.name": "Bereinigung bereitgestellter NZBs",
  "jobs.builtin.StagedNzbPrune.description":
    "Abgelaufene bereitgestellte NZB-Artefakte bereinigen.",
  "jobs.builtin.FullHashBackfill.name": "Nachberechnung vollständiger Hashes",
  "jobs.builtin.FullHashBackfill.description":
    "Fehlende Inhalts-Hashes ganzer Dateien langsam berechnen, damit Duplikaterkennung und Verschiebeprüfung etwas zum Vergleichen haben.",
  "jobs.builtin.DiscoverySync.name": "Entdecken-Synchronisierung",
  "jobs.builtin.DiscoverySync.description":
    "Aktualität der lokalen Entdecken-Daten bewerten und SMG-Entdecken-Snapshots aktualisieren.",
  "jobs.builtin.ArtworkEncoding.name": "Bildkodierung",
  "jobs.builtin.ArtworkEncoding.description":
    "Ausstehende Bilder über Nacht kodieren; „Jetzt ausführen“ übergeht das nächtliche Zeitfenster.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Aktualisierung des Titelbild-Caches",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Entfernte Bild-URLs von SMG aktualisieren und lokal verarbeitete Titelbilder neu erstellen.",
  "jobs.builtin.TitleDeletion.name": "Titellöschung",
  "jobs.builtin.TitleDeletion.description":
    "Ausgewählte Titel aus dem Katalog löschen.",
  "jobs.builtin.LibraryDeletion.name": "Bibliothekslöschung",
  "jobs.builtin.LibraryDeletion.description":
    "Eine Bibliothek löschen und ihre Titel aus dem Katalog entfernen; die Dateien bleiben auf dem Datenträger.",
  "jobs.builtin.TitleRename.name": "Titelumbenennung",
  "jobs.builtin.TitleRename.description":
    "Dateien ausgewählter Titel umbenennen.",
  "jobs.builtin.MediaFileRescore.name": "Dateibewertungen aktualisieren",
  "jobs.builtin.MediaFileRescore.description":
    "Ausgewählte Dateien nach den aktuellen Bewertungsregeln bewerten.",
  "jobs.builtin.MediaFileDeletion.name": "Löschung von Mediendateien",
  "jobs.builtin.MediaFileDeletion.description":
    "Eine Mediendatei vom Datenträger und aus dem Katalog löschen.",
  "jobs.builtin.RecycleBinRestore.name": "Wiederherstellung aus dem Papierkorb",
  "jobs.builtin.RecycleBinRestore.description":
    "Eine Datei aus dem Papierkorb in ihre Bibliothek wiederherstellen.",
  "jobs.builtin.RecycleBinPurge.name": "Papierkorb leeren",
  "jobs.builtin.RecycleBinPurge.description":
    "Ausgewählte Dateien im Papierkorb endgültig löschen.",
  "jobs.builtin.AcquisitionSearch.name": "Beschaffungssuche",
  "jobs.builtin.AcquisitionSearch.description":
    "Interaktive Beschaffungssuche über die ausgewählten Gesucht-/Upgrade-Bereiche.",
  "jobs.builtin.ReleaseGrab.name": "Release holen",
  "jobs.builtin.ReleaseGrab.description":
    "Ein vom Betreiber gewähltes Release im Hintergrund an einen Download-Client übergeben.",
  "jobs.builtin.ApplicationUpgrade.name": "Anwendungsupgrade",
  "jobs.builtin.ApplicationUpgrade.description":
    "Ein signiertes Anwendungsupgrade herunterladen, prüfen und anwenden.",
  "jobs.builtin.LifecycleRuleEvaluation.name":
    "Auswertung der Lebenszyklusregeln",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Anfrage-Reservierungen planmäßig starten und ablaufen lassen. Jede Lebenszyklusregel wird nach ihrem eigenen Zeitplan ausgewertet; ein Lauf jetzt wertet jede aktivierte Regel aus und führt nie eine Aktion aus.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Signalsynchronisierung der Medienserver",
  "jobs.builtin.MediaServerSignalSync.description":
    "Den Wiedergabestatus verifizierter verknüpfter Konten auf aktivierten Medienserver-Verbindungen lesen und als normalisierte Wiedergabesignale speichern.",
  "jobs.builtin.ListSync.name": "Listensynchronisierung",
  "jobs.builtin.ListSync.description":
    "Fällige Listenabonnements lesen und ihre Titel dann gemäß den Einstellungen jeder Liste hinzufügen, anfragen oder erfassen.",
  "jobs.builtin.LocationOperation.name": "Ortsvorgang",
  "jobs.builtin.LocationOperation.description":
    "Titelinhalte und Katalogplatzierung zwischen Stammordnern oder Bibliotheken verschieben.",
  "jobs.builtin.ExternalRuleImport.name": "Import externer Regeln",
  "jobs.builtin.ExternalRuleImport.description":
    "Custom Formats aus Sonarr oder Radarr oder Regelgruppen aus Maintainerr als deaktivierte Regeln importieren.",
  "jobs.builtin.CustomJob.name": "Benutzerdefinierter Job",
  "jobs.builtin.CustomJob.description":
    "Ein benutzerdefiniertes Skript nach seinem eigenen Zeitplan ausführen.",
  "jobs.builtinText.Manual_only": "Nur manuell",
  "jobs.builtinText.Every_2_hours": "Alle 2 Stunden",
  "jobs.builtinText.Every_6_hours": "Alle 6 Stunden",
  "jobs.builtinText.Every_8_hours": "Alle 8 Stunden",
  "jobs.builtinText.Every_12_hours": "Alle 12 Stunden",
  "jobs.builtinText.Every_24_hours": "Alle 24 Stunden",
  "jobs.builtinText.Every_15_minutes": "Alle 15 Minuten",
  "jobs.builtinText.Every_hour": "Jede Stunde",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Täglich zur konfigurierten Ortszeit",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Dynamische Entdecken-Bewertung mit täglicher Absicherung",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Alle 30 Minuten, 02:00–06:00 Ortszeit des Hosts",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Während der RSS-Synchronisierung neu bewertet",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Vom Planer pro Indexer getaktet (Ziel: 15 Minuten)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Nach dem Intervall der Untertiteleinstellungen",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Ausstehende Bilder kodieren. „Jetzt ausführen“ übergeht das nächtliche Zeitfenster. Wartet auf ausstehende Bilder.",
  "providerConfig.Known_provider": "Bekannter Anbieter",
  "providerConfig.Base_URL": "Basis-URL",
  "providerConfig.API_Key": "API-Schlüssel",
  "providerConfig.API_key": "API-Schlüssel",
  "providerConfig.API_Path": "API-Pfad",
  "providerConfig.API_path": "API-Pfad",
  "providerConfig.Host": "Host",
  "providerConfig.Hostname": "Hostname",
  "providerConfig.Port": "Port",
  "providerConfig.Username": "Benutzername",
  "providerConfig.Password": "Passwort",
  "providerConfig.Category": "Kategorie",
  "providerConfig.Categories": "Kategorien",
  "providerConfig.Tags": "Tags",
  "providerConfig.Priority": "Priorität",
  "providerConfig.Default": "Standard",
  "providerConfig.Custom": "Benutzerdefiniert",
  "providerConfig.None": "Keine",
  "providerConfig.Timeout": "Zeitlimit",
  "providerConfig.Request_timeout": "Zeitlimit für Anfragen",
  "providerConfig.Use_SSL": "SSL verwenden",
  "providerConfig.Verify_SSL": "SSL prüfen",
  "providerConfig.Verify_SSL_certificate": "SSL-Zertifikat prüfen",
  "providerConfig.URL_Base": "URL-Basis",
  "providerConfig.URL_base": "URL-Basis",
  "providerConfig.URL_Path": "URL-Pfad",
  "providerConfig.Download_directory": "Download-Verzeichnis",
  "providerConfig.Completed_directory": "Verzeichnis für Abgeschlossenes",
  "providerConfig.Polling_interval": "Abfrageintervall",
  "providerConfig.Rate_limit": "Ratenlimit",
  "providerConfig.Search_limit": "Suchlimit",
  "providerConfig.Page_size": "Seitengröße",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "RSS aktivieren",
  "providerConfig.Enable_search": "Suche aktivieren",
  "providerConfig.Seed_ratio": "Seed-Verhältnis",
  "providerConfig.Seed_time": "Seed-Zeit",
  "providerConfig.Minimum_seeders": "Mindestanzahl Seeder",
  "providerConfig.about": "Über {{label}}",
  "providerConfig.browse": "{{label}} durchsuchen",
  "providerConfig.select": "{{label}} auswählen",
  "jobs.artworkWindow":
    "Täglich {{start}}–{{end}} Ortszeit des Hosts; auf dem Host jetzt {{clock}}",
  "uiAttr.Replace_download": "Download ersetzen",
  "uiAttr.Keep_current": "Aktuellen behalten",
  "uiAttr.Revoke_key": "Schlüssel widerrufen",
  "uiAttr.Cancel": "Abbrechen",
  "uiAttr.All": "Alle",
  "uiAttr.Global": "Global",
  "uiAttr.Apply_update": "Update anwenden",
  "uiAttr.Uninstall": "Deinstallieren",
  "uiAttr.Back": "Zurück",
  "permissions.MANAGE_USERS": "Benutzer verwalten",
  "permissions.MANAGE_PERMISSIONS": "Berechtigungen verwalten",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Systemeinstellungen verwalten",
  "permissions.MANAGE_CATALOG_SETTINGS": "Katalogeinstellungen verwalten",
  "permissions.MANAGE_LISTS": "Listen verwalten",
  "permissions.VIEW": "Ansehen",
  "permissions.MANAGE_TITLES": "Titel verwalten",
  "permissions.RESOLVE_IMPORTS": "Importe auflösen",
  "permissions.MANAGE_LIBRARY": "Bibliothek verwalten",
  "permissions.REQUEST": "Anfragen",
  "permissions.AUTO_APPROVE_REQUESTS": "Anfragen automatisch genehmigen",
  "permissions.MANAGE_SUBTITLES": "Untertitel verwalten",
  "permissions.selectAll": "Alle auswählen",
  "permissions.unselectAll": "Alle abwählen",
  "permissions.facet.MOVIE": "Film",
  "permissions.facet.SERIES": "Serie",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "Widerrufen",
  "apiKeys.ui.Expired": "Abgelaufen",
  "apiKeys.ui.Policy_disabled": "Durch Richtlinie deaktiviert",
  "apiKeys.ui.Active": "Aktiv",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "Gib einen Namen für diesen API-Schlüssel ein.",
  "apiKeys.ui.API_key_copied": "API-Schlüssel kopiert",
  "apiKeys.ui.Copy_API_key": "API-Schlüssel kopieren",
  "apiKeys.ui.30_days": "30 Tage",
  "apiKeys.ui.90_days": "90 Tage",
  "apiKeys.ui.1_year": "1 Jahr",
  "apiKeys.ui.Never": "Nie",
  "apiKeys.ui.Creating": "Wird erstellt …",
  "apiKeys.ui.Create_API_key": "API-Schlüssel erstellen",
  "apiKeys.ui.Revoking": "Wird widerrufen …",
  "apiKeys.ui.Revoke": "Widerrufen",
  "jobs.artworkWait.nightly":
    "Ausstehende Bilder kodieren. „Jetzt ausführen“ übergeht das nächtliche Zeitfenster. Wartet auf das nächtliche Zeitfenster.",
  "jobs.artworkWait.scan":
    "Ausstehende Bilder kodieren. „Jetzt ausführen“ übergeht das nächtliche Zeitfenster. Wartet auf Bibliotheksscans.",
  "auth.mfaVerify": "Bestätigen",
  "auth.mfaVerifying": "Wird bestätigt",
  "oauth.authorizeClient": "{{name}} autorisieren",
  "oauth.authorizeIntegration": "Integration autorisieren",
  "oauth.ui.ready": "bereit",
  "oauth.ui.exactCallback": "Exakter Callback: {{url}}",
  "oauth.ui.editApplication": "{{name}} bearbeiten",
  "apiKeys.ui.Action": "Aktion",
  "apiKeys.ui.Managed": "Verwaltet",
  "apiKeys.ui.Actor": "Akteur",
  "apiKeys.ui.Created": "Erstellt",
  "apiKeys.ui.Last_used": "Zuletzt verwendet",
  "apiKeys.ui.revokeDescription":
    "„{{label}}“ funktioniert sofort nicht mehr. Dies kann nicht rückgängig gemacht werden.",
  "routeError.serverStatusText":
    "Der Server hat einen Fehler zurückgegeben ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Technische Details",
  "routeError.retry": "Erneut versuchen",
  "mediaFile.bitDepthValue": "{{depth}} Bit",
  "setup.sourceImportProgress": "Quellen werden importiert",
  "setup.sourceImportInvalidRequest":
    "Eine ausgewählte Quelle ist nicht verfügbar. Aktualisieren Sie die Quellensuche und wählen Sie sie erneut aus.",
  "setup.sourceImportSelectionChanged":
    "Übermittelte Quellenauswahlen sind festgelegt. Wiederholen Sie fehlgeschlagene Quellen in der Zusammenfassung.",
  "setup.sourceImportNotOwned":
    "Dieser Quellenimport ist für Ihr Konto nicht verfügbar.",
  "setup.sourceImportQueueFull":
    "Die Kapazität für Quellenimporte ist ausgeschöpft. Versuchen Sie es erneut, wenn ein anderer Import abgeschlossen ist.",
  "setup.sourceImportActive": "Dieser Quellenimport läuft noch.",
  "setup.sourceImportNotRetryable":
    "Nur fehlgeschlagene oder unterbrochene Quellen können wiederholt oder übersprungen werden.",
  "setup.sourceImportUnresolved":
    "Wiederholen oder überspringen Sie offene Quellen ausdrücklich, bevor Sie die Einrichtung abschließen.",
  "setup.sourceImportCredentialRequired":
    "Geben Sie die Zugangsdaten der Quelle ein, bevor Sie fortfahren.",
  "setup.sourceImportConfigConflict":
    "Die reservierte Konfiguration hat sich geändert. Prüfen Sie die Quelle vor dem Wiederholen.",
  "setup.sourceImportSourceNotReady":
    "Warten Sie, bis die Quellensuche abgeschlossen ist, bevor Sie fortfahren.",
  "setup.sourceImportResume": "Erneut mit dem Fortschritt verbinden",
  "setup.sourceImportLoading": "Fortschritt des Quellenimports wird geladen",
  "setup.sourceImportCredential": "Korrigierte Zugangsdaten für {{name}}",
  "setup.sourceImportRetry": "Fehlgeschlagene Quellen wiederholen",
  "setup.sourceImportSkip": "Diese Quelle überspringen",
  "setup.sourceImportItemFailed":
    "Prüfen Sie Verbindung und Zugangsdaten und wiederholen oder überspringen Sie dann.",
  "setup.sourceImportState.queued": "In Warteschlange",
  "setup.sourceImportState.installing": "Anbieter wird installiert",
  "setup.sourceImportState.checking": "Verbindung wird geprüft",
  "setup.sourceImportState.saving": "Konfiguration wird gespeichert",
  "setup.sourceImportState.succeeded": "Importiert",
  "setup.sourceImportState.failed": "Fehlgeschlagen",
  "setup.sourceImportState.interrupted": "Unterbrochen",
  "setup.sourceImportState.skipped": "Übersprungen",
  "setup.fetchingMonitoredStatus": "Überwachungsstatus wird abgerufen…",
  "setup.fetchingMonitoredStatusDetail":
    "Der Überwachungsstatus jedes Titels wird im Hintergrund aus deinen Instanzen geladen.",
  "setup.monitoredStatusSynced": "Überwachungsstatus synchronisiert",
  "setup.monitoredStatusSyncedDetail":
    "Der Überwachungsstatus jedes Titels wurde aus deinen Instanzen geladen.",
  "setup.importGateHint":
    "Der Import kann erst abgeschlossen werden, wenn die Synchronisierung des Überwachungsstatus fertig ist.",
  "setup.importGateDoneHint":
    "Fertig — du kannst den Import jetzt abschließen.",
  "setup.titlesFetched": "{{fetched}} / {{total}} Titel",
  "setup.importWarmupFailedTitle":
    "Synchronisierung des Überwachungsstatus fehlgeschlagen",
  "setup.importWarmupFailedDetail":
    "Scryer konnte den Überwachungsstatus nicht vollständig aus deinen Instanzen laden. Prüfe die Verbindungen und versuche es erneut.",
  "setup.importWarmupRetrying": "Synchronisierung wird neu gestartet…",
  "setup.importWarmupSessionExpiredTitle": "Importvorbereitung abgelaufen",
  "setup.importWarmupSessionExpired":
    "Deine Importvorbereitung ist nicht mehr verfügbar — Scryer wurde möglicherweise neu gestartet oder war zu lange inaktiv. Verbinde dich erneut mit deinen Instanzen, um einen neuen Import zu starten.",
  "setup.importReconnect": "Erneut verbinden",
  "setup.applyingImport": "Import wird angewendet…",
  "setup.applyingImportDetail":
    "Der importierte Überwachungsstatus wird in deine Bibliotheken geschrieben. Das läuft weiter, wenn du die Seite verlässt.",
  "setup.importApplied": "Import angewendet",
  "setup.importAppliedDetail":
    "Der Überwachungsstatus jedes importierten Titels wurde in deine Bibliotheken geschrieben.",
  "setup.importFinalizeFailedTitle": "Abschluss des Imports fehlgeschlagen",
  "setup.importFileEvidence":
    "{{source}} lieferte Release-Details für {{direct}} Dateien direkt und für {{history}} weitere über den Download-Verlauf.",
  "setup.importFileEvidencePartial":
    "Einige Dateidetails oder der Download-Verlauf konnten nicht gelesen werden. Der Scan verwendet die verfügbaren Release-Details.",
  "settings.libraryScanArrEvidence":
    "Release-Details stammen bei {{direct}} Dateien aus Arr-Dateien und bei {{history}} weiteren aus verknüpftem Verlauf. Übersprungene Konflikte: {{conflicts}}.",
  "setup.titlesApplied": "{{applied}} / {{total}} Titel",
  "setup.importUnmappedRootsNotice":
    "Einige erkannte Quellordner brauchen noch eine Bibliothek. Geh zurück zum Schritt „Bibliotheken“, um sie vor dem Abschluss zuzuordnen.",
  "qualityProfile.decisionOrder": "Entscheidungsreihenfolge",
  "qualityProfile.decisionOrderInfo":
    "Wenn zwei Releases dieses Profil erfüllen, prüft Scryer diese Schritte von oben nach unten. Der erste Schritt, der sie unterscheidet, entscheidet. Der Score entscheidet immer zuletzt.",
  "qualityProfile.decisionGateQualityTier": "Qualitätsstufe",
  "qualityProfile.decisionGateQualityTierDescription":
    "Das Release in der Stufe, die in der Qualitätspräferenz dieses Profils höher steht, gewinnt.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "Innerhalb derselben Stufe und Release-Gruppe gewinnt ein neueres PROPER oder REPACK.",
  "qualityProfile.decisionGatePreferredLanguage": "Bevorzugte Sprache",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "Das Release, dessen Audiospur in den bevorzugten Audiosprachen der Bibliothek höher steht, gewinnt.",
  "qualityProfile.decisionGateOptionalLanguages": "Optionale Sprachen",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "Das Release mit mehr optionalen Audiosprachen der Bibliothek gewinnt.",
  "qualityProfile.decisionGateUnknown": "Unbekannter Schritt ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Diese Version der Web-App kennt diesen Schritt nicht. Er bleibt an seiner Stelle.",
  "qualityProfile.decisionGateScore": "Score",
  "qualityProfile.decisionGateScoreDescription":
    "Der höhere Score gewinnt. Der Score ist immer der letzte Schritt.",
  "qualityProfile.decisionScoreLocked": "Immer zuletzt",
  "qualityProfile.decisionStepRemove":
    "{{value}} aus der Entscheidungsreihenfolge entfernen",
  "qualityProfile.decisionStepAdd":
    "{{value}} zur Entscheidungsreihenfolge hinzufügen",
  "qualityProfile.decisionAvailableSteps": "Nicht verwendete Schritte",
  "qualityProfile.decisionAllStepsInUse": "Alle Schritte werden verwendet.",
  "qualityProfile.decisionWarningTierAbsent":
    "Ohne den Schritt Qualitätsstufe kann ein Release einer niedrigeren Stufe eine Datei einer höheren Stufe ersetzen, und die Cutoff-Stufe gilt nicht. Nur der Cutoff-Score beendet die Suche nach Upgrades; ohne Cutoff-Score ist das Profil zufrieden, sobald eine Datei vorhanden ist.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Ein Sprachschritt steht vor der Qualitätsstufe, daher kann ein Release einer niedrigeren Stufe in einer bevorzugten Sprache eine Datei einer höheren Stufe ersetzen.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Ohne den Schritt PROPER/REPACK werden PROPER- und REPACK-Releases nicht automatisch bevorzugt. Bewertungsregeln können sie weiterhin belohnen.",
  "qualityProfile.decisionNoteLanguageGates":
    "Sprachschritte wirken nur, wenn in der Bibliothek bevorzugte oder optionale Audiosprachen festgelegt sind.",
  "qualityProfile.cutoffTierNotApplicable":
    "Nicht anwendbar ohne den Schritt Qualitätsstufe in der Entscheidungsreihenfolge.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Jeder Schritt darf in der Entscheidungsreihenfolge eines Qualitätsprofils nur einmal vorkommen.",
  "qualityProfile.qualityPreferenceHelp":
    "Höchste Präferenz zuerst. Releases werden im Schritt Qualitätsstufe der Entscheidungsreihenfolge nach dieser Reihenfolge verglichen. Neue Stufen werden mit der niedrigsten Präferenz hinzugefügt.",
  "qualityProfile.moveQualityTierUp": "{{value}} nach oben verschieben",
  "qualityProfile.moveQualityTierDown": "{{value}} nach unten verschieben",
  "qualityProfile.dragQualityTier": "Ziehen, um {{value}} neu anzuordnen",
  "qualityProfile.decidedBy": "Entschieden durch: {{step}}",
  "qualityProfile.cutoffScore": "Cutoff-Score",
  "qualityProfile.cutoffScoreInfo":
    "Sobald die Datei auf der Festplatte diesen Score erreicht, sucht das Profil nicht mehr nach Upgrades. Leer lassen für keinen Cutoff-Score.",
  "qualityProfile.cutoffScorePlaceholder": "Kein Cutoff-Score",
  "qualityProfile.decisionStepDrag": "Ziehen, um {{value}} neu anzuordnen",
  "qualityProfile.decisionStepMoveUp": "{{value}} nach oben verschieben",
  "qualityProfile.decisionStepMoveDown": "{{value}} nach unten verschieben",
  "ruleOutput.lifecycle.add_tags": "Tags hinzufügen",
  "ruleOutput.lifecycle.remove_tags": "Tags entfernen",
  "ruleOutput.lifecycle.set_quality_profile": "Qualitätsprofil ändern",
  "ruleOutput.lifecycle.monitor": "Überwachen",
  "ruleOutput.lifecycle.search": "Suchen",
  "ruleOutput.lifecycle.fetch_subtitles": "Untertitel abrufen",
  "ruleOutput.lifecycle.move_to_library": "In Bibliothek verschieben",
  "ruleOutput.lifecycle.move_to_root": "In Stammordner verschieben",
  "ruleOutput.lifecycle.unmonitor": "Nicht mehr überwachen",
  "ruleOutput.lifecycle.delete_files": "Dateien löschen",
  "ruleOutput.lifecycle.delete_title": "Titel und Dateien löschen",
  "ruleOutput.lifecycle.notify": "Benachrichtigen",
  "ruleOutput.lifecycle.monitor_season": "Staffel überwachen",
  "ruleOutput.lifecycle.fetch_season_subtitles":
    "Untertitel der Staffel abrufen",
  "ruleOutput.lifecycle.unmonitor_season": "Staffel nicht mehr überwachen",
  "ruleOutput.lifecycle.delete_season_files": "Dateien der Staffel löschen",
  "ruleOutput.lifecycle.notify_season": "Über Staffel benachrichtigen",
  "ruleOutput.lifecycle.monitor_episode": "Folge überwachen",
  "ruleOutput.lifecycle.fetch_episode_subtitles":
    "Untertitel der Folge abrufen",
  "ruleOutput.lifecycle.unmonitor_episode": "Folge nicht mehr überwachen",
  "ruleOutput.lifecycle.delete_episode_files": "Dateien der Folge löschen",
  "ruleOutput.lifecycle.notify_episode": "Über Folge benachrichtigen",
  "ruleSubject.lifecycle.title": "Titel",
  "ruleSubject.lifecycle.season": "Staffel",
  "ruleSubject.lifecycle.episode": "Folge",
  "ruleOutput.lifecycle.notify.placeholder": "Benachrichtigungstext",
  "ruleOutput.request.approve": "Genehmigen",
  "ruleOutput.request.deny": "Ablehnen",
  "ruleOutput.request.manual": "Zur Prüfung zurückhalten",
  "ruleOutput.request.set_quality_profile": "Qualitätsprofil",
  "ruleOutput.request.set_lease_days": "Reservierung",
  "ruleOutput.request.set_lease_days.placeholder":
    "Tage, oder 0 für dauerhaftes Behalten",
  "ruleOutput.request.set_monitor": "Überwachung",
  "ruleOutput.request.set_monitor_seasons": "Überwachte Staffeln",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Staffelnummern, durch Kommas getrennt",
  "ruleOutput.request.set_required_audio_languages":
    "Erforderliche Audiosprachen",
  "ruleOutput.request.set_preferred_audio_languages":
    "Bevorzugte Audiosprachen",
  "ruleOutput.request.disable_quality_profiles": "Qualitätsprofile ausschalten",
  "ruleOutput.request.add_tags": "Tags hinzufügen",
  "ruleOutput.request.notify": "Benachrichtigen",
  "ruleOutput.request.mark_bad": "Datei als fehlerhaft markieren",
  "ruleOutput.request.reject_report": "Meldung ablehnen",
  "ruleOutput.request.notify.placeholder": "Benachrichtigungstext",
  "ruleOutput.request.reasons": "Grundcodes",
  "ruleOutput.request.reasons.placeholder": "Ein Grundcode pro Zeile",
  "settings.proxyReachThrough": "Erreichen über",
  "settings.proxyReachThroughHelp":
    "Scryer sendet seine Anfragen an diesen Solver über den gewählten Transport-Proxy oder Tunnel. Direkt erreicht den Solver aus Scryers eigenem Netzwerk.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "Ein Challenge-Solver kann nicht über einen anderen Challenge-Solver erreicht werden.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "Ein Challenge-Solver kann nicht über sich selbst erreicht werden.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "Der Proxy oder Tunnel, über den der Solver erreicht werden soll, wurde nicht gefunden.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "Der Proxy oder Tunnel, über den der Solver erreicht werden soll, ist deaktiviert.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Nur ein Challenge-Solver kann über einen anderen Proxy erreicht werden.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Ein oder mehrere Challenge-Solver werden über diesen Proxy erreicht. Ändere sie zuerst.",
  "tours.onboarding.welcome.title": "Willkommen bei Scryer",
  "tours.onboarding.welcome.body":
    "Scryer findet, lädt und ordnet deine Filme, Serien und Anime. Hier ein kurzer Rundgang; du kannst ihn jederzeit überspringen.",
  "tours.onboarding.search.title": "Alles durchsuchen",
  "tours.onboarding.search.body":
    "Finde einen Titel, eine Einstellung oder eine Aktion von überall aus. Mit ⌘K oder Strg+K öffnest du die Suche per Tastatur.",
  "tours.onboarding.libraries.title": "Deine Bibliotheken",
  "tours.onboarding.libraries.body":
    "Filme, Serien und Anime haben je eine Bibliothek: was du hast, was fehlt und was unterwegs ist.",
  "tours.onboarding.discover.title": "Entdecken und anfragen",
  "tours.onboarding.discover.body":
    "Stöbere in Vorschlägen auf Basis deiner Bibliotheken, frage einen Titel an und verfolge jede Anfrage unter Anfragen.",
  "tours.onboarding.lists.title": "Listen",
  "tours.onboarding.lists.body":
    "Folge Listen von Anbietern wie Trakt oder deiner Plex-Watchlist. Scryer hält sie synchron und fügt ihre Titel für dich hinzu oder fragt sie an.",
  "tours.onboarding.activity.title": "Aktivität",
  "tours.onboarding.activity.body":
    "Downloads und Importe in Echtzeit, und alles, was eine Entscheidung von dir braucht.",
  "tours.onboarding.indexers.title": "Indexer und Download-Clients",
  "tours.onboarding.indexers.body":
    "Scryer braucht mindestens einen Indexer, um Releases zu finden, und einen Download-Client, um sie zu laden. Die Download-Clients stehen direkt darunter.",
  "tours.onboarding.indexers.action": "Indexer hinzufügen",
  "tours.onboarding.qualityProfiles.title": "Qualitätsprofile",
  "tours.onboarding.qualityProfiles.body":
    "Ein Qualitätsprofil legt fest, welche Qualitäten ein Titel haben darf und wann Scryer weiter nach einem besseren Release sucht.",
  "tours.onboarding.rules.title": "Regeln",
  "tours.onboarding.rules.body":
    "Regeln bewerten Releases, damit Scryer die bevorzugt, die du willst, und die übergeht, die du nicht willst.",
  "tours.onboarding.mediaServers.title": "Medienserver",
  "tours.onboarding.mediaServers.body":
    "Verbinde Jellyfin / Silo, Plex oder Emby, damit Scryer weiß, was du gesehen hast. Damit sich dein Server nach jedem Import von Scryer aktualisiert, installiere zusätzlich das Plugin dieses Servers unter Plugins.",
  "tours.onboarding.notifications.title": "Benachrichtigungen",
  "tours.onboarding.notifications.body":
    "Erfahre von Grabs, Importen und allem, was Aufmerksamkeit braucht, dort, wo du es möchtest. Dienste fügst du über diese Plugin-Leiste hinzu. Auch Jellyfin / Silo, Plex und Emby sind hier: Dein Server aktualisiert sich nach einem Import erst, wenn sein Plugin aus dieser Leiste installiert ist, selbst wenn er unter Medienserver schon verbunden ist.",
  "tours.onboarding.plugins.title": "Plugins",
  "tours.onboarding.plugins.body":
    "Plugins fügen Indexer, Download-Clients und Benachrichtigungsdienste hinzu. Hier installierst und aktualisierst du sie.",
  "tours.stepOf": "Schritt {{current}} von {{total}}",
  "tours.skip": "Tour überspringen",
  "tours.back": "Zurück",
  "tours.next": "Weiter",
  "tours.done": "Fertig",
  "tours.saveFailed":
    "Der Fortschritt der Tour konnte nicht gespeichert werden, daher erscheint sie möglicherweise erneut.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "Der andere Titel wird gerade anderweitig geändert. Versuche es erneut, wenn das abgeschlossen ist.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Es ließ sich nicht feststellen, ob beide Namen dieselbe Datei sind, daher wurde nichts geändert.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "Du hast keine Berechtigung, den anderen Titel zu ändern.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "Der andere Titel oder seine Datei existiert nicht mehr.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Die gemeinsame Filmdatei konnte wegen eines unerwarteten Fehlers nicht verarbeitet werden.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Dadurch würde eine für den Titel als fehlerhaft markierte Datei ersetzt, daher wartet dies auf Prüfung.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Diese Meldung ist für die ausgewählte Aktion nicht zulässig.",
  "error.reason.MEDIA_RECYCLE_FAILED":
    "Die Datei konnte nicht gelöscht werden.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "Die Details sind zu lang. Verwende höchstens 4096 Zeichen.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Beschreibe das Problem, wenn der Grund „Etwas anderes“ ist.",
  "error.reason.MEDIA_REASON_UNKNOWN": "Dieser Meldegrund ist unbekannt.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Diese Datei hat weitere Hardlinks, daher würde Löschen keinen Speicher freigeben. Markiere sie stattdessen als fehlerhaft.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Diese Datei ist per Hardlink mit ihrer Download-Kopie verbunden. Lösche beide Namen oder brich ab.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Das Löschen einer gemeldeten Datei wird auf dieser Plattform nicht unterstützt. Markiere sie stattdessen als fehlerhaft.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Dieses Element ist eine für seinen Titel als fehlerhaft markierte Datei. Bestätige, um sie wiederherzustellen und die Markierung aufzuheben.",
  "settings.posterOverlays.pushItemSeasons": "Staffelposter:",
  "settings.posterOverlays.pushItemEpisodes": "Episodenbilder:",
  "settings.posterOverlays.pushItemBadged": "{{count}} mit Countdown",
  "settings.posterOverlays.pushItemUnsupported":
    "{{count}} vom Server nicht unterstützt",
  "settings.posterOverlays.pushItemSkipped": "{{count}} übersprungen",
  "settings.posterOverlays.showDeletionDates":
    "Löschtermine aus dem Lebenszyklus anzeigen",
  "settings.posterOverlays.showDeletionDatesHelp":
    "Titel, Staffeln und Episoden, die eine Lebenszyklus-Regel bald löscht, zeigen auf Medienservern mit aktivierter Poster-Übertragung und in Scryer ein Abzeichen „noch N Tage“. Die Overlays der Bibliothek müssen dafür nicht aktiviert sein.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Die Silo-API-Adresse muss eine HTTP- oder HTTPS-URL ohne Zugangsdaten, Query oder Fragment sein.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Die Silo-API-Adresse hat nicht als Silo geantwortet.",
  "settings.mediaServerSiloApiUrl": "Silo-API-Adresse",
  "settings.mediaServerSiloApiUrlHelp":
    "Für eine Jellyfin-Verbindung, die über Silo bereitgestellt wird: die eigene API-Adresse von Silo, die Scryer für das nutzt, was die Jellyfin-API nicht kann, etwa das Hochladen von Poster-Overlays. Für Jellyfin leer lassen.",
  "settings.mediaServerSiloDetected": "Silo erkannt",
  "settings.posterOverlays.title": "Poster-Overlays",
  "settings.posterOverlays.navTemplates": "Bibliotheksvorlagen",
  "settings.posterOverlays.navCollections": "Listen & Sammlungen",
  "settings.posterOverlays.navSync": "Synchronisierung",
  "settings.posterOverlays.collectionsDescription":
    "Poster für die Listen, die in Plex als Sammlungen angezeigt werden. Welche Listen zu Sammlungen werden und in welcher Reihenfolge, legst du auf der Seite Listen fest.",
  "settings.posterOverlays.description":
    "Qualitätsabzeichen (Auflösung, HDR, Audio, Edition), die aus den eigenen Mediendateien jedes Titels auf die Poster gezeichnet werden. Die Originale bleiben erhalten, und Poster werden nach Importen und Upgrades automatisch neu erstellt.",
  "settings.posterOverlays.loadError":
    "Die Einstellungen für Poster-Overlays konnten nicht geladen werden.",
  "settings.posterOverlays.saveError":
    "Die Änderung konnte nicht gespeichert werden.",
  "settings.posterOverlays.revertError":
    "Die Poster konnten nicht zurückgesetzt werden.",
  "settings.posterOverlays.validateError":
    "Die Vorlage konnte nicht geprüft werden.",
  "settings.posterOverlays.statusTitle": "Status",
  "settings.posterOverlays.counts":
    "{{rendered}} von {{total}} Postern in aktivierten Bibliotheken tragen Overlays.",
  "settings.posterOverlays.failedCount":
    "{{count}} konnten nicht gezeichnet werden.",
  "settings.posterOverlays.noArtworkCount":
    "{{count}} haben noch kein Posterbild, auf das gezeichnet werden kann; sie werden gezeichnet, sobald die Metadaten ein Poster liefern.",
  "settings.posterOverlays.rebuild": "Jetzt neu erstellen",
  "settings.posterOverlays.rebuildQueued":
    "Neuaufbau der Overlays gestartet. Unveränderte Poster werden übersprungen.",
  "settings.posterOverlays.passRunning":
    "Neuaufbau: {{processed}} von {{total}} Titeln geprüft, {{rendered}} neu gezeichnet.",
  "settings.posterOverlays.passQueued": "Neuaufbau in der Warteschlange.",
  "settings.posterOverlays.pushTitle": "Medienserver",
  "settings.posterOverlays.pushHelp":
    "Lädt jedes Poster mit Overlay zu dem Eintrag hoch, dem sein Titel auf dem Server zugeordnet ist. Plex-Poster werden gesperrt, und während der geplanten Wartungszeiten von Plex bleibt Plex unberührt. Eine als Silo erkannte Jellyfin-Verbindung wird über die eigene API von Silo beliefert. Ein Poster, das du danach auf dem Server änderst, bleibt unberührt. Wird ein Server ausgeschaltet, erhält er jedes Poster ohne Overlay zurück.",
  "settings.posterOverlays.pushFor": "Poster an {{server}} übertragen",
  "settings.posterOverlays.pushOn": "Poster werden an {{server}} übertragen.",
  "settings.posterOverlays.pushOff":
    "Die Poster ohne Overlay werden in {{server}} wiederhergestellt.",
  "settings.posterOverlays.pushCounts": "{{count}} aktuell",
  "settings.posterOverlays.pushChangedCount":
    "{{count}} dort geändert und unberührt gelassen",
  "settings.posterOverlays.pushFailedCount": "{{count}} fehlgeschlagen",
  "settings.posterOverlays.pushUnavailable":
    "Nicht erreichbar: Die Verbindung ist ausgeschaltet oder hat keine Zugangsdaten.",
  "settings.posterOverlays.pushSilo": "Silo",
  "settings.posterOverlays.pushNoServers":
    "Noch keine Medienserver-Verbindungen. Füge eine unter Medienserver hinzu.",
  "settings.posterOverlays.pushLoadError":
    "Die Medienserver konnten nicht geladen werden.",
  "settings.posterOverlays.refusal.unavailable":
    "Poster-Overlays sind auf diesem Server nicht verfügbar.",
  "settings.posterOverlays.refusal.reconcileIntervalTooShort":
    "Zwischen zwei vollständigen Prüfungen müssen mindestens 15 Minuten liegen.",
  "settings.posterOverlays.refusal.templateNameEmpty":
    "Gib der Vorlage einen Namen.",
  "settings.posterOverlays.refusal.previewFacetUnknown":
    "Vorschauposter stammen aus Film-, Serien- oder Anime-Bibliotheken.",
  "settings.posterOverlays.refusal.pushProviderUnsupported":
    "An diese Art von Server können keine Poster übertragen werden.",
  "settings.posterOverlays.refusal.pushFormatUnsupported":
    "Der Server nimmt keine Poster in diesem Bildformat an.",
  "settings.posterOverlays.refusal.pushImageTooLarge":
    "Das Poster war auch nach dem Verkleinern zu groß zum Übertragen.",
  "settings.posterOverlays.refusal.plexCollectionsUnavailable":
    "Plex-Sammlungen sind auf diesem Server nicht verfügbar.",
  "settings.posterOverlays.refusal.collectionListNotPublic":
    "Nur öffentliche Listen können in Plex als Sammlungen angezeigt werden.",
  "settings.posterOverlays.refusal.collectionNotShown":
    "Zeige diese Liste zuerst in Plex als Sammlung an.",
  "settings.posterOverlays.refusal.collectionProviderNotShown":
    "Keine Liste dieses Anbieters wird in Plex angezeigt.",
  "settings.posterOverlays.refusal.collectionColourInvalid":
    "Gib eine Farbe im Format #rrggbb an.",
  "settings.posterOverlays.refusal.collectionTextTooLong":
    "Die Bezeichnung darf höchstens 60 Zeichen lang sein.",
  "settings.posterOverlays.refusal.collectionLogoTooLarge":
    "Das Logo darf höchstens 2 MB groß sein.",
  "settings.posterOverlays.refusal.collectionLogoUnsupported":
    "Logos können PNG-, JPEG- oder WebP-Bilder sein.",
  "settings.posterOverlays.refusal.collectionLogoSourceUnknown":
    "Das Logo muss vom Anbieter oder aus einem Upload stammen oder weggelassen werden.",
  "settings.posterOverlays.revertAll": "Alle auf Originale zurücksetzen",
  "settings.posterOverlays.revertConfirmTitle": "Alle Poster zurücksetzen?",
  "settings.posterOverlays.revertConfirm":
    "Overlays werden in allen Bibliotheken ausgeschaltet, und jedes Poster wird wieder aus seinem Original geliefert. Gezeichnete Overlays werden entfernt; die Originale bleiben erhalten.",
  "settings.posterOverlays.reverted":
    "{{count}} Poster auf ihre Originale zurückgesetzt.",
  "settings.posterOverlays.librariesTitle": "Bibliotheken",
  "settings.posterOverlays.library": "Bibliothek",
  "settings.posterOverlays.template": "Vorlage",
  "settings.posterOverlays.enabled": "Aktiviert",
  "settings.posterOverlays.enableFor": "Poster-Overlays für {{library}}",
  "settings.posterOverlays.builtinTemplate": "Integriert",
  "settings.posterOverlays.countdownTitle": "Lösch-Countdown",
  "settings.posterOverlays.countdownTemplate": "Countdown-Vorlage",
  "settings.posterOverlays.countdownTemplateHelp": "Zeichnet das Abzeichen, das zeigt, wann ein Titel entfernt wird, auf Poster in Scryer und auf Medienservern. Episodenkarten behalten das integrierte einzeilige Abzeichen.",
  "settings.posterOverlays.countdownStyle.cornerRibbon": "Eckband oben rechts",
  "settings.posterOverlays.countdownStyle.cornerRibbonLeft": "Eckband oben links",
  "settings.posterOverlays.countdownStyle.flag": "Fahne",
  "settings.posterOverlays.countdownStyle.bookmark": "Lesezeichen",
  "settings.posterOverlays.countdownStyle.badge": "Plakette",
  "settings.posterOverlays.newCountdownTemplate": "Neue Countdown-Vorlage",
  "settings.posterOverlays.refusal.countdownTemplateUnknown": "Diese Countdown-Vorlage gibt es nicht mehr. Wähle eine andere.",
  "settings.posterOverlays.renderingTitle": "Darstellung",
  "settings.posterOverlays.reconcileHours": "Sicherheitsprüfung (Stunden)",
  "settings.posterOverlays.reconcileHelp":
    "Wie oft jedes Poster auf verpasste Änderungen und neue Bilder geprüft wird. Die Prüfung läuft nur nachts, zwischen 3 und 9 Uhr.",
  "settings.posterOverlays.settingsSaved": "Overlay-Einstellungen gespeichert.",
  "settings.posterOverlays.settingsInvalid":
    "Gib für beide Einstellungen eine Zahl ein.",
  "settings.posterOverlays.templatesTitle": "Vorlagen",
  "settings.posterOverlays.newTemplate": "Neue Vorlage",
  "settings.posterOverlays.noTemplates":
    "Keine eigenen Vorlagen. Bibliotheken verwenden die integrierte Vorlage.",
  "settings.posterOverlays.templateName": "Name",
  "settings.posterOverlays.templateNameRequired":
    "Gib der Vorlage einen Namen.",
  "settings.posterOverlays.templateSvg": "SVG",
  "settings.posterOverlays.templateHelp":
    "Vorlagenformat Version {{version}}. Felder: {{fields}}.",
  "settings.posterOverlays.validate": "Vorlage prüfen",
  "settings.posterOverlays.addBadge": "Abzeichen hinzufügen",
  "settings.posterOverlays.badges": "Abzeichen",
  "settings.posterOverlays.noBadges":
    "Noch keine Abzeichen. Füge oben eines hinzu.",
  "settings.posterOverlays.removeBadge": "Abzeichen entfernen",
  "settings.posterOverlays.badgeKindResolution": "Auflösung",
  "settings.posterOverlays.badgeKindHdr": "HDR",
  "settings.posterOverlays.badgeKindAudio": "Ton",
  "settings.posterOverlays.badgeKindEdition": "Edition",
  "settings.posterOverlays.badgeKindStatus": "Serienstatus",
  "settings.posterOverlays.badgeKindRatings": "Bewertungen",
  "settings.posterOverlays.ratingSources": "Quellen",
  "settings.posterOverlays.ratingSourcesNone": "Quellen auswählen",
  "settings.posterOverlays.ratingsHelp":
    "Jede Quelle erhält eine Kachel mit ihrem Logo und ihrer Wertung. Kacheln für Quellen, von denen ein Titel keine Wertung hat, entfallen, und die übrigen rücken zusammen. Die Vorschau zeigt die Wertungen des Vorschautitels.",
  "settings.posterOverlays.ratingLayout": "Logo",
  "settings.posterOverlays.ratingLayoutAbove": "Über der Wertung",
  "settings.posterOverlays.ratingLayoutBeside": "Neben der Wertung",
  "settings.posterOverlays.stackDirection": "Stapeln",
  "settings.posterOverlays.stackDown": "Nach unten",
  "settings.posterOverlays.stackUp": "Nach oben",
  "settings.posterOverlays.stackRight": "Nach rechts",
  "settings.posterOverlays.stackLeft": "Nach links",
  "settings.posterOverlays.stackGap": "Abstand",
  "settings.posterOverlays.textFit": "Textanpassung",
  "settings.posterOverlays.textFitOff": "Feste Größe",
  "settings.posterOverlays.textFitShrink": "Verkleinern, bis es passt",
  "settings.posterOverlays.textFitWrap": "Umbrechen, bis zu {{lines}} Zeilen",
  "settings.posterOverlays.formatLogos": "Formatlogos anzeigen",
  "settings.posterOverlays.formatLogosHelp":
    "Zeichnet Dolby Vision, HDR10+, HDR, Dolby Atmos, TrueHD, Digital Plus, DTS-HD und IMAX als ihre Logos, in Textgröße. Andere Werte bleiben Text.",
  "settings.posterOverlays.badgeKindCodec": "Videocodec",
  "settings.posterOverlays.badgeKindSource": "Quelle",
  "settings.posterOverlays.badgeKindCountdown": "Countdown bis zur Löschung",
  "settings.posterOverlays.countdownToday": "Wird heute entfernt",
  "settings.posterOverlays.countdownTomorrow": "Wird morgen entfernt",
  "settings.posterOverlays.countdownInDays": "Wird in {{count}} Tagen entfernt",
  "settings.posterOverlays.previewOn": "Vorschau auf einem Poster aus",
  "settings.posterOverlays.previewOnMovies": "Filme",
  "settings.posterOverlays.previewOnSeries": "Serien",
  "settings.posterOverlays.previewOnAnime": "Anime",
  "settings.posterOverlays.previewShuffle": "Zufällig",
  "settings.posterOverlays.previewLibraryPosterTitle":
    "Gezeigt auf {{title}} aus deiner Bibliothek.",
  "settings.posterOverlays.previewCatalogPosterTitle":
    "Gezeigt über dem kleinen Bibliotheksposter von {{title}}; das echte Rendering nutzt das Poster in voller Größe.",
  "settings.posterOverlays.badgeKindCustom": "Text",
  "settings.posterOverlays.badgeText": "Text",
  "settings.posterOverlays.badgeTextHelp":
    "Fester Text und Feldplatzhalter, zum Beispiel {{example}}.",
  "settings.posterOverlays.showWhen": "Anzeigen bei",
  "settings.posterOverlays.hideWhen": "Ausblenden bei",
  "settings.posterOverlays.conditionHelp":
    "Das Abzeichen erscheint für die unter Anzeigen bei angehakten Werte, außer denen, die unter Ausblenden bei angehakt sind. Ausblenden hat Vorrang.",
  "settings.posterOverlays.conditionTextOnly":
    "Diese Bedingungen verwenden eine Syntax, die die Auswahllisten nicht darstellen können, daher werden sie als Text bearbeitet: ein Feld (es hat einen Wert), feld=a|b oder feld!=a|b, mit ; zwischen den Klauseln.",
  "settings.posterOverlays.conditionField": "Anzeigen für",
  "settings.posterOverlays.conditionFieldNone": "Immer (keine Bedingung)",
  "settings.posterOverlays.conditionAll": "Alle",
  "settings.posterOverlays.conditionNever": "Nie",
  "settings.posterOverlays.editionValuesHelp":
    "Editionsnamen, durch Kommas getrennt, zum Beispiel Director's Cut, Extended. Lass Anzeigen bei leer, um es für jede Edition anzuzeigen. Ausblenden hat Vorrang.",
  "settings.posterOverlays.positionX": "X",
  "settings.posterOverlays.positionY": "Y",
  "settings.posterOverlays.width": "Breite",
  "settings.posterOverlays.height": "Höhe",
  "settings.posterOverlays.fontSize": "Schriftgröße",
  "settings.posterOverlays.letterSpacing": "Zeichenabstand",
  "settings.posterOverlays.cornerRadius": "Eckenradius",
  "settings.posterOverlays.backgroundOpacity": "Hintergrunddeckkraft (%)",
  "settings.posterOverlays.textColor": "Textfarbe",
  "settings.posterOverlays.backgroundColor": "Hintergrundfarbe",
  "settings.posterOverlays.textAlign": "Textausrichtung",
  "settings.posterOverlays.alignLeft": "Links",
  "settings.posterOverlays.alignCenter": "Mitte",
  "settings.posterOverlays.alignRight": "Rechts",
  "settings.posterOverlays.coordinatesHelp":
    "Positionen und Größen beziehen sich auf ein Raster von {{width}} x {{height}}, das sich an jedes Poster anpasst. Ziehe ein Abzeichen in der Vorschau, um es zu verschieben.",
  "settings.posterOverlays.editAsSvg": "Als SVG bearbeiten",
  "settings.posterOverlays.unsupportedTemplate":
    "Diese Vorlage verwendet SVG, das der visuelle Editor nicht darstellen kann, daher lässt sie sich nur unten als SVG bearbeiten.",
  "settings.posterOverlays.resetToBuiltin":
    "Neu mit der integrierten Vorlage beginnen",
  "settings.posterOverlays.preview": "Vorschau",
  "settings.posterOverlays.previewRendering": "Vorschau wird gezeichnet",
  "settings.posterOverlays.previewLibraryPoster":
    "Gezeigt auf einem Poster aus deiner Bibliothek.",
  "settings.posterOverlays.previewPlaceholder":
    "Gezeigt auf einem Platzhalter: Aus dieser Art von Bibliothek gibt es noch kein gezeichnetes Poster.",
  "settings.posterOverlays.previewError":
    "Die Vorschau konnte nicht gezeichnet werden.",
  "settings.posterOverlays.sampleTitle": "Vorschauwerte",
  "settings.posterOverlays.sampleChannels": "Kanäle",
  "settings.posterOverlays.sampleNone": "Keine",
  "settings.posterOverlays.sampleEditionDefault": "Director's Cut",
  "settings.posterOverlays.templateValid": "Die Vorlage ist gültig.",
  "settings.posterOverlays.deleteTemplateTitle": "Vorlage löschen?",
  "settings.posterOverlays.deleteTemplateConfirm":
    "Bibliotheken, die „{{name}}“ verwenden, wechseln zur integrierten Vorlage, und ihre Poster werden neu erstellt.",
  "lists.plexCollection.heading": "Plex-Sammlung",
  "lists.plexCollection.toggle": "Diese Liste in Plex als Sammlung anzeigen",
  "lists.plexCollection.help":
    "Die Sammlung wird nach der Liste benannt. Titel kommen hinzu, solange sie auf der Liste stehen, und werden entfernt, wenn sie herausfallen. Sammlungen, die du in Plex angelegt hast, werden nie verändert.",
  "lists.plexCollection.status":
    "{{pushed}} Plex-Einträge sind in der Sammlung, aus {{titles}} Titeln auf der Liste.",
  "lists.plexCollection.failed":
    "{{count}} Einträge konnten nicht aktualisiert werden: {{error}}",
  "lists.plexCollection.syncNow": "Plex-Sammlungen jetzt synchronisieren",
  "lists.plexCollection.syncQueued":
    "Synchronisierung der Plex-Sammlungen gestartet.",
  "lists.plexCollection.saveFailed":
    "Die Einstellung für die Plex-Sammlung konnte nicht geändert werden.",
  "lists.plexCollection.syncFailed":
    "Die Synchronisierung der Plex-Sammlungen konnte nicht gestartet werden.",
  "lists.plexCollection.sortTitle": "Wird in Plex sortiert als {{sortTitle}}",
  "lists.plexCollection.order": "Reihenfolge der Sammlungen",
  "lists.plexCollection.orderTitle": "Reihenfolge der Plex-Sammlungen",
  "lists.plexCollection.orderHelp":
    "Jeder Anbieter hat einen Zahlenblock von !1000_ bis !9000_, und seine Listen werden darin sortiert. Eine verschobene Liste bleibt im Block ihres Anbieters; ein verschobener Anbieter verschiebt seinen ganzen Block. In Plex vorgenommene Änderungen werden ersetzt, sobald sich die Reihenfolge hier das nächste Mal ändert.",
  "lists.plexCollection.orderEmpty":
    "Noch keine Listen werden in Plex als Sammlungen angezeigt.",
  "lists.plexCollection.moveUp": "Nach oben",
  "lists.plexCollection.moveDown": "Nach unten",
  "lists.plexCollection.moveFailed":
    "Die Reihenfolge der Sammlungen konnte nicht geändert werden.",
  "settings.collectionPosters.title": "Sammlungsposter",
  "settings.collectionPosters.list": "Liste",
  "settings.collectionPosters.poster": "Poster",
  "settings.collectionPosters.on": "Ein",
  "settings.collectionPosters.off": "Aus",
  "settings.collectionPosters.help":
    "Poster, die Scryer für die in Plex als Sammlungen angezeigten Listen zeichnet: das Logo des Anbieters auf einer Farbe deiner Wahl, mit dem Namen der Liste oder einer kürzeren Bezeichnung. Scryer lädt ein Poster nur dann erneut hoch, wenn du hier sein Design änderst; ein in Plex geändertes Poster bleibt bis dahin unberührt.",
  "settings.collectionPosters.empty":
    "Noch keine Listen werden in Plex als Sammlungen angezeigt. Schalte eine über ihre Liste auf der Seite Listen ein.",
  "settings.collectionPosters.enabled": "Poster dieser Sammlung zeichnen",
  "settings.collectionPosters.background": "Hintergrund",
  "settings.collectionPosters.label": "Bezeichnung",
  "settings.collectionPosters.labelHelp":
    "Leer lassen, um den Namen der Liste anzuzeigen.",
  "settings.collectionPosters.logoSource": "Logo",
  "settings.collectionPosters.logoSource.provider": "Logo des Anbieters",
  "settings.collectionPosters.logoSource.custom": "Eigenes Bild",
  "settings.collectionPosters.logoSource.none": "Keines",
  "settings.collectionPosters.logoUpload": "Bild hochladen",
  "settings.collectionPosters.logoReplace": "Bild ersetzen",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG oder WebP bis 2 MB, so skaliert, dass es über die Bezeichnung passt. Ein transparenter Hintergrund sieht am besten aus.",
  "settings.collectionPosters.logoMissing":
    "Noch kein Bild hochgeladen: PNG, JPEG oder WebP bis 2 MB. Bis dahin wird kein Logo gezeichnet.",
  "settings.collectionPosters.logoTooLarge": "Dieses Bild ist größer als 2 MB.",
  "settings.collectionPosters.logoUploaded":
    "Bild hochgeladen; speichere das Poster, um es zu verwenden.",
  "settings.collectionPosters.logoUploadFailed":
    "Das Bild konnte nicht hochgeladen werden.",
  "settings.collectionPosters.noLogo":
    "Scryer hat kein Logo für diesen Anbieter.",
  "settings.collectionPosters.resetColour": "Farbe des Anbieters",
  "settings.collectionPosters.save": "Poster speichern",
  "settings.collectionPosters.saved":
    "Poster gespeichert; es erreicht Plex bei der nächsten Synchronisierung der Sammlungen.",
  "settings.collectionPosters.saveFailed":
    "Das Poster konnte nicht gespeichert werden.",
  "settings.collectionPosters.previewAlt": "Postervorschau für {{name}}",
  "filterBuilder.matchAria": "Wie Bewertungsbedingungen kombiniert werden",
  "filterBuilder.matchAll": "Alle",
  "filterBuilder.matchAny": "Beliebige",
  "filterBuilder.exclude": "Ausschließen",
  "filterBuilder.not": "Nicht",
  "filterBuilder.search": "Suchen...",
  "filterBuilder.any": "Beliebig",
  "filterBuilder.excludeAria": "{{label}} ausschließen",
  "filterBuilder.nothingExcluded": "Nichts ausgeschlossen",
  "filterBuilder.chipInclude": "Zum Einschließen klicken",
  "filterBuilder.chipIncluded": "Eingeschlossen; zum Ausschließen klicken",
  "filterBuilder.chipExcluded": "Ausgeschlossen; zum Zurücksetzen klicken",
  "filterBuilder.legendInclude": "Einschließen",
  "filterBuilder.legendExclude": "Ausschließen",
  "filterBuilder.legendCycle": "Erneut klicken zum Wechseln",
  "filterBuilder.removeCondition": "Bedingung entfernen",
  "filterBuilder.atLeast": "mindestens",
  "filterBuilder.atMost": "höchstens",
  "filterBuilder.exactly": "genau",
  "filterBuilder.between": "zwischen",
  "filterBuilder.inNext": "in den nächsten",
  "filterBuilder.inLast": "in den letzten",
  "filterBuilder.notInNext": "nicht in den nächsten",
  "filterBuilder.notInLast": "nicht in den letzten",
  "filterBuilder.before": "vor",
  "filterBuilder.after": "nach",
  "filterBuilder.contains": "enthält",
  "filterBuilder.doesNotContain": "enthält nicht",
  "filterBuilder.startsWith": "beginnt mit",
  "filterBuilder.doesNotStartWith": "beginnt nicht mit",
  "filterBuilder.endsWith": "endet mit",
  "filterBuilder.doesNotEndWith": "endet nicht mit",
  "filterBuilder.is": "ist",
  "filterBuilder.isNot": "ist nicht",
  "filterBuilder.operatorAria": "Vergleich",
  "filterBuilder.fieldAria": "Feld",
  "filterBuilder.value": "Wert",
  "filterBuilder.maximum": "Obergrenze",
  "filterBuilder.to": "bis",
  "filterBuilder.and": "und",
  "filterBuilder.days": "Tage",
  "filterBuilder.dayCount": "Anzahl Tage",
  "filterBuilder.date": "Datum",
  "filterBuilder.endDate": "Enddatum",
  "filterBuilder.minimumVotes": "Mindeststimmen hinzufügen",
  "filterBuilder.minimumVotesAria": "Mindeststimmen",
  "filterBuilder.votesSuffix": "Stimmen oder mehr",
  "filterBuilder.removeMinimumVotes": "Mindeststimmen entfernen",
  "filterBuilder.unitMinutes": "Min.",
  "filterBuilder.yes": "Ja",
  "filterBuilder.no": "Nein",
  "title.catalogFilters.sectionRatings": "Bewertungen",
  "title.catalogFilters.ratingSource": "Bewertungsquelle",
  "title.catalogFilters.addRating": "Bewertung hinzufügen",
  "title.catalogFilters.hideUnrated": "Titel ohne diese Bewertungen ausblenden",
  "title.catalogFilters.legacyMinimumRating": "Mindestbewertung {{value}}",
  "title.catalogFilters.sectionAbout": "Allgemein",
  "title.catalogFilters.originalLanguage": "Originalsprache",
  "title.catalogFilters.country": "Land",
  "title.catalogFilters.studio": "Studio",
  "title.catalogFilters.network": "Sender",
  "title.catalogFilters.ageRating": "Freigabe",
  "title.catalogFilters.sectionDates": "Daten",
  "title.catalogFilters.addDate": "Datum hinzufügen",
  "title.catalogFilters.dateRelease": "Veröffentlichung",
  "title.catalogFilters.dateDigitalRelease": "Digitale Veröffentlichung",
  "title.catalogFilters.dateFirstAired": "Erstausstrahlung",
  "title.catalogFilters.dateEpisodeAired": "Episode ausgestrahlt",
  "title.catalogFilters.dateAdded": "Hinzugefügt",
  "title.catalogFilters.sectionFiles": "Dateien",
  "title.catalogFilters.resolution": "Auflösung",
  "title.catalogFilters.hdrFormat": "HDR-Format",
  "title.catalogFilters.audioCodec": "Audiocodec",
  "title.catalogFilters.sectionLibrary": "In meiner Bibliothek",
  "title.catalogFilters.qualityProfile": "Qualitätsprofil",
  "title.catalogFilters.minimumAvailability": "Mindestverfügbarkeit",
  "title.catalogFilters.seasonsMonitored": "Überwachte Staffeln",
  "title.catalogFilters.episodesMonitored": "Überwachte Episoden",
  "title.catalogFilters.monitoredAll": "Alle",
  "title.catalogFilters.monitoredSome": "Einige",
  "title.catalogFilters.monitoredNone": "Keine",
  "title.catalogFilters.hasMissingSeason": "Staffel fehlt",
  "title.catalogFilters.releaseGroup": "Release-Gruppe",
  "title.catalogFilters.sectionNumbers": "Größen und Anzahlen",
  "title.catalogFilters.addNumber": "Größe oder Anzahl hinzufügen",
  "title.catalogFilters.sizeOnDisk": "Größe auf dem Datenträger",
  "title.catalogFilters.averageEpisodeSize": "Durchschnittliche Episodengröße",
  "title.catalogFilters.seasonCount": "Anzahl Staffeln",
  "title.catalogFilters.episodeProgress": "Episoden auf dem Datenträger",
  "title.catalogFilters.runtime": "Laufzeit",
  "title.catalogFilters.sectionText": "Text",
  "title.catalogFilters.addText": "Text hinzufügen",
  "title.catalogFilters.textTitle": "Titel",
  "title.catalogFilters.textPath": "Pfad",
  "title.catalogFilters.textFileName": "Dateiname",
  "savedFilters.mine": "Meine gespeicherten Filter",
  "savedFilters.manage": "Verwalten",
  "savedFilters.loadFailed":
    "Gespeicherte Filter konnten nicht geladen werden.",
  "savedFilters.none": "Kein gespeicherter Filter",
  "savedFilters.defaultMarker": "Standard",
  "savedFilters.save": "Filter speichern",
  "savedFilters.saveTitle": "Diese Filter speichern",
  "savedFilters.saveHint":
    "Nur Sie sehen Ihre gespeicherten Filter, auf jedem Gerät, auf dem Sie sich anmelden.",
  "savedFilters.namePlaceholder": "Filtername",
  "savedFilters.openWithThis": "Diesen Katalog mit diesen Filtern öffnen",
  "savedFilters.keepView": "Aktuelle Ansicht und Sortierung beibehalten",
  "savedFilters.unsaved": "Diese Filter haben ungespeicherte Änderungen.",
  "savedFilters.update": "Aktualisieren",
  "savedFilters.saveAsNew": "Als neu speichern",
  "savedFilters.revert": "Zurücksetzen",
  "savedFilters.saveFailed": "Der Filter konnte nicht gespeichert werden.",
  "savedFilters.title": "Gespeicherte Filter",
  "savedFilters.description":
    "Filter, die Sie auf einer beliebigen Seite gespeichert haben. Jeder wirkt auf allen Seiten, die seine Bedingungen nutzen können. Nur Sie sehen sie.",
  "savedFilters.restoreLast":
    "Wenn ein Katalog keinen Standardfilter hat, ihn mit den zuletzt verwendeten Filtern und der Sortierung öffnen",
  "savedFilters.restoreFailed":
    "Die Einstellung konnte nicht gespeichert werden.",
  "savedFilters.conditionCount": "Bedingungen: {{count}}",
  "savedFilters.noConditions": "Keine Bedingungen",
  "savedFilters.keepsView": "Behält Ansicht und Sortierung",
  "savedFilters.rename": "Umbenennen",
  "savedFilters.renameAria": "Name des gespeicherten Filters",
  "savedFilters.confirmDelete": "Filter löschen",
  "savedFilters.defaultFailed":
    "Der Standardfilter konnte nicht geändert werden.",
  "savedFilters.deleteFailed": "Der Filter konnte nicht gelöscht werden.",
  "savedFilters.empty":
    "Sie haben noch keine gespeicherten Filter. Speichern Sie einen im Filterbereich einer beliebigen Seite.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Dieser Filter hat mehr Bedingungen oder Werte, als ein Filter haben darf.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Ein Filterwert ist zu lang.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Wählen Sie eine Bewertungsquelle aus der Liste.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Prüfen Sie die Zahlen in diesem Filter: Jede braucht einen Wert, keine darf negativ sein, und ein Bereich muss von niedrig nach hoch verlaufen.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Prüfen Sie die Daten in diesem Filter: Jedes braucht ein gültiges Datum oder eine Anzahl Tage, und ein Bereich muss von früher nach später verlaufen.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Geben Sie einen Namen für den gespeicherten Filter ein.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "Der Name des gespeicherten Filters ist zu lang.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Sie haben hier bereits einen gespeicherten Filter mit diesem Namen.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Sie haben hier die Höchstzahl gespeicherter Filter erreicht. Löschen Sie einen, um einen weiteren zu speichern.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Dieser gespeicherte Filter existiert nicht mehr.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Dieser Filter ist zu groß zum Speichern.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Dieser Filter konnte nicht gespeichert werden, weil sein Inhalt ungültig ist.",
  "filterBuilder.listIncomplete":
    "Diese Liste ist unvollständig: Es werden nur die ersten 2.000 Werte angezeigt.",
  "title.catalogFilters.unknownProfile": "Unbekanntes Profil",
  "savedFilters.unreadable":
    "Mit einer neueren Scryer-Version gespeichert; kann hier nicht angewendet werden.",
  "discovery.originalTitle": "Originaltitel",
  "savedFilters.openDiscoverWithThis": "Entdecken mit diesen Filtern öffnen",
  "pageFilters.button": "Filter",
  "pageFilters.clearAll": "Alle löschen",
  "pageFilters.sectionItem": "Element",
  "pageFilters.itemType": "Elementtyp",
  "pageFilters.itemMovie": "Film",
  "pageFilters.itemEpisode": "Episode",
  "pageFilters.itemSpecial": "Special",
  "pageFilters.sectionEntry": "Eintrag",
  "pageFilters.entryKind": "Eintragstyp",
  "pageFilters.kindSeriesPremiere": "Serienpremiere",
  "pageFilters.kindSeasonPremiere": "Staffelpremiere",
  "pageFilters.kindSeasonFinale": "Staffelfinale",
  "pageFilters.kindSpecial": "Special",
  "pageFilters.episodeTitle": "Episodentitel",
  "pageFilters.sectionEvent": "Ereignis",
  "pageFilters.startedBy": "Ausgelöst von",
  "pageFilters.actorUser": "Benutzer",
  "pageFilters.actorAnonymous": "Anonym",
  "pageFilters.actorSystem": "System",
  "pageFilters.eventTime": "Ereigniszeit",
  "pageFilters.addEventTime": "Ereigniszeit hinzufügen",
  "savedFilters.openPageWithThis": "Diese Seite mit diesen Filtern öffnen",
  "savedFilters.notApplicable":
    "Dieser Filter umfasst nur Medientypen, die hier nicht sichtbar sind.",
  "error.reason.INTERFACE_FILTER_BLANK":
    "Filtereinträge dürfen nicht leer sein.",
  "title.catalogFilters.minimumAge": "Mindestalter",
  "title.catalogFilters.certificationLevel": "Freigabestufe",
  "unit.years": "Jahre",
  "filterBuilder.choose": "Auswählen",
  "savedFilters.skippedHere": "Bedingungen, die hier nicht gelten: {{count}}",
  "savedFilters.savedOn": "Gespeichert unter {{page}}",
  "savedFilters.defaultFor": "Standard auf:",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Dieser Titel hat dieses Qualitätsprofil nicht, oder es ist für diesen Titel ausgeschaltet.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "Das Ziel der Datei wird bereits für ein anderes Qualitätsprofil dieses Titels behalten, daher wartet dieser Download auf einen manuellen Import.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "Die Bibliotheksdatei, die ersetzt würde, wird für ein anderes Qualitätsprofil dieses Titels behalten und blieb daher an ihrem Platz.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "Das gehört zu einem anderen Qualitätsprofil dieses Titels. Lade die Seite neu und versuche es erneut.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Dieser gesuchte Eintrag gehört zu einem anderen Titel. Lade die Seite neu und versuche es erneut.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Dieses Qualitätsprofil kann nicht entfernt werden, weil eine Bibliothek es neben ihrem Hauptqualitätsprofil hinzufügt oder ein Titel Dateien dafür behält.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Diese Suche kann kein Qualitätsprofil wählen. Verwende stattdessen die interaktive Suche.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "Die Umbenennungsvorlage setzt {quality_profile} oder die optionale Gruppe, die es enthält, direkt hinter einen Punkt. Setze stattdessen ein Leerzeichen oder einen Bindestrich davor.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Diese Bibliothek fügt Qualitätsprofile hinzu, daher muss ihre Umbenennungsvorlage {quality_profile} enthalten. Füge das Token zur Vorlage hinzu und speichere erneut.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Diese Dateien gehören zu verschiedenen Qualitätsprofilen des Titels, daher kann unter ihnen keine primäre Datei gewählt werden.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "Die Zusammenführung würde Dateien eines Qualitätsprofils übernehmen, das die Bibliothek des Zieltitels nicht hinzufügt. Füge dieses Qualitätsprofil zuerst der Zielbibliothek hinzu.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Eine andere Datei auf dem Datenträger trägt bereits den Namen, den diese Datei unter diesem Qualitätsprofil erhalten würde.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "Die Datei hat sich während des Verschiebens geändert, daher wurde nichts verschoben. Versuche es erneut.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Dieser Titel hat dieses Qualitätsprofil nicht, oder es ist für diesen Titel ausgeschaltet.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Das Umbenennen der Datei ist fehlgeschlagen. Die Datei blieb unverändert.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "Für die Datei konnte unter diesem Qualitätsprofil kein Name geplant werden. Prüfe die Umbenennungsvorlage der Bibliothek.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "Die Datei gehört bereits zu diesem Qualitätsprofil.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Dieses Qualitätsprofil legt seine Dateien in einem anderen Stammordner ab, und das Verschieben dorthin wird noch nicht unterstützt.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Diese Datei wird mit einem verknüpften Film eines anderen Titels geteilt und kann daher nicht in ein anderes Qualitätsprofil verschoben werden.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Diese Bibliothek fügt dieses Qualitätsprofil bereits hinzu.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "Dieses Qualitätsprofil wurde nicht gefunden. Lade die Seite neu und versuche es erneut.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "Die Bibliothek konnte nicht gefunden werden.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "Das Hauptqualitätsprofil kann hier nicht geändert werden.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "Die Ersatzdatei gehört zu einem anderen Qualitätsprofil als die Datei, die sie ersetzen würde.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "Das ist bereits das Hauptqualitätsprofil der Bibliothek. Wähle ein anderes.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Die Dateien aller Qualitätsprofile liegen im Ordner des Titels, daher muss die Umbenennungsvorlage {quality_profile} enthalten, damit sie eigene Namen erhalten. Füge das Token zur Vorlage hinzu und versuche es erneut.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Die Dateien eines Qualitätsprofils in einem anderen Stammordner abzulegen, ist noch nicht verfügbar.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND":
    "Der Titel konnte nicht gefunden werden.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "Die Bibliothek des Titels fügt dieses Qualitätsprofil nicht hinzu.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "Der Titel verwendet anstelle dieses Qualitätsprofils ein anderes.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Es sind zu viele Titel ausgewählt, um sie auf einmal zu ändern. Wähle weniger Titel aus und versuche es erneut.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Dieses Qualitätsprofil ist der Bibliothek dieses Titels nicht hinzugefügt. Lade die Seite neu und versuche es erneut.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Dieses Qualitätsprofil existiert nicht mehr.",
  "qualityProfiles.addedFallback": "Zusätzliches Qualitätsprofil",
  "qualityProfiles.mainFallback": "Hauptqualitätsprofil",
  "qualityProfiles.wanted": "Gesucht",
  "qualityProfiles.noFileYet": "Noch keine Datei.",
  "qualityProfiles.moveAction": "In ein anderes Qualitätsprofil verschieben",
  "qualityProfiles.import.asDownloaded": "Wie heruntergeladen",
  "qualityProfiles.import.fileLabel": "Qualitätsprofil für {{file}}",
  "qualityProfiles.library.addLabel": "Qualitätsprofil hinzufügen",
  "qualityProfiles.library.empty":
    "Keine zusätzlichen Qualitätsprofile. Titel behalten Dateien nur für das Hauptqualitätsprofil.",
  "qualityProfiles.library.heading": "Zusätzliche Qualitätsprofile",
  "qualityProfiles.library.help":
    "Titel in dieser Bibliothek behalten zusätzlich eine Datei für jedes hier hinzugefügte Qualitätsprofil, neben der Hauptdatei im Ordner des Titels. Die Umbenennungsvorlage muss {quality_profile} enthalten.",
  "qualityProfiles.library.loadFailed":
    "Die zusätzlichen Qualitätsprofile konnten nicht geladen werden.",
  "qualityProfiles.library.profileLabel": "Qualitätsprofil",
  "qualityProfiles.library.remove": "{{name}} entfernen",
  "qualityProfiles.library.removeDescription":
    "Titel suchen nicht mehr nach {{name}}. Seine gesuchten Einträge und ausstehenden Releases werden verworfen, und ein noch laufender Download dafür wartet auf einen manuellen Import. Bereits dafür behaltene Dateien bleiben auf dem Datenträger; nichts wird gelöscht. Fügst du es später erneut hinzu, werden ihm diese Dateien nicht wieder zugeordnet.",
  "qualityProfiles.library.removeTitle": "Dieses Qualitätsprofil entfernen?",
  "qualityProfiles.library.saveFailed":
    "Die zusätzlichen Qualitätsprofile konnten nicht gespeichert werden.",
  "qualityProfiles.merge.blockedHeading":
    "Diese Dateien gehören zu einem Qualitätsprofil, das die Bibliothek des Zieltitels nicht hinzufügt:",
  "qualityProfiles.merge.planItemBlocked":
    "Gehört zu einem Qualitätsprofil, das die Bibliothek des Zieltitels nicht hinzufügt.",
  "qualityProfiles.merge.unnamedFile": "Unbenannte Datei",
  "qualityProfiles.move.arrivedAsAdditional":
    "Dieses Qualitätsprofil hatte bereits eine primäre Datei, daher wird diese als zusätzlich behalten.",
  "qualityProfiles.move.confirm": "Verschieben",
  "qualityProfiles.move.description":
    "Wähle, zu welchem Qualitätsprofil {{file}} gehört. Die Datei wird passend umbenannt.",
  "qualityProfiles.move.destination": "Qualitätsprofil",
  "qualityProfiles.move.done": "{{file}} gehört jetzt zu {{name}}.",
  "qualityProfiles.move.failed": "Die Datei konnte nicht verschoben werden.",
  "qualityProfiles.move.leftPrimary": "{{name}} hat jetzt keine primäre Datei.",
  "qualityProfiles.move.nothingDeleted":
    "Nichts wird gelöscht. Nur das Qualitätsprofil und der Name dieser Datei ändern sich.",
  "qualityProfiles.move.title": "In ein anderes Qualitätsprofil verschieben",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Dieser Titel hat das Qualitätsprofil {{name}} nicht, oder es ist für diesen Titel ausgeschaltet.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Dieser Titel hat das Qualitätsprofil {{name}} nicht, oder es ist für diesen Titel ausgeschaltet.",
  "qualityProfiles.search.label": "Zu suchendes Qualitätsprofil",
  "qualityProfiles.title.heading": "Qualitätsprofile",
  "qualityProfiles.title.help":
    "Wähle, für welche hinzugefügten Qualitätsprofile dieser Titel Dateien behält. Das Hauptqualitätsprofil gilt immer.",
  "qualityProfiles.title.keepFiles": "Dateien für {{name}} behalten",
  "qualityProfiles.title.offConfirm": "Nicht mehr behalten",
  "qualityProfiles.title.offDescription":
    "Dieser Titel sucht nicht mehr nach {{name}}. Die gesuchten Einträge und ausstehenden Releases des Titels dafür werden verworfen, und ein noch laufender Download dafür wartet auf einen manuellen Import. Bereits dafür behaltene Dateien bleiben auf dem Datenträger; nichts wird gelöscht.",
  "qualityProfiles.title.offTitle": "Keine Dateien mehr für {{name}} behalten?",
  "qualityProfiles.title.ownChoice": "Für diesen Titel festgelegt",
  "qualityProfiles.title.saveFailed":
    "Die Wahl des Qualitätsprofils konnte nicht gespeichert werden.",
  "qualityProfiles.title.useLibrary": "Bibliothekseinstellung verwenden",
  "rename.blocked.qualityProfileNamesUnavailable":
    "Die Namen der Qualitätsprofile dieses Titels konnten nicht gelesen werden, daher behalten seine Dateien ihre aktuellen Namen.",
  "settings.renameFunctionQualityProfileTitle": "Qualitätsprofil",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} ist der Name des hinzugefügten Qualitätsprofils, zu dem eine Datei gehört, und für das Hauptprofil leer, sodass die Gruppe aus den Namen der Hauptdateien entfällt. Bibliotheken mit zusätzlichen Qualitätsprofilen brauchen dieses Token.",
  "settings.renameTokenQualityProfile":
    "Qualitätsprofil (nur zusätzliche Profile)",
  "wanted.decision.heldForOtherProfile":
    "Für ein anderes Qualitätsprofil zurückgehalten",
  "notifications.title": "Benachrichtigungen",
  "notifications.titleWithCount": "Benachrichtigungen ({{count}})",
  "notifications.empty": "Noch nichts vorhanden",
  "notifications.emptyHint": "Geschlossene Meldungen und in den Hintergrund verschobene Aufgaben erscheinen hier.",
  "notifications.background": "Läuft im Hintergrund",
  "notifications.recent": "Zuletzt",
  "notifications.clearAll": "Alle löschen",
  "transcoding.title": "Transkodierung",
  "transcoding.unavailable": "Transkodierung ist verfügbar, wenn experimentelle Funktionen aktiviert sind.",
  "transcoding.previewNotice": "Transkodierung ist eine Vorschau. Diese Einstellungen werden gespeichert, aber noch werden keine Dateien umgewandelt oder gelöscht.",
  "transcoding.tab.settings": "Einstellungen",
  "transcoding.tab.profiles": "Profile",
  "transcoding.settings.addWindow": "Zeitfenster hinzufügen",
  "transcoding.settings.allowedAlways": "Transkodierung darf jetzt laufen.",
  "transcoding.settings.allowedUntil": "Transkodierung darf jetzt laufen, bis {{time}}.",
  "transcoding.settings.blockedOutsideWindow": "Transkodierung liegt gerade außerhalb ihres Zeitplans.",
  "transcoding.settings.blockedPaused": "Transkodierung ist pausiert.",
  "transcoding.settings.blockedUntil": "Transkodierung liegt bis {{time}} außerhalb ihres Zeitplans.",
  "transcoding.settings.noWindows": "Keine Zeitfenster: Transkodierung darf jederzeit laufen.",
  "transcoding.settings.paused": "Transkodierung pausieren",
  "transcoding.settings.pausedHelp": "Laufende Kodierungen pausieren und wartende warten, bis Sie dies ausschalten.",
  "transcoding.settings.removeWindow": "Zeitfenster entfernen",
  "transcoding.settings.saved": "Transkodierungseinstellungen gespeichert.",
  "transcoding.settings.schedule": "Zeitplan",
  "transcoding.settings.scheduleHelp": "Transkodierung läuft nur innerhalb dieser Zeitfenster, in der Ortszeit dieser Instanz.",
  "transcoding.settings.windowEnd": "Ende",
  "transcoding.settings.windowHelp": "Ein Zeitfenster, dessen Ende nicht nach dem Beginn liegt, läuft über Mitternacht; gleicher Beginn und gleiches Ende bedeutet den ganzen Tag.",
  "transcoding.settings.windowStart": "Beginn",
  "transcoding.profile.audio": "Audio",
  "transcoding.profile.audioCopied": "Audio wird unverändert kopiert.",
  "transcoding.profile.deleteHelp": "Das Transkodierungsprofil wird gelöscht. Dies kann nicht rückgängig gemacht werden.",
  "transcoding.profile.deleteTitle": "{{name}} löschen?",
  "transcoding.profile.edit": "Bearbeiten",
  "transcoding.profile.empty": "Noch keine Transkodierungsprofile.",
  "transcoding.profile.intro": "Ein Transkodierungsprofil legt fest, wie eine Datei umgewandelt wird. Wählen Sie es in einem Qualitätsprofil aus, um es zu verwenden.",
  "transcoding.profile.mkvNote": "Kodierte Dateien werden als MKV geschrieben.",
  "transcoding.profile.new": "Neues Profil",
  "transcoding.profile.notWholeNumber": "{{field}} muss eine ganze Zahl sein.",
  "transcoding.profile.saved": "Transkodierungsprofil gespeichert.",
  "transcoding.profile.video": "Video",
  "transcoding.profile.videoCopied": "Video wird unverändert kopiert.",
  "transcoding.qualityProfile.help": "Die von diesem Qualitätsprofil geholten Dateien mit einem Transkodierungsprofil umwandeln.",
  "transcoding.qualityProfile.noProfiles": "Noch keine Transkodierungsprofile. Legen Sie eines unter Automatisierung, Transkodierung an.",
  "transcoding.qualityProfile.noTranscode": "Nicht transkodieren",
  "transcoding.qualityProfile.original": "Originaldatei",
  "transcoding.qualityProfile.profile": "Transkodierungsprofil",
  "transcoding.qualityProfile.saved": "Transkodierungsauswahl gespeichert.",
  "transcoding.original.KEEP": "Original behalten",
  "transcoding.original.DELETE": "Original löschen",
  "transcoding.originalHelp.KEEP": "Die Originaldatei bleibt erhalten, nachdem ihre Kodierung in der Bibliothek ist.",
  "transcoding.originalHelp.DELETE": "Sobald die Kodierung in der Bibliothek ist, wird die Originaldatei gelöscht.",
  "transcoding.mediaInfo.sectionSource": "Kodiert aus",
  "transcoding.mediaInfo.kind": "Erstellt durch",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer-Transkodierung",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Außerhalb von Scryer kodiert",
  "transcoding.mediaInfo.sourceFile": "Quelldatei",
  "transcoding.mediaInfo.quality": "Qualität",
  "transcoding.field.audioAction": "Audiospuren",
  "transcoding.field.bitDepth": "Bittiefe",
  "transcoding.field.bitratePerChannel": "Bitrate pro Kanal",
  "transcoding.field.channels": "Kanäle",
  "transcoding.field.effort": "Aufwand",
  "transcoding.field.encoder": "Encoder",
  "transcoding.field.ffmpegAudio": "ffmpeg-Audioeinstellungen",
  "transcoding.field.ffmpegVideo": "ffmpeg-Videoeinstellungen",
  "transcoding.field.format": "Format",
  "transcoding.field.hardware": "Hardware",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Sprachen",
  "transcoding.field.level": "Stufe",
  "transcoding.field.lossless": "Verlustfreies Audio",
  "transcoding.field.quality": "Qualität",
  "transcoding.field.qualityScale": "Qualität (1 bis 10)",
  "transcoding.field.rav1e": "rav1e-Einstellungen",
  "transcoding.field.resolution": "Auflösung",
  "transcoding.help.effort": "Mehr Aufwand ergibt bei gleicher Qualität eine kleinere Datei, dauert aber länger.",
  "transcoding.help.expertBlank": "Lassen Sie ein Feld leer, um den Standardwert des Encoders zu verwenden.",
  "transcoding.help.qualityScale": "10 ist die höchste Qualität und die größte Datei.",
  "transcoding.help.resolution": "„Wie Quelle“ behält die ursprüngliche Bildgröße bei.",
  "transcoding.help.simpleVideo": "In der Stufe „Einfach“ wird HDR automatisch behandelt, und Scryer wählt Bittiefe, Aufwand und Hardware.",
  "transcoding.encoder.REMOTE_WORKER": "Externer Worker",
  "transcoding.encoder.IN_SCRYER": "In Scryer",
  "transcoding.encoderHelp.REMOTE_WORKER": "Ein Worker, den Sie auf einem anderen Rechner betreiben, kodiert mit ffmpeg und nutzt vorhandene Hardware-Encoder.",
  "transcoding.encoderHelp.IN_SCRYER": "Scryer kodiert AV1 selbst, auf dem Rechner, auf dem es läuft.",
  "transcoding.level.SIMPLE": "Einfach",
  "transcoding.level.INTERMEDIATE": "Fortgeschritten",
  "transcoding.level.EXPERT": "Experte",
  "transcoding.levelHelp.SIMPLE": "Wählen Sie eine Qualitätsvorgabe; Scryer wählt den Rest.",
  "transcoding.levelHelp.INTERMEDIATE": "Legen Sie die Qualität von 1 bis 10 fest und wählen Sie HDR, Bittiefe, Aufwand und Hardware.",
  "transcoding.levelHelp.EXPERT": "Alles aus „Fortgeschritten“ plus die eigenen Einstellungen des Encoders.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Wie Quelle",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Hohe Qualität",
  "transcoding.qualityPreset.BALANCED": "Ausgewogen",
  "transcoding.qualityPreset.SMALL_FILE": "Kleinere Datei",
  "transcoding.hdr.AUTOMATIC": "Automatisch",
  "transcoding.hdr.TO_SDR": "In SDR umwandeln",
  "transcoding.hdr.KEEP": "HDR behalten",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "HDR behalten, Dolby Vision entfernen",
  "transcoding.bitDepth.TEN": "10 Bit",
  "transcoding.bitDepth.EIGHT": "8 Bit",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Wie Quelle",
  "transcoding.effort.SLOW": "Langsam (kleinere Datei)",
  "transcoding.effort.NORMAL": "Normal",
  "transcoding.effort.FAST": "Schnell (größere Datei)",
  "transcoding.hardware.PREFER_GPU": "GPU bevorzugen",
  "transcoding.hardware.GPU_ONLY": "Nur GPU",
  "transcoding.hardware.CPU_ONLY": "Nur CPU",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Jede Spur umwandeln",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Stereospur hinzufügen",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Stereo",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Wie Quelle",
  "transcoding.audioChannels.SURROUND_51": "5.1-Surround",
  "transcoding.lossless.KEEP": "Verlustfreie Spuren behalten",
  "transcoding.lossless.CONVERT": "Verlustfreie Spuren umwandeln",
  "transcoding.audioLanguages.ALL": "Alle Sprachen",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "Originalsprache und bevorzugte Sprachen",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Psychovisuell",
  "transcoding.expert.encoder": "Encoder",
  "transcoding.expert.crf": "CRF (konstante Qualität)",
  "transcoding.expert.preset": "Voreinstellung",
  "transcoding.expert.filmGrain": "Filmkorn",
  "transcoding.expert.tune": "Abstimmung",
  "transcoding.expert.keyframeInterval": "Keyframe-Intervall",
  "transcoding.expert.pixelFormat": "Pixelformat",
  "transcoding.expert.toneMap": "Tone-Mapping",
  "transcoding.expert.scaler": "Skalierer",
  "transcoding.expert.encoderParams": "Encoder-Parameter",
  "transcoding.expert.extraArgs": "Zusätzliche ffmpeg-Argumente",
  "transcoding.expert.deinterlace": "Deinterlacing",
  "transcoding.expert.bitrateKbps": "Bitrate (kbps)",
  "transcoding.expert.vbr": "VBR-Modus",
  "transcoding.expert.frameDuration": "Frame-Dauer",
  "transcoding.expert.application": "Anwendungstyp",
  "transcoding.expert.downmix": "Downmix",
  "transcoding.expert.loudness": "Lautheit",
  "transcoding.expert.trackRule": "Spurregel",
  "transcoding.expert.speed": "Geschwindigkeit",
  "transcoding.expert.quantizer": "Quantisierer",
  "transcoding.expert.tiles": "Kacheln",
  "transcoding.expert.minKeyframeInterval": "Minimales Keyframe-Intervall",
  "transcoding.expert.maxKeyframeInterval": "Maximales Keyframe-Intervall",
  "transcoding.expert.lowLatency": "Niedrige Latenz",
  "transcoding.expert.encoderDefault": "Encoder-Standard",
  "transcoding.refusal.audioBitrateNotOffered": "Diese Audio-Bitrate wird nicht angeboten.",
  "transcoding.refusal.expertSettingsForOtherEncoder": "Diese Experteneinstellungen gehören zum anderen Encoder.",
  "transcoding.refusal.expertValueInvalid": "{{field}} hat einen unzulässigen Wert.",
  "transcoding.refusal.formatNotOffered": "Dieses Format wird für diesen Encoder nicht angeboten.",
  "transcoding.refusal.hardwareNotOffered": "Diese Hardware-Auswahl wird für diesen Encoder nicht angeboten.",
  "transcoding.refusal.nameRequired": "Geben Sie einen Namen ein.",
  "transcoding.refusal.nameTooLong": "Der Name ist zu lang.",
  "transcoding.refusal.nothingToConvert": "Aktivieren Sie Video oder Audio: Ein Profil muss etwas umwandeln.",
  "transcoding.refusal.profileInUse": "Ein Qualitätsprofil verwendet dieses Transkodierungsprofil. Heben Sie diese Auswahl zuerst auf.",
  "transcoding.refusal.profileNameTaken": "Ein Transkodierungsprofil mit diesem Namen existiert bereits.",
  "transcoding.refusal.profileNotFound": "Dieses Transkodierungsprofil existiert nicht mehr.",
  "transcoding.refusal.qualityOutOfRange": "Die Qualität muss zwischen 1 und 10 liegen.",
  "transcoding.refusal.qualityProfileNotFound": "Dieses Qualitätsprofil existiert nicht mehr.",
  "transcoding.refusal.qualityProfileNotSaved": "Speichern Sie dieses Qualitätsprofil, bevor Sie ein Transkodierungsprofil dafür wählen.",
  "transcoding.refusal.settingNotAtLevel": "{{field}} ist in dieser Stufe nicht verfügbar.",
  "transcoding.refusal.settingRequired": "{{field}} ist erforderlich.",
  "transcoding.refusal.tooManyWindows": "Ein Zeitplan kann höchstens {{max}} Zeitfenster enthalten.",
  "transcoding.refusal.unnamedSetting": "Eine Einstellung",
  "transcoding.refusal.windowTimeInvalid": "Zeitfenster {{window}} hat eine ungültige Start- oder Endzeit.",
  "transcoding.refusal.windowWithoutDays": "Für Zeitfenster {{window}} sind keine Tage ausgewählt.",
  "transcoding.refusal.workerAlreadyRevoked": "Dieser Worker ist bereits widerrufen.",
  "transcoding.refusal.workerLimitReached": "Sie können höchstens {{max}} Worker registrieren.",
  "transcoding.refusal.workerNameTaken": "Ein Worker mit diesem Namen existiert bereits.",
  "transcoding.refusal.workerNotFound": "Dieser Worker existiert nicht mehr.",
  "transcoding.health.scratchNotWritable": "Der Arbeitsordner hat den Schreibtest nicht bestanden.",
  "transcoding.health.scratchBelowFloor": "Der Arbeitsordner hat weniger freien Speicher, als der Worker braucht.",
  "transcoding.health.ffmpegMissing": "ffmpeg wurde nicht gefunden.",
  "transcoding.health.noUsableEncoder": "Das ffmpeg des Workers bietet keinen Encoder, den Scryer verwenden kann.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder": "Der Worker ist auf reine Hardware eingestellt, aber kein Hardware-Encoder hat seinen Test bestanden.",
  "transcoding.health.clockSkew": "Die Uhr des Workers weicht stärker von der Uhr von Scryer ab, als die Verbindung erlaubt.",
  "transcoding.health.sourceGuardUnavailable": "Der Worker konnte nicht absichern, wie ffmpeg Quelldateien liest, und nimmt daher keine Aufträge an.",
  "transcoding.health.ffmpegTooOld": "Das ffmpeg {{release}} des Workers ist älter als {{minimum}}, die älteste Version, die Scryer verwendet; er erhält daher keine Aufträge.",
  "transcoding.health.ffmpegReleaseUnknown": "Das ffmpeg des Workers meldet keine Versionsnummer. Scryer benötigt ffmpeg {{minimum}} oder neuer; der Worker erhält daher keine Aufträge.",
  "transcoding.workers.title": "Worker",
  "transcoding.workers.help": "Ein Worker ist ein Rechner, der ffmpeg-Kodierungen für Scryer ausführt. Registrieren Sie ihn hier und geben Sie ihm dann sein Token.",
  "transcoding.workers.empty": "Keine Worker registriert.",
  "transcoding.workers.register": "Worker registrieren",
  "transcoding.workers.registerHelp": "Benennen Sie den Worker. Scryer zeigt dann einmalig ein Token zum Verbinden an.",
  "transcoding.workers.tokenTitle": "Token für {{name}}",
  "transcoding.workers.tokenHelp": "Geben Sie dieses Token dem Worker, um ihn zu verbinden. Es wird nur jetzt angezeigt, funktioniert einmal und läuft ab, wenn es nicht verwendet wird.",
  "transcoding.workers.tokenExpires": "Token läuft ab: {{time}}",
  "transcoding.workers.lastSeen": "Zuletzt gesehen: {{time}}",
  "transcoding.workers.busy": "Kodiert",
  "transcoding.workers.idle": "Untätig",
  "transcoding.workers.takesNoJobs": "Erhält keine Aufträge",
  "transcoding.workers.rename": "Umbenennen",
  "transcoding.workers.revoke": "Widerrufen",
  "transcoding.workers.revokeTitle": "{{name}} widerrufen?",
  "transcoding.workers.revokeHelp": "Der Worker kann sich nicht mehr verbinden. Er bleibt in dieser Liste, bis Sie ihn entfernen.",
  "transcoding.workers.removeTitle": "{{name}} entfernen?",
  "transcoding.workers.removeHelp": "Der Worker verschwindet aus dieser Liste und kann sich nicht mehr verbinden.",
  "transcoding.workers.runtime": "Läuft als",
  "transcoding.workers.runtime.CONTAINER": "Container",
  "transcoding.workers.runtime.NATIVE": "Nativ",
  "transcoding.workers.runtime.UNKNOWN": "Unbekannt",
  "transcoding.workers.status.REVOKED": "Widerrufen",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Wartet auf Verbindung",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Token abgelaufen",
  "transcoding.workers.status.NEVER_CONNECTED": "Verbunden, noch nicht gemeldet",
  "transcoding.workers.status.SEEN": "Gemeldet",
  "transcoding.workers.system": "System",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}} ({{threads}} Threads)",
  "transcoding.workers.memory": "Arbeitsspeicher",
  "transcoding.workers.scratch": "Arbeitsbereich",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} frei von {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Gefunden",
  "transcoding.workers.ffmpegNotFound": "Nicht gefunden",
  "transcoding.workers.ffmpegNoRelease": "Keine Versionsnummer",
  "transcoding.workers.ffmpegSource.BUNDLED": "Mit dem Worker geliefert",
  "transcoding.workers.ffmpegSource.OPERATOR": "In den Worker-Einstellungen gewählt",
  "transcoding.workers.ffmpegSource.PATH": "Im Systempfad gefunden",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin-Build",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Herkunft unbekannt",
  "transcoding.workers.encoders": "Encoder",
  "transcoding.workers.hardwareEncoders": "Hardware-Encoder",
  "transcoding.workers.standing.current": "Aktuell",
  "transcoding.workers.standing.behind": "Update verfügbar: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Update verfügbar",
  "transcoding.workers.standing.refused": "Zu alt zum Verbinden; bitte aktualisieren",
  "transcoding.workers.standing.tooNew": "Zu neu für dieses Scryer; bitte Scryer aktualisieren",
  "transcoding.workers.standing.latestUnknown": "Neueste Version unbekannt",
};

export default de;

import type { LocaleDictionary } from "../types";

const de: LocaleDictionary = {
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Diese Prowlarr-Version wird nicht unterstützt. Prowlarr auf 2.0 oder neuer aktualisieren.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Dieser gesuchte Eintrag wurde nicht gefunden. Lade die Seite neu.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "Die Mindestverfügbarkeit muss announced, in_cinemas oder released sein.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG hat keine Metadaten für diesen Film geliefert.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Dieses Release ist nicht mehr in den Suchergebnissen. Starte die Suche erneut.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "Die SMG-ID muss eine positive Zahl sein.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "Die TVDB-ID muss eine Zahl sein.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Zum Löschen einer Einstellungsüberschreibung werden Bereich und Schlüssel der Einstellung benötigt.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Dieser Einstellungsschlüssel kommt in mehr als einer Kategorie vor.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Zum Lesen einer Einstellung werden Bereich und Schlüssel der Einstellung benötigt.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Zum Aktualisieren einer Einstellung werden Bereich und Schlüssel der Einstellung benötigt.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Die gespeicherten Remote-Pfadzuordnungen sind ungültig.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Für dieses Plugin läuft keine Installation.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Die WebAuthn-Abfrage wurde nicht gefunden.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "Die WebAuthn-Anmeldedaten wurden nicht gefunden.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Die Ergebnisse der Sonarr- oder Radarr-Importprüfung sind nicht mehr verfügbar. Starte die Prüfung erneut.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Eine manuelle Importzuordnung kann auf eine Episode oder einen verknüpften Film zeigen, nicht auf beides.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Eine manuelle Importzuordnung muss auf eine Episode oder einen verknüpften Film zeigen.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Die NZBGet-Aufräumdaten für diesen Download sind nicht mehr verfügbar.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Die Ergebnisse der Prowlarr-Importprüfung sind nicht mehr verfügbar. Starte die Prüfung erneut.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Die Indexer-Einstellungen müssen ein JSON-Objekt sein.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Das Indexer-Plugin deklariert mehr als ein Feld für die Verbindungs-URL.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Jeder verwaltete untergeordnete Indexer-Eintrag braucht einen Kindschlüssel.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "Die Basis-URL des Proxys ist ungültig. Gib eine vollständige URL mit unterstütztem Schema, Host und Port ein.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Die Schemata socks5h:// und socks4a:// lösen Namen am Proxy auf. Nutze socks5:// oder socks4://, um sie lokal aufzulösen.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Für diesen Medientyp gibt es keine Standardbibliothek.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Umbenennen ist für diesen Medientyp ausgeschaltet.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Die Dateien haben sich nach der Vorschau der Umbenennung geändert. Zeige die Vorschau erneut an.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Das Konto dieser Liste hat sich während der Anfrage geändert. Lade die Seite neu und versuche es erneut.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Keiner der übergeordneten Ordner des Wiederherstellungsziels existiert.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Keine Zieldatei passt zum Hash des vollständigen Inhalts der fehlenden Quelle.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Der Wiederherstellungsplan hat kein Ziel.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "Der Bibliotheksstamm für diese Wiederherstellung ist nicht mehr eingerichtet.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Sowohl die Quelle als auch das Ziel fehlen.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Dieser Stammordner ist kein eingerichteter Stamm der Bibliothek.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG hat keine Metadaten für diesen Film geliefert.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "Das Titelbild ist größer als die zulässige Höchstgröße.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Kein installiertes Benachrichtigungs-Plugin unterstützt diesen Kanaltyp.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND":
    "Der OAuth-Client wurde nicht gefunden.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "Der Parameter code_challenge muss ein gültiger S256-Wert in base64url sein.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "Der Parameter code_challenge_method muss S256 sein.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "Der Parameter code_verifier muss aus 43 bis 128 nicht reservierten Zeichen nach RFC 7636 bestehen.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "Der Parameter redirect_uri darf kein Fragment enthalten.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Diese redirect_uri ist für diesen OAuth-Client nicht erlaubt.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "Die catalog_version einer Plugin-Katalog-Weiterleitung muss größer als null sein.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Die Einstellungen des Download-Clients sind ungültig.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Dieses Plugin ist im Plugin-Katalog nicht verfügbar.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Dieses Plugin ist nicht mehr installiert.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Das offizielle NZBgeek-Plugin ist für die Umstellung vom integrierten Indexer nicht verfügbar.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND":
    "Dieses Plugin ist nicht installiert.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Die Einstellungen des Untertitelanbieters müssen ein JSON-Objekt sein.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Zum Ausschalten der ursprünglichen Regel wird eine Regel benötigt, von der kopiert wird.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Diese Mediendatei wurde beim Titel nicht gefunden.",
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
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "Die TOTP-Abfrage ist abgelaufen oder existiert nicht. Melde dich erneut an.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Ändere dein eigenes Passwort in deinem Profil, nicht in der Benutzerverwaltung.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Dieser Download-Client nutzt einen Proxy, den es nicht mehr gibt. Wähle einen anderen Proxy für ihn.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG hat keine Metadaten für diesen Film geliefert.",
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

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer kann keine Verbindung zum Metadaten-Gateway herstellen, da Ihre Systemuhr um mehr als 5 Minuten abweicht. Synchronisieren Sie Ihre Systemuhr und starten Sie Scryer neu.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd braucht einen API-Schlüssel oder einen Benutzernamen und ein Passwort.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "Die Basis-URL des Indexers ist ungültig.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Zum Aktualisieren der Indexer-Fähigkeiten wird seine Basis-URL benötigt.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Die Indexer-Einstellungen sind ungültig.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "Die NZBGet-Job-ID ist ungültig.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "Die NZBGet-Warteschlangen-ID ist ungültig.",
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
  "scoring.mandatoryRejection": "Pflichtanforderung nicht erfüllt",
  "scoring.finalScoreRejection": "Endpunktzahl abgelehnt",
  "settings.refFnBlockScore":
    "Gibt -10000 als Abzug zurück, den andere Punkte ausgleichen können",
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
  "label.refresh": "Aktualisieren",
  "label.refreshing": "Wird aktualisiert…",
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
  "label.actions": "Aktionen",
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
  "label.clear": "Leeren",
  "label.add": "Hinzufügen",
  "label.remove": "Entfernen",
  "label.yes": "Ja",
  "label.no": "Nein",
  "label.filter": "Filter",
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
  "label.testConnection": "Verbindung testen",
  "external.openOn": "Öffnen auf {{site}}",
  "label.unknown": "Unbekannt",
  "label.deleting": "Wird gelöscht…",
  "label.default": "Standard",
  "label.language": "Sprache",
  "label.unknownType": "Unbekannter Typ",
  "label.yearUnknown": "Jahr unbekannt",
  "label.noArt": "Kein Artwork",
  "color.magenta": "Magenta",
  "nav.dashboard": "Übersicht",
  "nav.movies": "Filme",
  "nav.series": "Serien",
  "nav.anime": "Anime",
  "nav.activity": "Aktivität",
  "nav.calendar": "Kalender",
  "nav.settings": "Einstellungen",
  "nav.library": "Bibliothek",
  "nav.import": "Import",
  "nav.requests": "Anfragen",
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
  "dashboard.storageUnavailable": "Belegung nicht verfügbar",
  "dashboard.storageUsage": "{{used}}/{{total}} TB",
  "dashboard.tagLow": "KNAPP",
  "dashboard.tagCrit": "KRIT",
  "dashboard.queueCount": "{{count}} aktiv",
  "dashboard.queueCountOne": "1 aktiv",
  "settings.profile": "Profil",
  "settings.general": "Allgemein",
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
  "settings.users": "Benutzer",
  "settings.indexers": "Indexer",
  "settings.indexerSearch": "Indexer-Suche",
  "settings.pluginBeta": "Beta",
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
  "settings.proxyFamilySolver": "Solver",
  "settings.proxyFamilyStandard": "Standard",
  "settings.proxyFamilyTunnel": "Tunnel",
  "settings.proxyFamilyOther": "Sonstige",
  "settings.proxyHealth": "Zustand",
  "settings.proxyLastError": "Letzter Fehler",
  "settings.proxyHealthHealthy": "In Ordnung",
  "settings.proxyHealthUnhealthy": "Gestört",
  "settings.proxyEmpty": "Keine Proxys konfiguriert.",
  "settings.proxyTest": "Testen",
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
  "jobs.startedAt": "Gestartet {{value}}",
  "jobs.completedAt": "Abgeschlossen {{value}}",
  "jobs.failedToTrigger": "Job konnte nicht gestartet werden",
  "jobs.column.name": "Name",
  "jobs.column.schedule": "Zeitplan",
  "jobs.column.nextRun": "Nächste Ausführung",
  "jobs.column.lastRun": "Letzte Ausführung",
  "jobs.column.status": "Status",
  "jobs.action.run": "Ausführen",
  "jobs.action.runNow": "Jetzt ausführen",
  "jobs.cancelSearchRequested":
    "Abbruch angefordert. Der aktuelle Suchschritt wird beendet, bevor die übrigen Schritte gestoppt werden.",
  "jobs.cancelSearchNotRunning": "Diese Suche läuft nicht mehr.",
  "jobs.cancelSearchFailed": "Die Suche konnte nicht abgebrochen werden.",
  "jobs.status.idle": "Inaktiv",
  "jobs.status.queued": "In Warteschlange",
  "jobs.status.discovering": "Erkennung läuft",
  "jobs.status.running": "Wird ausgeführt",
  "jobs.status.completed": "Abgeschlossen",
  "jobs.status.warning": "Warnung",
  "jobs.status.failed": "Fehlgeschlagen",
  "jobs.triggerSource.manual": "Manuell",
  "jobs.triggerSource.scheduledStartup": "Geplanter Start",
  "jobs.triggerSource.scheduledInterval": "Geplantes Intervall",
  "jobs.triggerSource.systemInternal": "Systemintern",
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
    "Löscht auch {{names}} mit seinen Dateien. Die Datei wird vom Datenträger entfernt.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Löscht auch die Filmdatei von {{names}}. Beide Titel bleiben erhalten.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · Dateien: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Sie können den Namen des anderen Titels nicht entfernen, daher kann nur der Name dieses Titels entfernt werden.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} Titel außerhalb dieser Auswahl",
  "settings.movieSettingsSaved": "Film-Einstellungen gespeichert.",
  "settings.seriesSettingsSaved": "Serien-Einstellungen gespeichert.",
  "settings.qualityProfileSection": "Qualitätsprofil",
  "settings.qualityProfileGlobalLabel": "Standard-Qualitätsprofil (global)",
  "settings.qualityProfileNameRequired":
    "Qualitätsprofilname ist erforderlich.",
  "settings.qualityProfileGlobalHelp":
    "Wird verwendet, wenn eine Kategorie dies nicht überschreibt.",
  "settings.qualityProfileOverrideLabel":
    "{{category}} Qualitätsüberschreibung",
  "settings.qualityProfileOverridesLabel":
    "Qualitätsprofil-Überschreibungen nach Kategorie",
  "settings.qualityProfileOverrideHelp":
    "Verwende 'Vererben', um auf den globalen Standard für diese Inhaltskategorie zurückzufallen.",
  "settings.qualityProfileInheritLabel": "Von global erben",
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
  "settings.acquisitionMaxScopesPerCycle": "Max. geprüfte Einträge pro Zyklus",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Obergrenze der Auswertung je Nachfüllzyklus. Die tatsächliche Anfragerate bestimmen die Indexer-Limits, nicht dieser Wert.",
  "settings.acquisitionReconvergeDays": "Erneut abgleichen nach (Tagen)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 deaktiviert (empfohlen): Konvergierte Einträge werden über RSS überwacht. Nur als Notfall-Nachprüfung aktivieren, wenn ein Feed nachweislich unvollständig ist.",
  "settings.delayProfileExisting": "Vorhandene Verzögerungsprofile",
  "settings.delayProfileNone":
    "Keine Verzögerungsprofile konfiguriert. Releases werden sofort abgerufen.",
  "settings.delayProfileCreate": "Profil erstellen",
  "settings.delayProfileEdit": "Profil bearbeiten",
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
  "settings.downloadClientCreate": "Download-Client speichern",
  "settings.downloadClientUpdate": "Download-Client aktualisieren",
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
  "settings.downloadClientSabnzbdNzbdavHelp":
    "For NzbDav, point SAB-compatible completed downloads at the mounted completed-symlinks path, make sure Scryer can read that mount locally, and add remote path mappings if NzbDav reports a different visible path.",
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
  "settings.indexerCategorySeries": "Series",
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
  "settings.renameTemplateLabel": "Umbenennungsvorlage",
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
  "settings.renameTokenTitle": "Titelname",
  "settings.renameTokenYear": "Erscheinungsjahr",
  "settings.renameTokenTitleWithYear":
    "Titelname gefolgt vom Jahr, das nur angehängt wird, wenn der Name nicht bereits damit endet",
  "settings.renameTokenTitleWithoutYear": "Titelname ohne ein Jahr am Ende",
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
  "settings.folderValidationUnknownToken":
    "Ordnervorlagen unterstützen {title}, {year} und externe ID-Token. Ungültiges Token: {{token}}",
  "settings.renameValidationEmpty": "Umbenennungsvorlage darf nicht leer sein",
  "settings.mediaSettingsSaved": "Medien-Einstellungen gespeichert.",
  "rename.previewButton": "Umbenennung Vorschau",
  "rename.previewing": "Vorschau…",
  "rename.applyButton": "Umbenennung anwenden",
  "rename.applying": "Wird angewendet…",
  "rename.currentPath": "Aktuell",
  "rename.proposedPath": "Vorgeschlagen",
  "rename.planSummary":
    "{{total}} Element(e), {{renamable}} umbenennbar, {{noop}} unverändert, {{conflicts}} Konflikte, {{errors}} Fehler",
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
  "settings.generalPlaceholder":
    "Sprache und andere globale Einstellungen konfigurieren.",
  "settings.historyRetentionTitle": "Aufbewahrung des Verlaufs",
  "settings.historyRetentionHelp":
    "Dadurch bleiben der benutzerseitige Verlauf und die Audit-Spur von Scryer erhalten. Änderungen werden beim nächsten Housekeeping-Lauf wirksam.",
  "settings.historyRetentionExternalHelp":
    "Die betriebliche Bereinigung für temporäre Akquisitionsdaten läuft weiterhin, und dies steuert nicht den Verlauf, der von SABnzbd, NZBGet oder Weaver aufbewahrt wird.",
  "settings.featuresHeader": "Funktionen",
  "settings.experimentalFeaturesLabel": "Experimentelle Funktionen aktivieren",
  "settings.experimentalFeaturesHelp":
    "Zeigt Funktionen, die für alle auf dieser Instanz noch fertiggestellt werden: das Verschieben von Titeln zwischen Bibliotheken und Stammverzeichnissen sowie Lebenszyklusregeln.",
  "settings.personalizedDiscoveryLabel": "Personalisierte Entdeckung",
  "settings.personalizedDiscoveryHelp":
    "Sendet eine Zusammenfassung Ihrer Bibliothek an das Metadaten-Gateway, damit die Entdeckung Titel auf Basis Ihres Bestands empfehlen kann. Deaktivieren Sie dies, um die Entdeckung auf öffentliche Feeds zu beschränken.",
  "settings.srrdbFilenameRecoveryLabel":
    "Verschleierte Dateinamen über srrdb.com wiederherstellen",
  "settings.srrdbFilenameRecoveryHelp":
    "Wenn ein automatischer Import aus SABnzbd oder NZBGet Videodateien mit verschleierten Namen enthält, sendet Scryer die CRC-32-Prüfsumme und die Größe jeder Datei an srrdb.com, einen Drittanbieterdienst, um den ursprünglichen Dateinamen nachzuschlagen. Sonst wird nichts über Ihre Bibliothek oder die Datei gesendet. Dateien auf der Festplatte werden niemals umbenannt.",
  "discovery.personalizedDisabled":
    "Die personalisierte Entdeckung ist für diese Instanz deaktiviert.",
  "discovery.section.fromYourWatchlist": "Von Ihrer Merkliste",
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
  "settings.historyRetentionValidation":
    "Die Anzahl der Tage für die Verlaufsaufbewahrung muss mindestens 1 sein, sofern der Verlauf nicht dauerhaft aufbewahrt wird.",
  "settings.languageChangeTitle": "Sprache ändern",
  "settings.languageChangeWarning":
    "Wenn Sie zu {{language}} wechseln, werden die Metadaten für alle Titel in Ihrer Bibliothek (Namen, Beschreibungen, Sortiertitel) in der neuen Sprache erneut heruntergeladen. Dies kann je nach Größe Ihrer Bibliothek mehrere Minuten dauern. Die Schnittstelle wird sich sofort ändern.",
  "settings.languageChangeConfirm": "Sprache ändern",
  "settings.metadataRehydrationStarted":
    "Metadaten-Rehydrierung gestartet. Die Titel werden im Hintergrund aktualisiert.",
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
  "search.monitorType.none": "Keine",
  "search.adding": "Wird hinzugefügt…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Series",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Metadatensuche",

  "toast.catalogAdded": "Zum Katalog hinzugefügt",
  "toast.catalogAddedAutoSearch": "Automatische Suche eingereiht.",
  "toast.viewInCatalog": "Im Katalog anzeigen",

  "label.back": "Zurück",
  "label.copy": "Kopieren",
  "label.copied": "Kopiert",
  "label.dismiss": "Ausblenden",
  "pwa.offline":
    "Du bist offline. Einige Funktionen sind möglicherweise nicht verfügbar.",
  "pwa.installApp": "Scryer installieren",
  "pwa.iosInstallHint":
    'Tippe auf das Teilen-Symbol und wähle "Zum Home-Bildschirm" zum Installieren.',
  "title.addAndQueue": "Hinzufügen und in Warteschlange",
  "title.addToCatalog": "Zum Katalog hinzufügen",
  "title.name": "Titelname",
  "title.namePlaceholder": "TVDB nach Titel durchsuchen",
  "title.facet": "Typ",
  "title.manageMovies": "Filme verwalten",
  "title.manageSeries": "Serien verwalten",
  "title.manageAnime": "Anime verwalten",
  "title.monitored": "Überwacht",
  "title.ended": "Beendet",
  "title.continuing": "Fortsetzung",
  "title.upcoming": "Bevorstehende",
  "title.backToFacet": "Zurück zu {{facet}}",
  "title.notFound": "Titel nicht gefunden.",
  "title.noPoster": "Kein Poster",
  "title.addedAt": "Hinzugefügt {{date}}",
  "title.monitorAction": "Überwachen",
  "title.unmonitorAction": "Nicht mehr überwachen",
  "title.filterPlaceholder": "Verwaltete Titel filtern",
  "title.loading": "Keine Daten geladen",
  "title.noManaged": "Keine Titel für diesen Bereich gefunden.",
  "title.statusTemplate": "{{count}} Titel geladen.",
  "title.contextPanelTitle": "Titeldetails",
  "title.contextForYouTitle": "Aus deiner Bibliothek empfohlen",
  "title.contextForYouTop": "Top",
  "title.contextForYouGenre": "Weil du {{genre}} magst",
  "title.contextForYouEmptyTitle": "Noch keine Empfehlungen",
  "title.contextForYouEmptyBody":
    "Füge Titel hinzu oder scanne sie, um diese Bibliotheksansicht aufzubauen.",
  "title.topBilledCast": "Hauptbesetzung",
  "title.dubCast": "Synchronbesetzung",
  "title.dubCastLanguage": "Sprache",
  "title.contextMoreLikeThis": "Ähnliche Titel",
  "title.contextAdded": "Hinzugefügt",
  "title.table.facet": "Typ",
  "title.table.monitored": "Überwacht",
  "title.table.qualityTier": "Qualität",
  "title.table.profile": "Profil",
  "title.table.episodes": "Folgen",
  "title.table.status": "Status",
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
  "title.seasonMonitored": "Staffel überwacht",
  "title.episodeMonitored": "Episode überwacht",
  "title.seriesMovieMonitored": "Serienfilm überwacht",
  "title.deleteFilesOnDisk": "Dateien auf der Festplatte löschen",
  "title.seasonsAndEpisodes": "Staffeln und Folgen",
  "title.noTrackedSeasons":
    "Für diese Serie werden noch keine Staffeln überwacht.",
  "title.fetchingData": "Daten werden geladen",
  "title.noFilesTracked": "Keine Dateien erfasst.",
  "title.noFilesTrackedHint":
    "Führe einen Bibliotheksscan aus, um Dateien auf dem Datenträger zu erkennen.",
  "title.configureRootFoldersHint":
    "Konfiguriere deine Root-Datenordner in den Bereichseinstellungen, bevor du diese Bibliothek scannst.",
  "title.configureRootFoldersButton": "Root-Datenordner konfigurieren",
  "title.descriptionUnavailable": "Keine Beschreibung verfügbar.",
  "title.canon": "Kanon",
  "title.mixed": "Gemischt",
  "title.specials": "Spezialfolgen",
  "title.seasonNumber": "Staffel {{number}}",
  "title.episodeRange": "Folgen {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} Folge",
  "title.episodeCountOther": "{{count}} Folgen",
  "title.noReleasesFound": "Keine Releases für {{name}} gefunden.",
  "title.searchNeedsDownloadClientTitle":
    "Suche erfordert einen Download-Client",
  "title.searchNeedsDownloadClientDescription":
    "Konfiguriere mindestens einen Download-Client, bevor du auf dieser Titelseite Suche oder interaktive Suche verwendest.",
  "title.searchNeedsDownloadClientAction": "Download-Clients öffnen",
  "title.qualityProfile": "Qualitätsprofil",
  "title.rootFolder": "Stammordner",
  "title.defaultRootFolder": "Standard ({{path}})",
  "title.inheritDefault": "Standard erben",
  "title.monitoredSection": "{{facet}} überwacht",
  "title.searchReleasesAction": "Search Releases",
  "title.queueLatest": "Neuestes abrufen",
  "search.addConfigRequiredAudio": "Erforderliche Audiosprache",
  "search.addConfigPreferredAudio": "Bevorzugte Audiosprache",
  "search.addConfigAudioChoose": "Sprachen wählen",
  "search.addConfigAudioRequireNone": "Keine verlangen",
  "title.preferredAudioLanguages": "Bevorzugte Audiosprachen",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Diese Audiosprache kennt Scryer nicht.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "Der Schlüssel für automatische Backups kann nicht gelöscht werden, solange automatische Backups eingeschaltet sind. Schalte automatische Backups zuerst aus.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Für diesen Medientyp gibt es keine Standardbibliothek.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "Die Standardverfügbarkeit für Filme muss announced, in_cinemas oder released sein.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Jeder Routing-Eintrag für Download-Clients muss einen Download-Client nennen.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Jeder Routing-Eintrag für Indexer muss einen Indexer nennen.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "„Specials und OVAs überwachen“ ist nur für Anime-Bibliotheken verfügbar.",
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
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Kein installiertes Untertitel-Plugin unterstützt diesen Anbietertyp.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Die Einstellungen des Untertitelanbieters müssen ein gültiges JSON-Objekt sein.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Dieser Untertitelanbieter ist nicht eingerichtet.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Die Audiosprache einer Route kennt Scryer nicht.",
  "requests.requestedAudioLanguages": "Angefragte Audiosprachen",
  "requests.requestedRequiredAudio": "Erforderlich: {{languages}}",
  "requests.requestedPreferredAudio": "Bevorzugt: {{languages}}",
  "title.requiredAudioLanguages": "Erforderliche Audiosprachen",
  "title.originalAudioLanguagePerTitle": "Originalsprache (pro Titel)",
  "title.requiredAudioLanguagesFacetInfo":
    "Diese Sprachen werden bei der Releaseauswahl und Importvalidierung für diesen Aspekt erzwungen.",
  "title.fixMatchHeading": "Metadatenübereinstimmung korrigieren",
  "title.fixMatchAction": "Übereinstimmung korrigieren",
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
  "pendingImports.title": "Ausstehende Importe",
  "pendingImports.description":
    "Lösen Sie nicht übereinstimmende Elemente auf der Festplatte für {{facet}} auf, indem Sie die richtige Metadatenübereinstimmung auswählen.",
  "pendingImports.loading": "Ausstehende Importe werden geladen…",
  "pendingImports.loadFailed":
    "Ausstehende Importe konnten nicht geladen werden.",
  "pendingImports.empty": "Für diese Facette sind keine Importe ausstehend.",
  "pendingImports.path": "Pfad",
  "pendingImports.searchPlaceholder": "Suchen Sie nach Metadatentiteln",
  "pendingImports.searching": "Metadaten werden durchsucht…",
  "pendingImports.searchFailed": "Metadaten konnten nicht durchsucht werden.",
  "pendingImports.noSearchResults":
    "Keine Metadaten-Übereinstimmungen gefunden.",
  "pendingImports.searchAction": "Suchen und abgleichen",
  "pendingImports.match": "Zuordnen",
  "pendingImports.resolveSuccess": "Ausstehender Import für {{name}} behoben.",
  "pendingImports.resolveFailed":
    "Ausstehender Import konnte nicht aufgelöst werden.",
  "pendingImports.prev": "Vorherige",
  "pendingImports.next": "Nächste",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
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
  "nzb.searchFailed": "Release-Suche fehlgeschlagen.",
  "nzb.queue": "Warteschlange",
  "nzb.queueAdditionalFile": "Als zusätzliche Datei",
  "nzb.noConsideredResults":
    "Keine Releases haben das Qualitätsprofil bestanden.",
  "nzb.showScoringLog": "Scoring-Log anzeigen",
  "nzb.hideScoringLog": "Scoring-Log ausblenden",
  "nzb.score": "Punktzahl",
  "nzb.size": "Größe",
  "nzb.scoringLog": "Scoring-Log",
  "nzb.total": "Gesamt",
  "media.posterAlt": "{{name}} Poster",
  "activity.history": "Verlauf",
  "activity.scryerSubmitted": "Von Scryer gesendet",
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
  "queue.state.importing": "Importing",
  "queue.state.importPending": "Import ausstehend",
  "queue.state.importBlocked": "Import blockiert",
  "queue.state.failed": "Fehlgeschlagen",
  "queue.state.ignored": "Ignoriert",
  "queue.state.unknown": "Unbekannt",
  "queue.manualImport": "Manueller Import",
  "queue.manualImporting": "Wird zur Warteschlange hinzugefügt…",
  "queue.transfer.copying": "Copying",
  "queue.transfer.extracting": "Extracting",
  "queue.transfer.finalizing": "Finalizing",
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
  "queue.assignTitleQueued": "Titel vergeben. Der Import wird neu bewertet.",
  "queue.assignTitleFailed": "Titel konnte nicht zugewiesen werden.",
  "queue.assignTitleBeforeImport":
    "Weisen Sie einen Titel zu, bevor Sie den manuellen Import starten.",
  "queue.ignore": "Ignorieren",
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
  "queue.pause": "Pausieren",
  "queue.pauseSuccess": "Download pausiert.",
  "queue.pauseFailed": "Download konnte nicht pausiert werden.",
  "queue.resume": "Fortsetzen",
  "queue.resumeSuccess": "Download fortgesetzt.",
  "queue.resumeFailed": "Download konnte nicht fortgesetzt werden.",
  "queue.deleting": "Wird gelöscht…",
  "queue.deleteQueued": "Entfernung aus dem Downloader eingereiht.",
  "queue.deleteFailed":
    "Download konnte nicht aus dem Downloader entfernt werden.",
  "queue.removeFromDownloader": "Aus dem Downloader entfernen",
  "queue.deleteConfirmTitle": "Aus dem Downloader entfernen",
  "queue.deleteConfirmDescription":
    "Diesen Download aus dem Downloader entfernen? Er wird ignoriert, sobald der Downloader die Entfernung bestätigt.",
  "queue.manualUnavailableForResult":
    "Manuelles Queueing ist für dieses Ergebnis nicht verfügbar.",
  "importHistory.retry": "Import erneut versuchen",
  "importHistory.retryHelp":
    "Prüft bereits heruntergeladene Dateien erneut anhand der aktuellen Zuordnung und des aktuellen Qualitätsprofils. Startet keinen neuen Download.",
  "importHistory.retryWithPassword": "Import mit Passwort erneut versuchen",
  "importHistory.passwordRequired": "Passwort erforderlich",
  "importHistory.passwordPlaceholder": "Archiv-Passwort",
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
  "settings.createUser": "Benutzer erstellen",
  "settings.username": "Benutzername",
  "settings.password": "Passwort",
  "settings.permissions": "Berechtigungen",
  "settings.noUsers": "Keine Benutzer geladen.",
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
  "settings.indexerUpdate": "Indexer aktualisieren",
  "settings.indexerCreate": "Indexer erstellen",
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
  "settings.rules": "Benutzerdefinierte Regeln",
  "settings.noRulesFound": "Keine benutzerdefinierten Regeln konfiguriert.",
  "settings.trashPacksTitle": "TRaSH-Guides-Locale-Pakete",
  "settings.trashPacksHelp":
    "Reine Bewertungspakete aus den TRaSH Guides. Wählen Sie ein Paket aus, um seine vordefinierte Locale-Richtlinie anzuwenden.",
  "settings.trashPackFrenchConflict":
    "„{{name}}“ ist bereits aktiviert. Zuerst deaktivieren, bevor ein anderes Französisch-Paket aktiviert wird.",
  "settings.ruleCreate": "Regel erstellen",
  "settings.ruleUpdate": "Regel aktualisieren",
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
  "settings.ruleLibraryCommunityEmpty":
    "Keine Community-Regelpakete verfügbar. Aktualisieren Sie die Plugin-Registrierung, um nach neuen Paketen zu suchen.",
  "settings.subtitles": "Untertitel",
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
  "settings.pp.timeoutLabel": "Timeout",
  "settings.pp.priority": "Priorität",
  "settings.pp.priorityHelp": "Die niedrigere Nummer wird zuerst ausgeführt.",
  "settings.pp.facets": "Gilt für",
  "settings.pp.debug": "Erfassen Sie die Skriptausgabe",
  "settings.pp.runHistory": "Laufverlauf",
  "settings.pp.noRuns": "Noch keine Hinrichtungen.",
  "settings.pp.outputNotCaptured":
    "Ausgabe nicht erfasst. Aktivieren Sie den Debug-Modus für dieses Skript, um die Ausgabe anzuzeigen.",
  "settings.pp.envHeading": "Umgebungsvariablen",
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
  "settings.pluginsRefresh": "Registry aktualisieren",
  "settings.pluginAutoUpdateEnabled":
    "Plugin-Patches automatisch aktualisieren",
  "settings.pluginAutoUpdateEnabledHelp":
    "Wenn aktiviert, aktualisiert der geplante Job „Plugin Catalog Refresh“ (oder dessen manuelle Ausführung) offizielle Plugins auf ihre neueste Patch-Version, z. B. 1.0.1 → 1.0.2, und installiert optimierte Builds der installierten Version, sofern eine verfügbar ist. Minor- und Major-Versionen bleiben in der Hand des Betreibers.",
  "settings.host": "Host",
  "settings.port": "Port",
  "settings.baseUrl": "Basis-URL",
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
  "settings.pluginOverride": "Override",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Update: v{{version}}",
  "settings.pluginUpgrade": "Auf v{{version}} aktualisieren",
  "settings.pluginOptimizedBuildAvailable": "Optimierter Build verfügbar",
  "settings.pluginInstallOptimizedBuild": "Optimierten Build installieren",
  "status.pluginInstalled": "Plugin '{{name}}' installiert.",
  "status.pluginInstallAlreadyInProgress":
    "Plugin '{{name}}' wird bereits installiert oder aktualisiert.",
  "status.pluginInstallFailedWithReason":
    "Failed to install plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "Plugin '{{name}}' wurde auf die integrierte Version zurückgesetzt.",
  "status.pluginUninstalled": "Plugin '{{name}}' deinstalliert.",
  "status.pluginUpgraded": "Plugin '{{name}}' auf v{{version}} aktualisiert.",
  "status.pluginAutoUpdateSettingsSaved":
    "Einstellung für automatische Plugin-Updates gespeichert.",
  "status.pluginToggled": "Plugin '{{name}}' {{state}}.",
  "form.indexerNamePlaceholder": "Mein Newznab-Indexer",
  "form.providerTypePlaceholder": "Anbietertyp",
  "form.apiKeyInputPlaceholder": "API-Schlüssel",
  "form.apiKeyStoredPlaceholder": "gespeichert (leer lassen um beizubehalten)",
  "form.usernamePlaceholder": "Benutzername",
  "form.passwordPlaceholder": "Passwort",
  "form.newPasswordPlaceholder": "Neues Passwort",
  "form.indexerValidation":
    "Name, Anbietertyp und Basis-URL sind erforderlich.",
  "qualityProfile.noProfilesFound": "Keine Profile gefunden.",
  "qualityProfile.editProfile": "Qualitätsprofil bearbeiten",
  "qualityProfile.profileNameLabel": "Profilname",
  "qualityProfile.qualityTiersAndArchival":
    "Qualitätsstufen und Archivierungsqualität",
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
  "mediaFile.pendingScan": "Scan ausstehend",
  "mediaFile.scanFailed": "Scan fehlgeschlagen",
  "mediaFile.primary": "Primär",
  "mediaFile.additional": "Zusätzlich",
  "mediaFile.makePrimary": "Als primär festlegen",
  "mediaFile.audioCount": "{{count}} Audio",
  "mediaFile.subtitleCount": "{{count}} Untertitel",
  "mediaFile.delete": "Datei löschen",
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
  "subtitle.providerUnavailableTitle": "Untertitel-Dienst nicht verfügbar",
  "subtitle.providerUnavailableBody":
    "Der Untertitel-Dienst ist für diese Datei derzeit nicht verfügbar.",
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
  "settings.monitorSpecialsLabel": "Specials und OVAs überwachen",
  "settings.monitorSpecialsDescription":
    "Spezial-Episoden und OVAs beim Hinzufügen von Anime automatisch überwachen",
  "settings.interSeasonMoviesLabel": "Inter-Saison-Filme",
  "settings.interSeasonMoviesDescription":
    "Narrative Einträge für kanonische Filme zwischen Staffeln erstellen",
  "settings.monitorFillerMoviesLabel": "Überwachen Sie Füllfilme",
  "settings.monitorFillerMoviesDescription":
    "Als Füllmaterial eingestufte Filme in die Download-Warteschlange aufnehmen",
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
  "settings.nfoWriteOnImportLabel": "NFO beim Import schreiben",
  "settings.nfoWriteOnImportDescription":
    "Kodi/Jellyfin/Emby-kompatible .nfo-Metadaten-Dateien neben importierten Medien schreiben; eine vorhandene .nfo-Datei wird nie überschrieben",
  "settings.plexmatchWriteOnImportLabel": ".plexmatch beim Import schreiben",
  "settings.plexmatchWriteOnImportDescription":
    "Plex-Hinweisdateien für genaue Serienzuordnung ohne Namensraten schreiben",
  "settings.minAvailabilityLabel": "Mindestverfügbarkeit",
  "settings.minAvailability.announced": "Angekündigt",
  "settings.minAvailability.in_cinemas": "Im Kino",
  "settings.minAvailability.released": "Veröffentlicht",
  "status.titleRequired": "Titel ist erforderlich.",
  "status.facetRequired": "Typ ist erforderlich.",
  "status.catalogAddSuccess": "{{name}} zum Katalog hinzugefügt.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} zum Katalog hinzugefügt. Automatische Suche eingereiht.",
  "status.queueSuccess": "{{name}} in Warteschlange gestellt",
  "status.primaryMovieFileUpdated": "Primäre Filmdatei aktualisiert",
  "status.queuedLatest": "Neuestes Release für {{name}} abgerufen",
  "status.nothingFound": "Keine Ergebnisse gefunden.",
  "status.searchingTvdb": 'Suche TVDB-Metadaten für "{{query}}".',
  "status.foundTvdb": "{{count}} TVDB-Ergebnis(se) gefunden.",
  "status.foundNzb": "{{count}} NZBGeek-Ergebnis(se) gefunden.",
  "status.renamePreviewGenerated":
    "Umbenennungs-Vorschau bereit: {{renamable}} von {{total}} Datei(en) kann/können umbenannt werden.",
  "status.releaseMissingCandidateToken":
    "Für die ausgewählte Veröffentlichung fehlt ein verifiziertes Candidate-Token.",
  "status.deleteCatalogConfirm":
    "{{name}} aus dem Katalog entfernen? Verwende die Option unten, um auch lokale Dateien zu löschen.",
  "status.titleMatchUpdated": "Aktualisierte Übereinstimmung für {{name}}.",
  "status.languageChanged": "Oberflächensprache auf {{language}} gesetzt.",
  "status.editingIndexer": "Indexer {{name}} bearbeiten",
  "status.editingDownloadClient": "Download-Client {{name}} bearbeiten",
  "status.deletingUser": "Benutzer {{name}} löschen?",
  "status.deletingUserListsWarning":
    "Die Listen, denen dieser Benutzer folgt, und ihr Synchronisierungsverlauf werden ebenfalls gelöscht.",
  "status.deletingIndexer": "Indexer {{name}} löschen?",
  "status.userRequired": "Benutzername und Passwort sind erforderlich.",
  "status.passwordRequired": "Passwort ist erforderlich.",
  "status.failedToCreate": "Erstellen des Elements fehlgeschlagen.",
  "status.failedToDelete": "Löschen des Elements fehlgeschlagen.",
  "status.failedToLoad": "Laden der Daten fehlgeschlagen.",
  "status.failedToUpdate": "Aktualisieren des Elements fehlgeschlagen.",
  "status.indexerCreated": "Indexer gespeichert.",
  "status.indexerUpdated": "Indexer aktualisiert.",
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
  "status.ruleCreated": "Regel gespeichert.",
  "status.ruleUpdated": "Regel aktualisiert.",
  "status.ruleDeleted": "Regel {{name}} gelöscht.",
  "status.ruleToggled": "Regel {{name}} {{state}}.",
  "status.editingRule": "Regel {{name}} bearbeiten",
  "status.deletingRule": "Regel {{name}} löschen?",
  "status.downloadClientCreated": "Download-Client gespeichert.",
  "status.downloadClientUpdated": "Download-Client aktualisiert.",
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
  "status.apiError": "Anfrage fehlgeschlagen",
  "user.created": "Benutzer {{name}} erstellt.",
  "user.permissionsUpdated": "Berechtigungen für {{name}} aktualisiert.",
  "user.passwordUpdated": "Passwort für {{name}} aktualisiert.",
  "profile.accountInfo": "Konto",
  "profile.changePassword": "Passwort ändern",
  "profile.currentPassword": "Aktuelles Passwort",
  "profile.newPassword": "Neues Passwort",
  "profile.confirmPassword": "Passwort bestätigen",
  "profile.passwordMismatch": "Passwörter stimmen nicht überein",
  "profile.passwordUpdated": "Passwort erfolgreich aktualisiert.",
  "auth.logoutButton": "Abmelden",
  "nav.wanted": "Gesucht",
  "wanted.title": "Gesuchte Elemente",
  "wanted.refreshing": "Wird aktualisiert…",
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
  "wanted.decision.qualityBlocked": "Durch Qualität blockiert",
  "wanted.decision.episodeAvailabilityBlocked":
    "Wartet auf Ausstrahlungstermin",
  "wanted.decision.upgradeRejected": "Upgrade abgelehnt",
  "wanted.decision.pendingDelay": "Verzögerung ausstehend",
  "wanted.decision.alreadyActive": "Bereits aktiv",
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
  "wanted.tabWanted": "Gesuchte Elemente",
  "wanted.tabCutoff": "Schwelle nicht erreicht",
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
  "settings.notificationChannelUpdate": "Kanal aktualisieren",
  "settings.notificationSubscriptionCreate": "Abonnement hinzufügen",
  "settings.notificationSubscriptionUpdate": "Abonnement aktualisieren",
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
    "Import Complete is the usual post-import Jellyfin / Silo scan trigger. Only Jellyfin / Silo events that can refresh the library are available here.",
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
  "pending.forceGrab": "Jetzt abrufen",
  "pending.dismiss": "Verwerfen",
  "pending.grabbed": "Release abgerufen.",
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
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Medienpfade",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Download-Client",
  "setup.stepIndexer": "Indexer",
  "setup.stepSummary": "Zusammenfassung",
  "setup.stepConnect": "Verbinden",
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
  "setup.mediaPathsTitle": "Wo sind deine Medien gespeichert?",
  "setup.mediaPathsDescription":
    "Lege die Stammordner fest, in denen Scryer deine Filme und Serien organisiert.",
  "setup.moviesPath": "Filmpfad",
  "setup.seriesPath": "Serienpfad",
  "setup.animePath": "Animepfad",
  "setup.optional": "(optional)",
  "setup.browse": "Durchsuchen",
  "setup.mediaPathNotReachable": "Noch nicht erreichbar",
  "setup.mediaPathsNotReachableWarning":
    "Einige Medienpfade sind noch nicht erreichbar. Sie wurden gespeichert und können später in den Einstellungen geändert werden.",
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
  "setup.apiKeyMasked":
    "Sonarr/Radarr verbirgt diesen API-Schlüssel. Gib ihn manuell ein, um den Import fortzusetzen:",
  "settings.runSetupWizard": "Einrichtungsassistenten starten",
  "history.title": "Verlauf",
  "history.empty": "Keine Verlaufsereignisse",
  "history.event": "Ereignis",
  "history.titleColumn": "Titel",
  "history.date": "Datum",
  "history.allEvents": "Alle Ereignisse",
  "history.grabbed": "Geholt",
  "history.downloadFailed": "Download fehlgeschlagen",
  "history.blocklisted": "Blockiert",
  "history.imported": "Importiert",
  "history.importFailed": "Import fehlgeschlagen",
  "history.importSkipped": "Import übersprungen",
  "history.importRejectedByRule": "Durch Regel abgelehnt",
  "history.downloadCompleted": "Heruntergeladen",
  "history.fileDeleted": "Gelöscht",
  "history.fileRestored": "Wiederhergestellt",
  "history.fileRenamed": "Umbenannt",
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
  "settings.recycleBin": "Papierkorb",
  "settings.recycleBinEnabled": "Papierkorb aktivieren",
  "settings.recycleBinEnabledHelp":
    "Gelöschte und ersetzte Mediendateien werden vor der endgültigen Entfernung in den Papierkorb verschoben.",
  "settings.recycleBinEnabledReadonly":
    "Der Papierkorbstatus wird von Benutzern verwaltet, die die Konfiguration verwalten dürfen.",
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
  "status.recycleBinSettingsSaved": "Papierkorbeinstellungen gespeichert.",
  "settings.recycleBinPathExistingItems":
    "Beim Ändern des Ordners werden bereits recycelte Elemente in den neuen Ordner verschoben. Ein Element, das nicht verschoben werden kann, bleibt im bisherigen Ordner und wird nach dem Speichern hier aufgeführt.",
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
  "settings.lifecycleRuleView": "Ansehen",
  "settings.lifecycleRuleViewTitle": "Integrierte Regel ansehen",
  "settings.lifecycleRuleSystemOwnedNote":
    "Diese Regel ist Teil von Scryer und kann nicht bearbeitet werden. Ihren Zustand legen Sie in der Regelliste fest.",
  "settings.lifecycleRuleGraceDays": "Karenztage",
  "settings.lifecycleRuleGraceDaysHelp":
    "Tage nach der ersten Übereinstimmung der Regel, bevor die Aktion ausgeführt würde (es werden noch keine Aktionen ausgeführt).",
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
  "settings.refLifecycleSeasonId": "ID der Staffel, über die entschieden wird.",
  "settings.refLifecycleEpisodeId":
    "ID der Episode, über die entschieden wird.",
  "settings.refLifecycleStorageRootId": "ID des eingerichteten Stammordners.",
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
  "move.destinationRootHelp":
    "Das Ändern des Ziels öffnet den Verschiebe-Ablauf, statt den Titel zu speichern.",
  "move.destinationNoSelection": "Es sind keine Titel ausgewählt.",
  "move.destinationMixedSourceLibraries":
    "Die Auswahl umfasst mehrere Bibliotheken; verschiebe jeweils nur eine Bibliothek.",
  "move.destinationCrossLibraryNotice":
    "Diese Titel verlassen ihre aktuelle Bibliothek und gehören danach zu {{library}}.",
  "move.destinationLibraryInMoveWorkflow":
    "Wähle eine andere Bibliothek im Verschiebe-Workflow, nachdem du ein Ziel-Stammverzeichnis gewählt hast.",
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
  "indexerSearch.health.skipped": "übersprungen",
  "indexerSearch.skipReason.indexerDisabled": "Indexer ist deaktiviert",
  "indexerSearch.skipReason.temporarilyDisabled": "Vorübergehend deaktiviert",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Vorübergehend deaktiviert bis {{time}}",
  "indexerSearch.skipReason.backedOff": "Pausiert nach wiederholten Fehlern",
  "indexerSearch.skipReason.backedOffUntil": "Pausiert bis {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Unterstützt keine Textsuche",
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
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Release-Details",
  "indexerSearch.detail.publishDate": "Veröffentlicht",
  "indexerSearch.detail.releaseGroup": "Release-Gruppe",
  "indexerSearch.detail.openOnIndexer": "Beim Indexer öffnen",
  "indexerSearch.detail.notAvailable": "Nicht gemeldet",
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
  "grabDialog.client": "Download-Client",
  "grabDialog.client.placeholder": "Download-Client wählen",
  "grabDialog.client.none": "Kein Download-Client ist aktiviert.",
  "grabDialog.importPath": "Importpfad",
  "grabDialog.importPath.clientDefault": "Standard des Download-Clients",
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
  "settings.requestDecisionHeld": "zurückgehalten",
  "search.keepFor": "Aufbewahren für",
  "search.keepForForever": "Für immer",
  "search.keepForDays": "{{count}} Tage",
  "search.keepForCustom": "Eine Anzahl Tage…",
  "search.keepForCustomLabel": "Tage der Aufbewahrung",
  "search.keepForHelp":
    "Wie lange Scryer diese Medien für Sie aufbewahrt. Nach Ablauf kann eine Lebenszyklusregel sie entfernen; „für immer“ läuft nie ab.",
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
    "No tags are defined yet. An administrator defines them in Settings > Tags.",
  "title.bulkAddTags": "Tags hinzufügen",
  "title.bulkRemoveTags": "Tags entfernen",
  "title.catalogFilters.themes": "Themen",
  "title.catalogFilters.selectThemes": "Themen auswählen...",
  "title.catalogFilters.userTags": "Tags",
  "title.catalogFilters.selectUserTags": "Tags auswählen...",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "Serienfilme",
  "settings.lifecycleActionAddTags": "Tags hinzufügen",
  "settings.lifecycleActionRemoveTags": "Tags entfernen",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Zum Entfernen markiert",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Caution: this template deletes the title and its files. It matches anything carrying the "remove" tag, after a week\'s grace, so tagging a title by hand is the whole trigger and untagging it inside the week calls the deletion off. Define "remove" in Settings > Tags first.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Zur Prüfung markieren",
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
    "Aus dem Spurnamen abgeleitet, da die Spur kein Sprachfeld hat.",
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
  "lists.exclusions.addHeading": "Titel ausschließen",
  "lists.exclusions.titleLabel": "Titel",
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
  "settings.refLifecycleWatcherUserId": "ID des Scryer-Benutzers.",
  "settings.refLifecycleWatchProgressUserId": "ID des Scryer-Benutzers.",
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
  "lists.tab.personal": "Persönlich",
  "lists.accounts.heading": "Deine Konten",
  "lists.accounts.copy":
    "Verbinde ein Konto, um deinen privaten Listen und Merkliste zu folgen. Nur du kannst deine Konten und persönlichen Listen sehen.",
  "lists.accounts.connect": "Verbinden",
  "lists.accounts.connected": "Verbunden",
  "lists.accounts.reconnect": "Erneut verbinden",
  "lists.accounts.waiting":
    "Schließe die Autorisierung im Anbieterfenster ab. Die Bestätigung wird automatisch geprüft.",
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
  "settings.refLifecycleFactsWatchedByAnyone":
    "Ob irgendjemand mit einem Konto auf einem verbundenen Medienserver den Eintrag abgespielt hat, mit Scryer verknüpft oder nicht; nennt niemanden",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Wann irgendjemand mit einem Konto auf einem verbundenen Medienserver den Eintrag zuletzt abgespielt hat",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True, wenn ein beliebiges Konto auf einem aktivierten Medienserver ihn abgespielt hat, unabhängig davon, ob das Konto mit einem Scryer-Benutzer verknüpft ist; bei Staffeln und Serien zählt jede ausgestrahlte Episode. Unbekannt mit Grund audience_not_read, bis eine Synchronisierung in den letzten 48 Stunden jedes Konto auf jeder aktivierten Verbindung gelesen hat, und mit den üblichen Gründen, wann immer Wiedergabe-Fakten unbekannt sind.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "RFC3339-Zeitstempel der letzten Wiedergabe durch ein beliebiges Konto; fehlt mit Grund never_watched, wenn niemand ihn abgespielt hat, und ist unbekannt mit Grund play_time_missing (episode_play_time_missing bei Staffeln und Serien), wenn eine Wiedergabe keine erfasste Zeit hat, oder audience_not_read, wenn nicht alle Konten gelesen wurden",
  "settings.lifecyclePreviewFacts": "Vom Regelwerk gelesene Fakten",
  "uiText.mON": "Überw.",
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
  "qualityProfile.decidedBy": "Entschieden durch: {{step}}",
  "qualityProfile.cutoffScore": "Cutoff-Score",
  "qualityProfile.cutoffScoreInfo":
    "Sobald die Datei auf der Festplatte diesen Score erreicht, sucht das Profil nicht mehr nach Upgrades. Leer lassen für keinen Cutoff-Score.",
  "qualityProfile.cutoffScorePlaceholder": "Kein Cutoff-Score",
  "qualityProfile.decisionStepDrag": "Ziehen, um {{value}} neu anzuordnen",
  "qualityProfile.decisionStepMoveUp": "{{value}} nach oben verschieben",
  "qualityProfile.decisionStepMoveDown": "{{value}} nach unten verschieben",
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
};

export default de;

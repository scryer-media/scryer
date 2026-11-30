import type { LocaleDictionary } from "../types";

const nl: LocaleDictionary = {
  "settings.defaultMonitorType": "Standaard monitoring voor nieuwe titels",
  "settings.defaultMonitorTypeHelp": "Beginselectie bij het toevoegen of aanvragen van een titel. Bestaande titels en lijstabonnementen blijven ongewijzigd.",
  "settings.libraryDefaultTitleTags": "Tags voor nieuwe titels",
  "settings.libraryDefaultTitleTagsHelp": "Toegevoegd aan elke titel die aan deze bibliotheek wordt toegevoegd, handmatig, vanuit een lijst of door een aanvraag goed te keuren. Titels die een bibliotheekscan vindt en titels die er al staan, blijven ongewijzigd.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Deze Prowlarr-versie wordt niet ondersteund. Werk Prowlarr bij naar 2.0 of nieuwer.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND": "De proxyconfiguratie is niet gevonden.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE": "Aan de downloadclient is een proxy toegewezen, maar de proxyopslag is niet gekoppeld.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND": "De herstelzoektaak is niet gevonden.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID": "De download-URL van de release is ongeldig.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED": "Niet-ondersteunde releasemarkering.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID": "Releasenaam en bron zijn vereist en moeten begrensd zijn.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED": "Een gekozen client vereist een releaseprotocol.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE": "De releasegrootte mag niet negatief zijn.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT": "De release-URL of de lijst met markeringen overschrijdt de invoerlimiet.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID": "De release-URL moet HTTP, HTTPS of een geldige magnet gebruiken.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED": "Een vervangend wachtwoord is vereist.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID": "De opgehaalde NZB-bytes zijn ongeldig.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND": "De gerouteerde downloadclient is niet gevonden.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED": "SABnzbd vereist een API-sleutel of gebruikersnaam en wachtwoord.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Dit gezochte item is niet gevonden. Vernieuw de pagina.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED": "De zoekende gebruiker is uitgeschakeld.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS": "De zoekende gebruiker bestaat niet meer.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE": "De zoekende gebruiker is niet beschikbaar.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID": "Ongeldig opgeslagen zoekfacet.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "Een zoekfacet is vereist.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED": "Niet-ondersteund zoekfacet.",
  "error.reason.ACQUISITION_SEARCH_RUNNING": "Er loopt al een verwervingszoekopdracht.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED": "Niet-ondersteunde versie van de opgeslagen zoekopdracht.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID": "Seizoen en aflevering moeten numerieke waarden bevatten.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED": "Seizoen en aflevering zijn vereist.",
  "error.reason.ACQUISITION_SEASON_INVALID": "Het seizoen moet een geheel getal zijn.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS": "Het onderwerp van de zoekopdracht naar een seizoenspakket heeft geen doorzoekbare titel of externe ID's.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Ongeldige seizoenswaarde.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT": "Er bestaat al een seedingprofiel met deze naam.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND": "Het seedingprofiel is niet gevonden.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT": "De gekozen bibliotheek is niet beschikbaar of niet compatibel met dit endpoint.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE": "Het gekozen seizoen past niet meer bij deze titel. Vernieuw de titel en probeer het opnieuw.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE": "Het onderwerp van de zoekopdracht naar een seriefilm heeft geen doorzoekbare titel.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE": "De inhoud overschrijdt de groottelimiet voor klaarzetten.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE": "Deze titel wordt verplaatst. Zoeken is beschikbaar zodra de verplaatsing klaar is.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "De titel is niet gevonden.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND": "De gekozen titel is niet gevonden.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS": "De titel heeft geen naam of externe ID's.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID": "De configuratie van de toegewezen transportproxy is ongeldig.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND": "Het gezochte item is niet gevonden.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID": "Ongeldig opgeslagen soort gezocht item.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID": "Ongeldige identiteit van de Weaver-taak.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Ongeldige Weaver-taak-id.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED": "Deze Weaver is te oud voor torrents. Werk Weaver bij om hem voor torrents te gebruiken.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS": "API-sleutels zijn beperkt tot gebruikers die systeeminstellingen beheren.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID": "Declaraties van ontwikkel-API-sleutels moeten unieke opzoek-ID's hebben.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID": "Ongeldige declaratie van een ontwikkel-API-sleutel.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY": "De opzoek-ID van de ontwikkel-API-sleutel botst met een door een gebruiker beheerde sleutel.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET": "De opzoek-ID van de ontwikkel-API-sleutel heeft een ander geheim.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST": "De eigenaar van de ontwikkel-API-sleutel bestaat niet.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS": "API-sleutels uit de omgeving worden beheerd door SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED": "De API-sleutel is verlopen of ingetrokken.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER": "Het label van de API-sleutel mag geen besturingstekens bevatten.",
  "error.reason.API_KEY_LABEL_REQUIRED": "Een label voor de API-sleutel is vereist.",
  "error.reason.API_KEY_LABEL_TOO_LONG": "Het label van de API-sleutel mag niet langer zijn dan 120 tekens.",
  "error.reason.API_KEY_OWNER_DISABLED": "De eigenaar van de API-sleutel is uitgeschakeld.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS": "De eigenaar van de API-sleutel bestaat niet meer.",
  "error.reason.API_KEY_VALUE_INVALID": "Ongeldige API-sleutel.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE": "De updatemelding van de applicatie is niet beschikbaar.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS": "Een bestaande applicatieback-up wordt niet overschreven.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE": "ExpectedTag komt niet overeen met de huidige updatemelding van de applicatie.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED": "ExpectedTag mag niet leeg zijn.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE": "ExpectedVersion komt niet overeen met de huidige updatemelding van de applicatie.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID": "ExpectedVersion moet nieuwer zijn dan de draaiende versie.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED": "ExpectedVersion mag niet leeg zijn.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE": "Deze installatie komt niet in aanmerking voor een applicatie-upgrade.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID": "Ongeldige digest van het installatieprogramma.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE": "Er is niet genoeg vrije ruimte voor de applicatie-upgrade.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING": "Er loopt al een upgradetaak voor de applicatie.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED": "Het upgradejournaal van de applicatie vermeldt een niet-ondersteunde fase.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED": "Het upgradejournaal van de applicatie gebruikt een niet-ondersteund schema.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE": "Er is geen updatemelding voor de applicatie beschikbaar.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY": "Het draaiende uitvoerbare bestand heeft geen bovenliggende map.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND": "De upgraderun van de applicatie is niet gevonden.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG": "De tag in het upgrademanifest komt niet overeen met expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION": "De versie in het upgrademanifest komt niet overeen met expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED": "Je hebt geen toestemming om deze actie uit te voeren.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED": "Je hebt geen toegang tot deze bibliotheek.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA": "Extra bestanden in de wachtrij zetten kan bestaande media niet vervangen.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET": "Extra bestanden in de wachtrij zetten ondersteunt nog geen collectiebereiken.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE": "Extra bestanden in de wachtrij zetten vereist een titel- of afleveringsbereik.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES": "Extra bestanden in de wachtrij zetten ondersteunt alleen titelbereiken en bereiken van één aflevering.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES": "Extra bestanden voor een titel in de wachtrij zetten ondersteunt alleen filmtitels.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED": "Zoeken naar de beste release wordt niet ondersteund voor collectiebereiken.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND": "Het item op de blokkeerlijst is niet gevonden.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED": "Het facet van een titel wijzigen wordt niet ondersteund, omdat titels niet tussen bibliotheken kunnen verhuizen.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED": "Geef minstens één collectieveld op.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED": "Een collectie-index is vereist.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "De collectie is niet gevonden.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "Een collectietype is vereist.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Onbekend collectietype.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG": "Een ingesteld kwaliteitsprofiel ontbreekt in de catalogus.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK": "Bevestiging van het verwijdervoorbeeld is vereist voordat bestanden op schijf worden verwijderd.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE": "Er staat al een download in de wachtrij voor deze titel.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED": "De gekozen downloadclient is uitgeschakeld.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST": "De gekozen downloadclient bestaat niet.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE": "De gekozen downloadclient komt niet in aanmerking.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED": "Geef minstens één afleveringsveld op.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER": "Bij de aflevering ontbreekt het afleveringsnummer.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER": "Bij de aflevering ontbreekt het seizoensnummer.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "De aflevering is niet gevonden.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON": "Zoeken naar afleveringen vereist een seizoen.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Een afleveringstype is vereist.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Onbekend afleveringstype.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE": "De bestaande download kan niet meer veilig worden vervangen.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE": "Deze externe id is al aan een andere titel toegewezen.",
  "error.reason.CATALOG_INDEXER_UNKNOWN": "Een van de gekozen indexers is onbekend.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND": "De interactieve releasezoekopdracht is niet gevonden.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "De bibliotheek is niet gevonden.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE": "Een tag staat zowel bij toevoegen als bij verwijderen; kies er één.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD": "Deze release is een magnetlink en heeft geen bestand om te downloaden.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING": "Er loopt al een verwijdering voor dit mediabestand.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "Het mediabestand is niet gevonden.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID": "De metadatataal moet eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces of rus zijn.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "De minimale beschikbaarheid moet announced, in_cinemas of released zijn.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES": "Minimale beschikbaarheid geldt alleen voor filmtitels.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE": "Er kunnen maximaal 50 releases tegelijk worden gedownload.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "De filmentiteit is niet gevonden.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG heeft geen metadata voor deze film teruggegeven.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE": "Zoeken naar films kan geen seizoen of aflevering bevatten.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH": "De filmtitel heeft geen canoniek mappad.",
  "error.reason.CATALOG_NOT_DEFINED_TAG": "Dit is geen gedefinieerde tag; een beheerder moet hem eerst in Instellingen toevoegen voordat hij kan worden toegepast.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED": "Er is geen kwaliteitsprofiel ingesteld; kies een globaal profiel, of een profiel voor een categorie, bibliotheek of titel.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE": "Deze release heeft geen bruikbare downloadbron.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG": "Een openstaande hernoeming verwijst naar een titeltag die niet meer bestaat.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES": "Een primair filmbestand kan alleen worden ingesteld voor filmtitels, seriefilmbestanden of afleveringsbestanden.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY": "Geef precies één van titel-id of zoekopdracht op.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED": "Selecteer minstens één release om te downloaden.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Deze release staat niet meer in de zoekresultaten. Zoek opnieuw.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "De release heeft geen protocol.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE": "De release heeft geen bruikbare downloadbron.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE": "De releasegrootte komt niet overeen met de ondertekende kandidaat.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY": "RootFolderId moet verwijzen naar een hoofdmap van de bibliotheek van de titel.",
  "error.reason.CATALOG_ROOT_REQUIRED": "De bibliotheek van de titel moet minstens één hoofdmap hebben.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "Een zoekopdracht is vereist.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER": "Het gekozen bestand staat buiten de canonieke filmmap van de titel.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT": "De gekozen releasebestanden overschrijden de downloadbundellimiet van 64 MiB.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE": "De seriefilm hoort niet bij de titel.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND": "De koppeling met de seriefilm is niet gevonden.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND": "De seriefilm is niet gevonden.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED": "Geef minstens één seriefilm op.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE": "Zoeken naar seriefilms kan geen seizoen of aflevering bevatten.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "De SMG-ID moet een positief getal zijn.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND": "SMG heeft geen serie voor deze titel.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID": "Ongeldige snapshot-JSON.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS": "De snapshottitel ontbreekt of is dubbelzinnig.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS": "De snapshottitel bestaat niet meer.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED": "Geef minstens één tag op om toe te voegen of te verwijderen.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA": "Titels van dit type hebben geen seriemetadata.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS": "Een titel kan maximaal 50 tags hebben; na deze wijziging zouden het er meer zijn.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED": "Niet-ondersteund titelfacet.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED": "Geef minstens één titelveld op.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED": "Een titelidentiteit is vereist.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Een titelnaam is vereist.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Geef minstens één titel op.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING": "Een titeltag is gewijzigd terwijl de hernoeming ervan nog openstond.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES": "Te veel gelijktijdige interactieve zoekopdrachten.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "De TVDB-ID moet een getal zijn.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED": "Een kandidaatovergang moet de verwachte statussen noemen.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED": "Het afronden van een actiestap in de levenscyclus moet een pogingsresultaat bevatten.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE": "De levenscyclusregel heeft al een actieve kandidaat voor de titel.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE": "De voortgang van een levenscyclusreeks accepteert maximaal 100 kandidaten per pagina.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID": "Een algemene levenscyclustaak moet in de status 'dispatching' beginnen.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED": "Bij de markering van een mislukte levenscyclusreeks ontbreekt de id van de mislukte stap.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED": "Geaccepteerde ontvangstbewijzen van levenscyclustaken vereisen een echte run-id van de taak.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL": "Het lidmaatschap van de levenscyclusreeks is definitief tot een bevestigde niet-match.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED": "Een overgang van een ontvangstbewijs van een levenscyclustaak moet de verwachte statussen noemen.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE": "De ontvangstbewijsprojectie van een levenscyclusreeks accepteert maximaal 700 stappen.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED": "Een opnieuw geprobeerde actiestap in de levenscyclus moet zijn poging ophogen.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY": "Deze levenscyclusregel heeft actieve kandidaten of actiegeschiedenis; schakel hem in plaats daarvan uit.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH": "De actiestap in de levenscyclus komt niet overeen met de opgeslagen reeksidentiteit.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID": "Het claimen van een actiestap in de levenscyclus moet een niet-negatieve lopende poging starten.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH": "De markering van een mislukte levenscyclusreeks behoudt het stapvoorvoegsel niet.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID": "Het claimen van een actiestap in de levenscyclus heeft een ongeldige doelidentiteit.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE": "Bij de markering van een geslaagde levenscyclusreeks ontbreekt volledig stapbewijs.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH": "De eindmarkering van de levenscyclus komt niet overeen met het opgeslagen stapbewijs.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH": "De eindmarkering van de levenscyclusreeks en de eindstatus van de kandidaat spreken elkaar tegen.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID": "De eindmarkering van de levenscyclusreeks heeft ongeldige verwachte stap-id's.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED": "De plugin is niet meer geïnstalleerd.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED": "Plugininstellingen vereisen een geïnstalleerde plugin.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED": "Een bereik is vereist om kwaliteitsprofielen te vervangen.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED": "Een bereik is vereist om kwaliteitsprofielen op te sommen.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE": "Gekopieerde regelsets moeten gewone gebruikersregels zijn.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH": "De regelset hoort niet bij het gevraagde pakket.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Een bereik en sleutel van de instelling zijn nodig om een instellingsoverschrijving te verwijderen.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Deze instellingssleutel bestaat in meer dan één categorie.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Een bereik en sleutel van de instelling zijn nodig om een instelling te lezen.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Een bereik en sleutel van de instelling zijn nodig om een instelling bij te werken.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY": "De waarde van de instelling mag niet leeg zijn.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND": "De configuratie van de ondertitelaanbieder is niet gevonden.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY": "Geef minstens één configuratieveld van de ondertitelaanbieder op.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "Onbekende instellingssleutel.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID": "De blobinhoud van de back-up is geen geldige base64.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING": "Bij de blobinhoud van de back-up ontbreken de base64-bytes.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED": "Een back-uprij bevat een niet-ondersteunde PostgreSQL-bytea-waarde.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID": "De herstelde database is niet door de controle van vreemde sleutels gekomen.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE": "Een back-uprij bevat een geheel getal buiten het i64-bereik van SQLite.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED": "Een back-uprij bevat een niet-ondersteunde numerieke waarde.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING": "Bij de back-uprij ontbreekt een verplichte kolom.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL": "De back-uprij bevat null in een verplichte kolom.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED": "Een back-uprij kon niet worden geïmporteerd.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Ongeldige back-uprij.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT": "De back-uprij moet een object zijn.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE": "Een back-uprij kon niet worden gelezen.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING": "De tabelinhoud ontbreekt in de back-up.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH": "De tabellen in de back-up komen niet overeen met de huidige herstelcatalogus.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK": "De back-uprij bevat een lege verplichte tijdstempel.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED": "De controle van de databasemigraties is mislukt; er staan migraties open.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED": "Herstellen vanuit een voorbereide back-upmap wordt alleen ondersteund voor PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY": "SCRYER_DB_PASSWORD_FILE bevatte geen wachtwoord.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE": "SCRYER_DB_PASSWORD_FILE kon niet worden gelezen.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED": "De datastore-URL voor PostgreSQL moet een databasenaam bevatten.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED": "De datastore-URL voor PostgreSQL moet een host bevatten.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID": "Het PostgreSQL-wachtwoord kon niet in de datastore-URL worden gezet.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED": "De PostgreSQL-datastore vereist SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE of een wachtwoord in de URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED": "De datastore-URL voor PostgreSQL moet een expliciete sslmode bevatten.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED": "De SSL-modus van PostgreSQL wordt niet ondersteund.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID": "De PostgreSQL-gebruikersnaam kon niet in de datastore-URL worden gezet.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED": "De PostgreSQL-datastore vereist SCRYER_DB_USER of een gebruikersnaam in de URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID": "De inhoud van een herstelde domeingebeurtenis kon niet worden gecodeerd.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED": "Een herstelde releaseverklaring kon niet worden gecomprimeerd.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID": "Een herstelde releaseverklaring kon niet worden gecodeerd.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL": "Een aanwezige herstelde releaseverklaring is als null gecodeerd.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID": "De herstelde waarde bevat ongeldige JSON.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "De opgeslagen externe koppelingen van mappen zijn ongeldig.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Er loopt geen installatie van deze plug-in.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "De WebAuthn-controle is niet gevonden.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "De WebAuthn-referentie is niet gevonden.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "De resultaten van de Sonarr- of Radarr-importcontrole zijn niet meer beschikbaar. Start de controle opnieuw.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Een handmatige importkoppeling kan naar een aflevering of naar een gekoppelde film wijzen, niet naar beide.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Een handmatige importkoppeling moet naar een aflevering of een gekoppelde film wijzen.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "De NZBGet-opruimgegevens voor deze download zijn niet meer beschikbaar.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "De resultaten van de Prowlarr-importcontrole zijn niet meer beschikbaar. Start de controle opnieuw.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "De indexerinstellingen moeten een JSON-object zijn.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "De indexerplug-in declareert meer dan één veld voor de verbindings-URL.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Elke beheerde onderliggende indexervermelding heeft een onderliggende sleutel nodig.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "De basis-URL van de proxy is ongeldig. Voer een volledige URL in met een ondersteund schema, een host en een poort.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "De schema's socks5h:// en socks4a:// zetten namen om bij de proxy. Gebruik socks5:// of socks4:// om ze lokaal om te zetten.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Dit mediatype heeft geen standaardbibliotheek.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Hernoemen staat uit voor dit mediatype.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "De bestanden zijn gewijzigd na het voorbeeld van de hernoeming. Bekijk het voorbeeld opnieuw.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Het account van deze lijst is tijdens het verzoek gewijzigd. Vernieuw de pagina en probeer het opnieuw.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Geen van de bovenliggende mappen van de herstelbestemming bestaat.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Geen enkel bestemmingsbestand komt overeen met de hash van de volledige inhoud van de ontbrekende bron.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Het herstelplan heeft geen bestemming.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "De bibliotheekmap voor dit herstel is niet meer ingesteld.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Zowel de bron als de bestemming ontbreken.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Deze hoofdmap is geen ingestelde hoofdmap van de bibliotheek.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG heeft geen metadata voor deze film teruggegeven.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "De titelafbeelding is groter dan de toegestane maximale grootte.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Geen enkele geïnstalleerde meldingsplug-in ondersteunt dit kanaaltype.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "De OAuth-client is niet gevonden.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "De parameter code_challenge moet een geldige S256-waarde in base64url zijn.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "De parameter code_challenge_method moet S256 zijn.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "De parameter code_verifier moet uit 43 tot 128 niet-gereserveerde tekens volgens RFC 7636 bestaan.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "De parameter redirect_uri mag geen fragment bevatten.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Deze redirect_uri is niet toegestaan voor deze OAuth-client.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "De catalog_version van een doorverwijzing in de plug-incatalogus moet groter dan nul zijn.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "De instellingen van de downloadclient zijn ongeldig.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Deze plug-in is niet beschikbaar in de plug-incatalogus.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Deze plug-in is niet meer geïnstalleerd.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "De officiële NZBgeek-plug-in is niet beschikbaar voor de migratie van de ingebouwde indexer.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND":
    "Deze plug-in is niet geïnstalleerd.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "De instellingen van de ondertitelaanbieder moeten een JSON-object zijn.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Voor het uitschakelen van de oorspronkelijke regel is een regel nodig om van te kopiëren.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Dit mediabestand is niet gevonden bij de titel.",
  "error.reason.STANDBY_NOT_FOUND":
    "Deze opgeslagen kandidaat bestaat niet meer.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Deze opgeslagen kandidaat is niet meer beschikbaar. Vernieuw de lijst en probeer het opnieuw.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "De opgeslagen release kon niet in de wachtrij worden gezet. Hij blijft beschikbaar om opnieuw te proberen.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Deze release staat op de blokkeerlijst van de titel. Verwijder hem van de blokkeerlijst om hem in de wachtrij te zetten.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Deze release staat al in de downloadwachtrij.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Er loopt al een andere zoekopdracht of wachtrijactie voor deze titel. Probeer het opnieuw zodra die klaar is.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "De TOTP-controle is verlopen of bestaat niet. Meld je opnieuw aan.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Wijzig je eigen wachtwoord in je profiel, niet in het gebruikersbeheer.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Deze downloadclient gebruikt een proxy die niet meer bestaat. Kies een andere proxy.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG heeft geen metadata voor deze film teruggegeven.",
  "wanted.downloadStandby": "Downloaden",
  "wanted.downloadStandbyLabel": "{{name}} downloaden",
  "wanted.standbyConflictTitle": "Downloads al bezig",
  "wanted.standbyConflictDescription":
    "Zet {{name}} naast deze downloads in de wachtrij, of annuleer ze en zet deze in plaats daarvan in de wachtrij.",
  "wanted.standbyQueue": "In wachtrij",
  "wanted.standbyQueuedRefreshFailed":
    "De release is in de wachtrij gezet, maar de lijst kon niet worden vernieuwd. Vernieuw de pagina om de huidige status te zien.",
  "wanted.standbyCancelAndQueue": "Annuleren en in wachtrij",
  "wanted.standbyQueuedCancelFailed":
    "De release is in de wachtrij gezet, maar {{count}} conflicterende download(s) konden niet worden geannuleerd en lopen nog.",
  "settings.oauthJellyfinCallbackCopied": "Jellyfin-callback-URL gekopieerd.",
  "settings.oauthClientIdCopied": "OAuth-client-ID gekopieerd.",
  "status.copyFailedSelected":
    "Kopiëren mislukt. De tekst is geselecteerd; druk op Ctrl+C of ⌘C.",
  "status.copyFailed":
    "Kopiëren mislukt: de browser weigerde toegang tot het klembord.",
  "pendingImports.conflict.returnToConflicts": "Terug naar mapconflicten",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED": "Deze maphernoeming zou een extra filmbestand buiten de titelmap achterlaten. Behoud de mapnaam of verplaats de titel met zijn extra bestanden voordat je hernoemt.",
  "pendingImports.conflict.taskMissing": "Deze oplostaak is niet meer beschikbaar. Bekijk Activiteit voor de locatiebewerkingen of sluit dit voortgangspaneel.",
  "pendingImports.conflict.hideProgress": "Voortgang verbergen",
  "pendingImports.conflict.showFiles": "Bestanden tonen",
  "pendingImports.conflict.sampledFiles": "Er wordt alleen een steekproef van paden getoond; de aantallen omvatten alle bestanden.",
  "pendingImports.conflict.ownershipHelp": "Deze titel is al eigenaar van {{folder}}. Bekijk een voorbeeld van Alles overnemen of Eén behouden om de mappen te regelen, of gebruik Match herstellen als deze map bij een andere titel hoort.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID": "Selecteer openstaande mapconflicten om op te lossen.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND": "Een geselecteerd conflict bestaat niet meer. Vernieuw de pagina.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED": "Dit conflict kan niet met deze werkwijze worden opgelost.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING": "Een bestand of map van het conflict bestaat niet meer. Herstel de toegang of scan de bibliotheek opnieuw.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY": "Een mappad van het conflict wijst naar een bestand in plaats van een map.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED": "Scryer heeft geen toestemming om een bestand of map van het conflict te lezen.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED": "Een bestand of map van het conflict kon niet worden gelezen. Controleer de toegang tot de opslag en vernieuw het voorbeeld.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED": "Het voorbeeld van het conflict kon niet worden voorbereid. Vernieuw het voorbeeld en controleer de serverlogs als het blijft mislukken.",
  "pendingImports.conflict.actionableCount": "{{failed}} kunnen niet worden opgelost en worden overgeslagen.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE": "Een map staat buiten de toegestane hoofdmappen of is niet veilig toegankelijk.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED": "Het eigendom van de map is gewijzigd. Vernieuw het voorbeeld.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING": "De media die nodig zijn om dit conflict op te lossen, ontbreken.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED": "Bestanden of het eigendom van mappen zijn gewijzigd. Vernieuw het voorbeeld voordat je het toepast.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED": "Bevestig de vermelde definitieve verwijderingen voordat je doorgaat.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED": "Een bestand is gewijzigd sinds het voorbeeld. Vernieuw het voorbeeld.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE": "De prullenbakbestemming is niet beschikbaar. Herstel de toegang en probeer het opnieuw.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS": "Een conflictmap bevat een film die een andere titel noemt. Verplaats elke film naar een eigen map en vernieuw daarna het voorbeeld.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA": "Deze titel is in delen gesplitst, dus één bestand behouden zou de andere verwijderen. Gebruik in plaats daarvan Alles overnemen.",
  "pendingImports.conflict.select": "Conflict selecteren",
  "pendingImports.conflict.adoptAll": "Alles overnemen",
  "pendingImports.conflict.keepOne": "Eén behouden",
  "pendingImports.conflict.title": "Mapconflicten oplossen",
  "pendingImports.conflict.policy": "Mediabeleid",
  "pendingImports.conflict.leftovers": "Resterende bestanden",
  "pendingImports.conflict.preserveAll": "Alle bestanden behouden",
  "pendingImports.conflict.mediaOnly": "Alleen mediabestanden behouden",
  "pendingImports.conflict.preview": "Voorbeeld vernieuwen",
  "pendingImports.conflict.sampled": "Dit is een steekproef. De aantallen omvatten de hele selectie.",
  "pendingImports.conflict.titleColumn": "Titel",
  "pendingImports.conflict.primary": "Primair bestand",
  "pendingImports.conflict.moveBytes": "Te verplaatsen",
  "pendingImports.conflict.recycleBytes": "Naar prullenbak",
  "pendingImports.conflict.leftoverFiles": "Resterende bestanden",
  "pendingImports.conflict.renamedFiles": "{{count}} hernoemd",
  "pendingImports.conflict.filesBytes": "{{count}} bestanden · {{bytes}}",
  "pendingImports.conflict.apply": "Oplossing toepassen",
  "pendingImports.conflict.permanentTitle": "Bestanden definitief verwijderen?",
  "pendingImports.conflict.permanentDescription": "Er is geen prullenbak ingesteld. De {{count}} bestanden uit het voorbeeld ({{bytes}}) worden definitief verwijderd. Dit kan niet ongedaan worden gemaakt.",
  "pendingImports.conflict.permanentConfirm": "Definitief verwijderen",
  "pendingImports.conflict.previewFailed": "Kon geen voorbeeld van deze conflicten maken. Probeer het opnieuw.",
  "pendingImports.conflict.applyFailed": "Kon het oplossen van conflicten niet starten. Vernieuw het voorbeeld en probeer het opnieuw.",
  "pendingImports.conflict.progress": "{{settled}} van {{total}} conflicten geregeld; {{failed}} mislukt.",
  "pendingImports.conflict.completed": "Oplossen voltooid: {{settled}} van {{total}} geregeld; {{failed}} mislukt.",
  "pendingImports.conflict.progressUnavailable": "De voortgang is tijdelijk niet beschikbaar. De achtergrondtaak kan doorgaan; bekijk Activiteit.",
  "pendingImports.conflict.operation": "Bewerking {{id}} bekijken",
  "pendingImports.conflict.selectPage": "Conflicten op deze pagina selecteren",
  "pendingImports.conflict.selected": "{{count}} geselecteerd",
  "pendingImports.conflict.selectedConflicts": "{{count}} zijn mapconflicten",
  "pendingImports.conflict.resolveSelected": "Selectie oplossen",
  "move.operationType.FOLDER_CONSOLIDATION": "Mappen samenvoegen",
  "move.operationType.FOLDER_KEEP_ONE": "Eén map behouden",
  "settings.copyVerificationTitle": "Kopieercontrole",
  "settings.copyVerificationScope": "Geldt voor imports uit de downloadclient en voor verplaatsingen van bibliotheken en hoofdmappen. Snel is de standaard. Kies Volledig als je verhuist van een schijf die je wilt wissen.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Het mediabestand kon niet worden geverifieerd en kan daarom geen bestaand bibliotheekbestand vervangen.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Deze afspeellijst of dit bijbehorende bestand moet worden gecontroleerd omdat het van andere bestanden kan afhangen.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Het mediabestand kon niet worden gelezen. Controleer de toegang tot de bron en probeer het opnieuw.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "De mediastructuur is ongeldig. Controleer het bronbestand voordat je het importeert.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "Het mediabestand is versleuteld en kon niet worden geverifieerd.",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE": "Dit bestand is als slecht gemarkeerd voor de titel en is daarom niet geïmporteerd.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED": "De slechte bestanden van de titel konden niet worden gecontroleerd, dus de import wacht op controle.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer kan geen verbinding maken met de metadatagateway omdat uw systeemklok meer dan 5 minuten afwijkt. Synchroniseer uw systeemklok en start Scryer opnieuw.",
  "initialAuth.title": "Toegang tot Scryer instellen",
  "initialAuth.description": "Kies voordat je verdergaat of deze instantie aanmelden vereist.",
  "initialAuth.choose": "Hoe krijgen mensen toegang tot Scryer?",
  "initialAuth.passwordMode": "Een beheerderswachtwoord vereisen",
  "initialAuth.noAuthMode": "Doorgaan zonder authenticatie",
  "initialAuth.environment": "Je opstartomgeving beperkt de beschikbare authenticatiemodus.",
  "initialAuth.admin": "Stel het wachtwoord voor admin in. Gebruik minstens {{minLength}} tekens.",
  "initialAuth.password": "Nieuw wachtwoord",
  "initialAuth.confirm": "Wachtwoord bevestigen",
  "initialAuth.mismatch": "De wachtwoorden komen niet overeen.",
  "initialAuth.acknowledge": "Ik begrijp dat iedereen die deze instantie zonder authenticatie kan bereiken, als beheerder kan handelen. Bestaande netwerkbeperkingen blijven gelden.",
  "initialAuth.networkHeading": "Wie kan Scryer bereiken?",
  "initialAuth.networkLocal": "Alleen deze computer",
  "initialAuth.networkLocalBody": "Bereikbaar via localhost.",
  "initialAuth.networkOther": "Andere computers kunnen met Scryer communiceren",
  "initialAuth.networkOtherBody": "Andere apparaten in je netwerk kunnen Scryer bereiken. Wordt van kracht na een herstart.",
  "initialAuth.networkContainer": "Netwerktoegang wordt bepaald door de poorten die je container publiceert.",
  "initialAuth.networkEnvironment": "Deze installatie legt het adres van Scryer vast met SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning": "Zonder authenticatie krijgt iedereen in je netwerk die Scryer kan bereiken volledige beheerderstoegang, en toegang zonder authenticatie vanaf andere computers is verouderd. Als andere computers Scryer moeten gebruiken, kies dan in plaats daarvan “Een beheerderswachtwoord vereisen”.",
  "initialAuth.restartTitle": "Scryer herstarten",
  "initialAuth.restartBody": "De installatie is opgeslagen. Andere computers kunnen Scryer bereiken nadat het is herstart.",
  "initialAuth.restartNow": "Nu herstarten",
  "initialAuth.restartLater": "Later herstarten",
  "initialAuth.restarting": "Scryer wordt herstart…",
  "initialAuth.restartUnreachable": "Scryer heeft 45 seconden niet geantwoord. Controleer de serveruitvoer en laad deze pagina daarna opnieuw.",
  "initialAuth.code": "Installatiecode",
  "initialAuth.codeHelp": "Je vindt de eenmalige code in de serverconsole of de uitvoer van de container of service. Open op desktop logs/console.log in de datamap van Scryer. Door Scryer te herstarten wordt de code vervangen.",
  "initialAuth.continue": "Wachtwoord opslaan en doorgaan",
  "initialAuth.continueWithout": "Geen authenticatie bevestigen en doorgaan",
  "initialAuth.saving": "Opslaan…",
  "initialAuth.loadFailed": "De status van de authenticatie-instelling kon niet worden geladen. Probeer het opnieuw om door te gaan.",
  "initialAuth.retry": "Opnieuw proberen",
  "initialAuth.saveFailed": "De authenticatie-instelling kon niet worden opgeslagen.",
  "initialAuth.required": "Voltooi de authenticatie-instelling voordat je verdergaat.",
  "initialAuth.alreadyCompleted": "De authenticatie-instelling is al voltooid. Vernieuw om door te gaan.",
  "initialAuth.replaceRequired": "Meld je aan met het tijdelijke beheerderswachtwoord en vervang het.",
  "initialAuth.invalidCode": "Voer de installatiecode in uit de serverconsole of, op desktop, uit logs/console.log in de datamap van Scryer.",
  "initialAuth.rateLimited": "Te veel onjuiste installatiecodes. Wacht een minuut en probeer het opnieuw.",
  "initialAuth.modeConflict": "Deze keuze botst met de opstartomgeving of het opgegeven wachtwoord.",
  "initialAuth.acknowledgeRequired": "Bevestig dat je zonder authenticatie wilt doorgaan.",
  "initialAuth.sessionExpired": "Deze tijdelijke sessie is verlopen. Meld je opnieuw aan om door te gaan.",
  "initialAuth.replacementTitle": "Kies een nieuw wachtwoord",
  "initialAuth.replacementDescription": "Bij het aanmelden is een tijdelijk beheerderswachtwoord gebruikt. Vervang het door een ander wachtwoord dat alleen jij kent.",
  "initialAuth.showPasswords": "Wachtwoorden tonen",
  "initialAuth.signOut": "Afmelden",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED": "Het externe account kon niet worden gekoppeld.",
  "error.reason.CATALOG_TAG_INVALID": "De titeltag is ongeldig.",
  "error.reason.NETWORK_BIND_HOST_INVALID": "Voer een IP-adres in, zoals 127.0.0.1 of 192.168.1.20, zonder poort.",
  "error.reason.NETWORK_BIND_ENV_PINNED": "SCRYER_BIND legt het adres van Scryer vast op deze installatie, dus het kan hier niet worden gewijzigd.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET": "Kies een adres of de standaard, niet beide.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED": "Scryer gebruikt deze netwerkinstelling al, dus een herstart is niet nodig.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE": "Scryer kan zichzelf hier niet herstarten. Herstart het op dezelfde manier als je het hebt gestart.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID": "De catalogus met vertragingsprofielen is ongeldig.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID": "Het beleid voor vertrouwde proxy's is ongeldig.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID": "Het seedingprofiel is ongeldig.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE": "De plugindescriptor is niet compatibel met deze SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID": "De plugindescriptor vraagt ongeldige hostrechten aan.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED": "API-sleutels worden niet ondersteund voor WebSocket-verbindingen.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED": "Bewijs van de Scryer-webclient is vereist voor WebSocket-toegang zonder authenticatie.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID": "Een toegestane hostnaam is ongeldig. Voer maximaal 64 hostnamen in zonder schema, poort of pad.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT": "Deze lijst mist de hostnaam die deze pagina gebruikt, dus opslaan zou deze pagina buitensluiten. Voeg die naam eerst toe.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY": "Voeg een vertrouwde proxy toe voordat je doorgestuurde adressen alleen van vertrouwde proxy's vertrouwt.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED": "Scryer is bereikt via een hostnaam die niet in de lijst met toegestane hostnamen staat.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN": "De artefact-URL verwijst naar een privé- of anderszins verboden bestemming.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE": "De host van het artefact kon niet worden opgezocht.",
  "error.reason.INDEXER_CATEGORY_MISMATCH": "De indexercategorie past niet bij het onderwerp van de release.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING": "Scene-ondertitels worden nog voorbereid",
  "importHistory.skipReason.ALREADY_IMPORTED": "Al geïmporteerd",
  "importHistory.skipReason.DUPLICATE_FILE": "Dubbel bestand",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED": "Geblokkeerd door een regel na het downloaden",
  "importHistory.skipReason.POLICY_MISMATCH": "Komt niet overeen met het importbeleid",
  "importHistory.skipReason.UNRESOLVED_IDENTITY": "De identiteit van de titel kon niet worden bepaald",
  "importHistory.skipReason.UNPARSEABLE_EPISODE": "De aflevering kon niet worden herkend",
  "importHistory.skipReason.NO_VIDEO_FILES": "Geen videobestanden gevonden",
  "importHistory.skipReason.UNWANTED_EXECUTABLES": "Download bevat ongewenste uitvoerbare bestanden",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "Download is nog bezig",
  "importHistory.skipReason.SOURCE_CHANGED": "Bron gewijzigd na inspectie",
  "importHistory.skipReason.SOURCE_UNAVAILABLE": "Bron is tijdelijk niet beschikbaar",
  "importHistory.skipReason.DISK_FULL": "Onvoldoende schijfruimte",
  "importHistory.skipReason.PERMISSION_DENIED": "Toegang geweigerd",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Wachtwoord voor archief vereist",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED": "Archiefuitpakker vereist",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT": "Uitpakken van archief duurde te lang",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED": "Uitpakken van archief is geblokkeerd tot je het opnieuw probeert",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT": "Titelmap vraagt aandacht",
  "error.reason.LIST_SOURCE_RATE_LIMITED": "De lijstaanbieder vroeg om minder verzoeken.",
  "error.reason.LIST_SOURCE_UNAVAILABLE": "De lijstaanbieder kon niet worden bereikt.",
  "error.reason.LIST_SOURCE_FAILED": "De aanbieder gaf geen leesbare lijst terug.",
  "error.fallback.accountSecurityVerificationFailed": "Verificatie van de accountbeveiliging is mislukt.",
  "error.fallback.connectedAppCouldNotBeRevoked": "Gekoppelde app kon niet worden ingetrokken.",
  "error.fallback.connectedAppsCouldNotBeLoaded": "Gekoppelde apps konden niet worden geladen.",
  "error.fallback.connectionFailed": "Verbinding mislukt",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart": "Verbinding gelukt, maar Prowlarr-detectie kon niet starten",
  "error.fallback.connectionTestFailed": "Verbindingstest mislukt",
  "error.fallback.embyConnectTestFailed": "Emby Connect-test mislukt",
  "error.fallback.failedToCompleteSetup": "Installatie voltooien mislukt",
  "error.fallback.failedToCreateLibrary": "Bibliotheek maken mislukt",
  "error.fallback.failedToFinalizeImport": "Import afronden mislukt",
  "error.fallback.failedToLoadImportActivity": "Importactiviteit laden mislukt.",
  "error.fallback.failedToLoadImportProgress": "Importvoortgang laden mislukt",
  "error.fallback.failedToLoadPreview": "Voorbeeld laden mislukt",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus": "Status van Prowlarr-detectie laden mislukt",
  "error.fallback.failedToLoadQueue": "Wachtrij laden mislukt.",
  "error.fallback.failedToLoadWarmupProgress": "Voortgang van de voorbereiding laden mislukt",
  "error.fallback.failedToRestartProwlarrDiscovery": "Prowlarr-detectie herstarten mislukt",
  "error.fallback.failedToSave": "Opslaan mislukt",
  "error.fallback.failedToUpdateFacetVisibility": "Bijwerken van de getoonde mediatypen mislukt.",
  "error.fallback.failedToUpdateSponsorPreference": "Sponsorvoorkeur bijwerken mislukt.",
  "error.fallback.importFailed": "Import mislukt",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain": "Het resultaat van het aanmaken is onzeker. Laad de OAuth-applicaties opnieuw voordat je het nogmaals probeert.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI": "Dit OAuth-verzoek heeft een ongeldige client of redirect-URI.",
  "error.fallback.unableToAuthorizeThisIntegration": "Kan deze integratie niet autoriseren.",
  "error.fallback.unableToCancelImport": "Kan de import niet annuleren.",
  "error.fallback.unableToCreateAPIKey": "Kan geen API-sleutel maken.",
  "error.fallback.unableToDeleteOAuthApplication": "Kan de OAuth-applicatie niet verwijderen.",
  "error.fallback.unableToLoadAPIKeys": "Kan de API-sleutels niet laden.",
  "error.fallback.unableToLoadOAuthApplications": "Kan de OAuth-applicaties niet laden.",
  "error.fallback.unableToRevokeAPIKey": "Kan de API-sleutel niet intrekken.",
  "error.fallback.unableToSaveOAuthApplication": "Kan de OAuth-applicatie niet opslaan.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING": "Er loopt al een andere zoekopdracht. Wacht tot die klaar is of annuleer hem voordat je deze zoekopdracht start.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED": "De doorverwijzingslus van het downloadartefact is uitgeput.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED": "Het downloadartefact overschreed de limiet voor doorverwijzingen.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP": "De doorverwijzing van het downloadartefact liep in een lus.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED": "Doorverwijzingen van downloadartefacten moeten HTTP(S)- of magnet-URL's gebruiken.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE": "Artefactdownload wordt niet ondersteund: er is geen resolver voor indexerartefacten gekoppeld.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE": "Automatisch zoeken vereist een titel.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM": "Automatisch zoeken vereist een titel en kan geen gezocht item selecteren.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE": "De bandbreedtelimiet moet nul of groter zijn.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID": "Een canonieke downloadinzending vereist een download-id.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "Client-id is vereist.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED": "Verbindingstests worden niet ondersteund voor dit type downloadclient.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID": "De doorverwijslocatie van het downloadartefact was ongeldig.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION": "De doorverwijzing van het downloadartefact had geen locatie.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED": "De release heeft geen downloadartefact om op te halen.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED": "De download-URL is opgezocht, maar het resultaat was geen NZB, magnet-URI of torrentbestand.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID": "De URL van het downloadartefact is ongeldig.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID": "De downloadclient heeft geen geldige basis-URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID": "Ongeldige configuratie-JSON van de downloadclient.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND": "De configuratie van de downloadclient is niet gevonden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd heeft een API-sleutel of een gebruikersnaam en wachtwoord nodig.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED": "De downloadclient is uitgeschakeld.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED": "Kan geen basis-URL uit de configuratie bepalen: host is vereist.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND": "Het item in de downloadclient is niet gevonden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND": "De downloadclient is niet gevonden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND": "Er is geen downloadclient van dit type ingesteld.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED": "Dit type downloadclient wordt niet ondersteund.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE": "De downloadclient ontbreekt of is uitgeschakeld.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY": "Geef minstens één configuratieveld van de downloadclient op.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN": "De URL mag geen ingesloten inloggegevens bevatten.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED": "De URL moet een host bevatten.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "Ongeldige URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED": "De URL moet http of https gebruiken.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE": "De HTTP-downloader vereist een absoluut pad voor de downloadmap.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY": "De downloadmap is geen map.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE": "De downloadmap is niet beschrijfbaar.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED": "De HTTP-downloader heeft een downloadmap nodig.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE": "De downloadmap is niet bereikbaar.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE": "Een download kan niet worden gepauzeerd.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE": "Een download kan niet worden hervat.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH": "De via de proxy gestuurde download-URL komt niet overeen met de toegewezen indexeroorsprong.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED": "De toegewezen proxy van de downloadclient is uitgeschakeld.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND": "De downloadproxy is niet gevonden.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE": "De gekozen downloadclient komt niet meer in aanmerking. Vernieuw de routering en probeer het opnieuw.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL": "De downloadbron moet een NZB-URL zijn.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED": "Een bronhint is vereist om een download in de wachtrij te zetten.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND": "De downloadinzending is niet gevonden.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "Ongeldige afleveringswaarde.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED": "Doorverwijzingen van downloadartefacten moeten HTTP(S)-URL's gebruiken.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED": "Deze download is al naar de HTTP-downloader gestuurd.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND": "De HTTP-download is niet gevonden.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE": "De wachtrij van de HTTP-downloader is niet beschrijfbaar.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE": "De wachtrij van de HTTP-downloader kan niet worden gelezen.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE": "Een instelling van de HTTP-downloader valt buiten het toegestane bereik.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED": "Niet-ondersteund facet voor zoeken op ID.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED": "Een artefactbron van de indexer is vereist.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "De basis-URL van de indexer is ongeldig.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Voor het vernieuwen van de mogelijkheden van de indexer is de basis-URL nodig.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED": "Het vernieuwen van de caps van de indexer kreeg de toegewezen proxy niet mee; directe verzending wordt geweigerd.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "De indexerinstellingen zijn ongeldig.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND": "De indexerconfiguratie is niet gevonden.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID": "Ongeldige cursor voor indexerfouten.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED": "De indexerkoppeling is gewijzigd; vernieuw de routering en probeer het opnieuw.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "De indexer is niet gevonden.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED": "Deze indexeraanbieder wordt niet ondersteund.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED": "De proxy is uitgeschakeld voor deze indexer.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND": "De indexerproxy is niet gevonden.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM": "De indexer gaf een ander item terug; verzenden wordt geweigerd.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE": "De indexer gaf een andere pagina terug; verzenden wordt geweigerd.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE": "Indexerroutering is niet beschikbaar.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE": "De indexerinstellingen zijn tijdens de validatie gewijzigd; laad opnieuw en probeer het nogmaals.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY": "Geef minstens één configuratieveld van de indexer op.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL": "Een magnet vereist het torrentprotocol.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT": "Het uitvoeren van een levenscycluszoekopdracht vereist een geaccepteerde ontvangstintentie.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID": "Het uitvoeren van een levenscycluszoekopdracht vereist een vooraf toegewezen run-id van de taak.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND": "De gematchte titel is niet gevonden.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING": "De bijbehorende afleveringen zijn gepauzeerd of worden al gedownload. Hervat de gepauzeerde verwerving of wacht tot de download klaar is.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT": "De routering staat geen ingeschakelde, compatibele downloadclient toe.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "De NZBGet-taak-ID is ongeldig.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED": "De instelling KeepHistory van NZBGet staat op 0, dus voltooide downloads worden verwijderd voordat Scryer ze kan importeren. Zet KeepHistory in NZBGet op minstens 1.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE": "NZBGet ondersteunt deze verzoeksignatuur niet.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "De NZBGet-wachtrij-ID is ongeldig.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED": "Deze NZBGet-versie is te oud. Scryer heeft NZBGet 12.0 of nieuwer nodig.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE": "Het opgehaalde NZB-artefact overschrijdt de groottelimiet.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED": "De compressie van de NZB-download wordt niet ondersteund; alleen gewone, gzip-, zlib- of zstd-NZB's kunnen worden klaargezet.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED": "De gecomprimeerde NZB-inhoud kon niet worden uitgepakt.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML": "De inhoud van de NZB-download leek geen XML te zijn.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID": "Het hoofdelement van de NZB-download moet <nzb> zijn.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED": "Het decoderen van de NZB-XML-tekst is mislukt.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT": "De inhoud van de NZB-download bevat inhoud buiten het hoofdelement.",
  "error.reason.ACQUISITION_NZB_XML_INVALID": "De inhoud van de NZB-download was geen geldige XML: onverwacht einde van het bestand.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID": "De uitvoernaam is geen gewone bestandsnaam.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED": "Taak-ID en vervangend wachtwoord zijn vereist.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE": "Verwerving is gepauzeerd voor inhoud die deze release dekt. Hervat die voordat je zoekt.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING": "Verwerving is gepauzeerd terwijl deze zoekopdracht wachtte. Hervat die voordat je zoekt.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED": "Prowlarr heeft de ingestelde inloggegevens geweigerd.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID": "De Prowlarr-configuratie is ongeldig.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED": "Bovenliggende Prowlarr-configuraties zijn alleen voor beheer; zoek via de gesynchroniseerde onderliggende indexers.",
  "httpRelease.refusal.detailsUnavailable":
    "De details van deze release zijn niet meer beschikbaar. Zoek opnieuw om hem op te halen.",
  "httpRelease.refusal.live":
    "Deze release is een livestream en kan niet worden gedownload.",
  "httpRelease.refusal.upcoming": "Deze release is nog niet gepubliceerd.",
  "httpRelease.refusal.removed":
    "Deze release is door de aanbieder verwijderd.",
  "httpRelease.refusal.unsupportedTransport":
    "Deze release wordt niet aangeboden in een vorm die de HTTP-downloader kan ophalen.",
  "httpRelease.refusal.separateTracks":
    "Deze release wordt alleen als losse audio- en videosporen aangeboden, die niet kunnen worden samengevoegd.",
  "httpRelease.refusal.noMediaResource":
    "Deze release heeft geen mediabestand om te downloaden.",
  "httpRelease.refusal.noSubtitleResource":
    "Voor deze release worden geen ondertitels in een gewenste taal aangeboden.",
  "titleDelete.refusal.selection": "Selecteer titels zonder duplicaten.",
  "titleDelete.refusal.busy": "Er wordt al een verwijdering uitgevoerd.",
  "titleDelete.refusal.preview":
    "Vernieuw het verwijdervoorbeeld en bevestig het.",
  "titleDelete.refusal.confirmation":
    "Typ DELETE om de verwijdering te bevestigen.",
  "titleDelete.refusal.boundary":
    "De titelmap moet binnen een bibliotheekhoofdmap liggen, niet de hoofdmap zelf zijn.",
  "titleDelete.refusal.ownership":
    "Het eigendom van de map kon niet worden vastgesteld. Bestanden zijn behouden.",
  "titleDelete.refusal.layout":
    "De map of inhoud kan niet veilig als één titel worden verwijderd.",
  "titleDelete.refusal.unavailable":
    "Een bibliotheekhoofdmap is niet beschikbaar. Herstel de toegang en bekijk een nieuw voorbeeld.",
  "titleDelete.refusal.outsideRoots":
    "Het bestandspad ligt buiten alle geconfigureerde bibliotheekhoofdmappen. Corrigeer de bibliotheekhoofdmappen of de titelmap en bekijk een nieuw voorbeeld.",
  "queue.attention.downloadPasswordRetry":
    "Een nieuwe wachtwoordpoging voor de download wacht op afstemming. Verwijder deze download als de client de taak niet meer heeft.",
  "titleDelete.refusal.recycle":
    "De titel is verwijderd, maar sommige prullenbakitems konden niet worden gewist.",
  "titleDelete.refusal.retry":
    "Het opschonen van de catalogus is mislukt. Bekijk een nieuw voorbeeld voordat je opnieuw probeert.",
  "settings.downloadClientHttpDownloadDir": "Downloadmap",
  "settings.downloadClientHttpDownloadDirHelp":
    "Waar voltooide bestanden en hun deelbestanden worden geschreven, zoals Scryer het pad ziet. Scryer bewaart de wachtrij van deze downloader in een map .scryer-http daarbinnen.",
  "settings.downloadClientHttpMaxConcurrentDownloads":
    "Gelijktijdige downloads",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Hoeveel releases tegelijk worden gedownload (1 tot 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Verbindingen per host",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Hoeveel downloads tegelijk van dezelfde server mogen halen (1 tot 8).",
  "settings.downloadClientHttpBandwidthLimit": "Bandbreedtelimiet (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Begrenst de download naar deze machine, gedeeld door alle downloads van deze client. Leeg of 0 betekent onbeperkt.",
  "settings.downloadClientTorboxApiKey": "API-token",
  "settings.downloadClientTorboxApiKeyHelp":
    "Het API-token van het TorBox-account.",
  "settings.downloadClientTorboxCachedOnly": "Alleen gecachet",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Downloads weigeren die TorBox nog niet in de cache heeft.",
  "httpRelease.refusal.filePathInvalid":
    "Een bestand in deze download heeft een pad dat niet in de downloadmap kan worden opgeslagen.",
  "httpRelease.refusal.tooManyFiles":
    "Deze download bevat meer bestanden dan één download mag bevatten.",
  "httpRelease.refusal.linkKeyInvalid":
    "Een bestand in deze download heeft geen bruikbare linkverwijzing.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Een bestand in deze download heeft een link nodig die deze downloader niet kan verkrijgen.",
  "httpRelease.refusal.linkRefused":
    "De server bleef de downloadlinks voor een bestand weigeren.",
  "httpRelease.refusal.linkUnavailable":
    "Er kwam geen downloadlink beschikbaar voor een bestand.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox heeft het API-token geweigerd.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "Het TorBox-abonnement bevat deze functie niet.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "Het TorBox-account heeft zijn limiet van actieve downloads bereikt.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "Het TorBox-account zit in een wachtperiode en accepteert nog geen nieuwe downloads.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "Het TorBox-account heeft zijn maandelijkse downloadlimiet bereikt.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "De limiet per uur voor nieuwe TorBox-downloads is bereikt.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Deze download is groter dan het TorBox-abonnement toestaat.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox heeft deze download niet in de cache, en deze client accepteert alleen gecachete downloads.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox kon de torrent niet lezen.",
  "error.reason.TORBOX_INVALID_NZB": "De NZB kon niet worden gelezen.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "Deze download staat al in het TorBox-account.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox heeft dit item niet.",
  "error.reason.TORBOX_LINK_OFFLINE": "De TorBox-downloadlink is offline.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox beperkt hoe vaak het verzoeken accepteert.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox is niet beschikbaar.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox heeft een bestand in deze download als geïnfecteerd gemarkeerd.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox biedt een bestand in deze download alleen als zip-archief aan.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Deze TorBox-download bevat geen videobestand.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox meldt dat deze download is mislukt.",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox heeft deze download niet meer.",
  "error.reason.TORBOX_STALLED": "Deze download staat stil bij TorBox.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "De bestandsnamen in deze TorBox-download kunnen op dit systeem niet worden opgeslagen.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Deze release heeft geen magnetlink, torrentbestand of NZB om naar TorBox te sturen.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox ondersteunt deze actie niet voor deze download.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Deze TorBox-client heeft zo'n download niet.",
  "error.reason.TORBOX_TOKEN_REQUIRED":
    "De TorBox-client heeft geen API-token.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "Het TorBox-account bevat meer items dan Scryer controleert voor een nieuwe download. Verwijder enkele items in TorBox.",
  "settings.publicUrlTitle": "Openbare URL",
  "settings.publicUrlHelp":
    "Het adres waarmee mensen en diensten Scryer bereiken, zoals https://scryer.example.com. Accountkoppeling en OAuth gebruiken een wijziging meteen; passkeys pas nadat Scryer opnieuw is gestart.",
  "settings.publicUrlLabel": "Openbare URL",
  "settings.publicUrlEnvironmentLocked":
    "Ingesteld door SCRYER_PUBLIC_URL. Wijzig de omgevingsvariabele om dit aan te passen.",
  "settings.publicUrlInvalid":
    "De ingestelde openbare URL is ongeldig en wordt niet gebruikt: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Voer een absolute http- of https-URL in, zoals https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "De openbare URL moet één host noemen, geen jokerteken.",
  "settings.publicUrlError.credentials":
    "De openbare URL mag geen gebruikersnaam of wachtwoord bevatten.",
  "settings.publicUrlError.query_or_fragment":
    "De openbare URL mag geen querystring of fragment bevatten.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer wordt vanaf de root aangeboden, dus de openbare URL mag geen pad bevatten.",
  "settings.publicUrlError.path_mismatch":
    "Het pad van de openbare URL moet leeg zijn of overeenkomen met het basispad van Scryer.",
  "settings.publicUrlError.environment_locked":
    "De openbare URL wordt ingesteld door SCRYER_PUBLIC_URL en kan hier niet worden gewijzigd.",
  "settings.publicUrlError.save_and_reset":
    "Sla een openbare URL op of wis hem, niet allebei.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Door deze wijziging werken geregistreerde passkeys niet meer. Bevestig om op te slaan.",
  "settings.publicUrlPasskeyRestart":
    "Passkeys nemen een gewijzigde openbare URL over nadat Scryer opnieuw is gestart.",
  "settings.publicUrlClear": "Openbare URL wissen",
  "settings.publicUrlSaved": "Openbare URL opgeslagen.",
  "settings.publicUrlLoadError": "Kan de openbare URL niet laden.",
  "settings.publicUrlSaveError": "Kan de openbare URL niet opslaan.",
  "settings.publicUrlEffectiveValues": "Effectieve waarden",
  "settings.publicUrlColumnSetting": "Instelling",
  "settings.publicUrlColumnValue": "Waarde",
  "settings.publicUrlColumnSource": "Bron",
  "settings.publicUrlEffective": "Openbare URL",
  "settings.publicUrlBasePath": "Basispad",
  "settings.publicUrlBindAddress": "Bindadres",
  "settings.publicUrlTrustedProxies": "Vertrouwde proxy's",
  "settings.publicUrlPasskeyRpId": "Relying-party-ID voor passkeys",
  "settings.publicUrlPasskeyRpOrigin": "Passkey-oorsprong",
  "settings.publicUrlNotSet": "Niet ingesteld",
  "settings.publicUrlSourceEnvironment": "Omgeving",
  "settings.publicUrlSourceSettings": "Opgeslagen instellingen",
  "settings.publicUrlSourceDefault": "Standaard",
  "settings.publicUrlSourcePublicUrl": "Openbare URL",
  "settings.publicUrlPasskeyWarningTitle":
    "Bestaande passkeys werken niet meer",
  "settings.publicUrlPasskeyWarningChanged":
    "Er zijn passkeys geregistreerd voor {{rpId}}. Na de volgende herstart gaan passkeys naar {{nextRpId}} en kan geen bestaande passkey meer inloggen.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Er zijn passkeys geregistreerd voor {{rpId}}. Deze openbare URL ondersteunt geen passkeys (daarvoor is een https-domeinnaam of localhost nodig), dus na de volgende herstart worden passkeys uitgeschakeld en kan geen bestaande passkey meer inloggen.",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}} gebruikers hebben passkeys. {{passkeyOnly}} van hen hebben geen authenticator-app als tweede factor en worden buitengesloten: ze kunnen pas weer inloggen als hun factoren zijn gereset.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer kon de geregistreerde passkeys niet tellen; ga ervan uit dat sommige gebruikers worden buitengesloten.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Om de toegang te herstellen kan een beheerder die nog kan inloggen {{users}} openen en {{reset}} gebruiken voor elke buitengesloten gebruiker; of zet de openbare URL terug en start Scryer opnieuw; of start Scryer met SCRYER_RECOVERY_ADMIN_PASSWORD om als herstelbeheerder in te loggen.",
  "settings.publicUrlPasskeyWarningConfirm": "Toch opslaan",
  "label.ready": "Klaar",
  "label.moreInfo": "Meer informatie",
  "label.search": "Zoeken",
  "label.autoSearch": "Automatisch zoeken",
  "label.interactiveSearch": "Interactief zoeken",
  "label.interactive": "Interactief",
  "label.searching": "Zoeken",
  "help.autoSearchTooltip":
    "Zoek automatisch en plaats de nieuwste passende release in de wachtrij voor dit item.",
  "help.interactiveSearchTooltip":
    "Zoek nu naar dit item en open de releasekiezer om te kiezen wat je in de wachtrij zet.",
  "series.searchSeason": "Zoek naar seizoenspakket",
  "help.seasonSearchTooltip":
    "Zoek indexers af naar een seizoenspakket-release voor dit seizoen.",
  "label.refresh": "Vernieuwen",
  "label.refreshing": "Vernieuwen…",
  "label.save": "Opslaan",
  "label.saving": "Opslaan…",
  "label.loading": "Laden…",
  "label.moveUp": "Omhoog",
  "label.moveDown": "Omlaag",
  "label.update": "Bijwerken",
  "label.name": "Naam",
  "label.load": "Laden",
  "label.edit": "Bewerken",
  "label.delete": "Verwijderen",
  "label.actions": "Acties",
  "label.create": "Aanmaken",
  "label.cancel": "Annuleren",
  "folderBrowser.selectPath": "Pad selecteren",
  "folderBrowser.go": "Ga",
  "folderBrowser.descriptionFileOrFolder":
    "Blader door paden op de Scryer-host en selecteer een bestand of map.",
  "folderBrowser.descriptionFile":
    "Blader door paden op de Scryer-host en selecteer een bestand.",
  "folderBrowser.descriptionFolder":
    "Blader door paden op de Scryer-host en selecteer een map.",
  "folderBrowser.loading": "Mappen laden",
  "folderBrowser.emptyFilesAndFolders": "Geen bestanden of submappen",
  "folderBrowser.emptyFolders": "Geen submappen",
  "folderBrowser.error": "Kan pad niet doorbladeren.",
  "folderBrowser.browseRoot": "Blader door /",
  "folderBrowser.selectFolder": "Map selecteren",
  "folderBrowser.newFolder": "Nieuwe map",
  "folderBrowser.newFolderName": "Mapnaam",
  "folderBrowser.create": "Maken",
  "folderBrowser.newFolderFailed": "De map kon niet worden gemaakt.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Voer een mapnaam in.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Deze naam is gereserveerd en kan niet voor een map worden gebruikt.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Mapnamen mogen geen / \\ : * ? " < > | of besturingstekens bevatten.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Mapnamen mogen niet op een punt eindigen.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Mapnamen mogen niet met een punt beginnen, want dan zou de map verborgen zijn.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "Deze naam is te lang voor deze schijf.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Deze schijf accepteert deze naam niet. Probeer een eenvoudigere naam.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE": "Kies een absoluut mappad.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "De huidige map bestaat niet meer of is niet bereikbaar.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "Het huidige pad is een bestand, geen map.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Hier staat al een bestand of map met deze naam. Sommige schijven maken geen onderscheid tussen hoofdletters en kleine letters.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer mag hier geen mappen maken. Controleer de rechten van de map voor de gebruiker waaronder Scryer draait (PUID en PGID in Docker).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Deze schijf is alleen-lezen. Draait Scryer in Docker, controleer dan of het volume niet alleen-lezen (:ro) is gekoppeld.",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "De schijf is vol of het opslagquotum is op.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Deze map bevat al zoveel submappen als de schijf toestaat.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "Op deze locatie kunnen geen mappen worden gemaakt.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "De schijf of netwerkshare reageert niet. Controleer of die verbonden en gekoppeld is.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer kon de map niet maken. Het serverlogboek bevat de details.",
  "label.discard": "Wijzigingen negeren",
  "label.clear": "Wissen",
  "label.add": "Toevoegen",
  "label.remove": "Verwijderen",
  "label.yes": "Ja",
  "label.no": "Nee",
  "label.filter": "Filter",
  "label.filters": "Filters",
  "label.enabled": "Ingeschakeld",
  "label.disabled": "Uitgeschakeld",
  "label.createEnabled": "Ingeschakeld aanmaken",
  "label.createDisabled": "Uitgeschakeld aanmaken",
  "unit.seconds": "seconden",
  "label.enable": "Inschakelen",
  "label.disable": "Uitschakelen",
  "label.version": "Versie",
  "label.type": "Type",
  "label.title": "Titel",
  "label.status": "Status",
  "label.testConnection": "Verbinding testen",
  "external.openOn": "Openen op {{site}}",
  "label.unknown": "Onbekend",
  "label.multiEpisodePack": "Afleveringenbundel",
  "label.multiEpisodePackHint":
    "Deze release bevat meer dan de aflevering waarnaar je zocht.",
  "label.unchanged": "Ongewijzigd",
  "label.deleting": "Verwijderen…",
  "label.default": "standaard",
  "label.language": "Taal",
  "label.movies": "Films",
  "label.series": "Series",
  "label.anime": "Anime",
  "label.unknownType": "onbekend type",
  "label.yearUnknown": "jaar onbekend",
  "label.noArt": "geen artwork",
  "label.none": "Geen",

  "nav.dashboard": "Dashboard",
  "nav.movies": "Films",
  "nav.series": "Series",
  "nav.anime": "Anime",
  "nav.discovery": "Ontdekken",
  "nav.activity": "Activiteit",
  "nav.calendar": "Kalender",
  "nav.settings": "Instellingen",
  "nav.library": "Bibliotheek",
  "nav.catalog": "Catalogus",
  "nav.import": "Importeren",
  "nav.logs": "Logs",
  "nav.serviceLogs": "Servicelogs",
  "nav.auditLogs": "Auditlogs",
  "nav.users": "Gebruikers",
  "nav.securityAccess": "Beveiliging & toegang",
  "nav.mobileTitle": "Scryer-navigatie",
  "nav.mobileDescription": "Primaire Scryer-navigatie",
  "nav.mobileTrigger": "Navigatie openen",
  "nav.group.overview": "Overzicht",
  "nav.group.catalogs": "Catalogi",
  "nav.group.discover": "Ontdekken",
  "nav.group.requests": "Aanvragen",
  "nav.group.automation": "Automatisering",
  "nav.group.integrations": "Integraties",
  "nav.group.system": "Systeem",
  "nav.group.more": "Meer",

  "dashboard.commandDescription": "Operationeel overzicht",
  "dashboard.greetingMorning": "Goedemorgen, {{name}}",
  "dashboard.greetingAfternoon": "Goedemiddag, {{name}}",
  "dashboard.greetingEvening": "Goedenavond, {{name}}",
  "dashboard.attentionCount": "{{count}} items hebben aandacht nodig",
  "dashboard.attentionCountOne": "1 item heeft aandacht nodig",
  "dashboard.allClear": "Alles draait soepel.",
  "dashboard.sourceRequests": "aanvragen",
  "dashboard.sourceImports": "imports",
  "dashboard.sourcePlugins": "plugins",
  "dashboard.sourceIndexers": "indexers",
  "dashboard.pluginUpdateCount": "{{count}} plugin-updates",
  "dashboard.pluginUpdateCountOne": "1 plugin-update",
  "dashboard.pluginBreaking": "Incompatibel",
  "dashboard.pluginUpdateAll": "Alles bijwerken",
  "dashboard.pluginManage": "Beheren",
  "dashboard.statLibrary": "Bibliotheek",
  "dashboard.statWindow": "24u",
  "dashboard.metricMovies": "films",
  "dashboard.metricSeries": "series",
  "dashboard.metricAnime": "anime",
  "dashboard.metricQueued": "in wachtrij",
  "dashboard.metricUpgrades": "upgrades",
  "dashboard.metricImported": "geïmporteerd",
  "dashboard.metricFailed": "mislukt",
  "dashboard.deltaHint": "Verandering ten opzichte van de vorige 24 uur",
  "dashboard.manualImports": "Handmatige imports",
  "dashboard.recentlyImported": "Recent geïmporteerd",
  "dashboard.storage": "Opslag",
  "dashboard.activeQueue": "Actieve wachtrij",
  "dashboard.viewAll": "Alles",
  "dashboard.approveRequest": "{{name}} goedkeuren",
  "dashboard.dismissRequest": "{{name}} afwijzen",
  "dashboard.upgradeBadge": "Upgrade",
  "dashboard.emptyRequests": "Geen aanvragen in de wacht.",
  "dashboard.emptyImports": "Geen imports die aandacht nodig hebben.",
  "dashboard.emptyImported": "Er is nog niets geïmporteerd.",
  "dashboard.emptyIndexers": "Geen indexers geconfigureerd.",
  "dashboard.emptyClients": "Geen downloadclients geconfigureerd.",
  "dashboard.emptyStorage": "Geen rootmappen geconfigureerd.",
  "dashboard.emptyQueue": "Er wordt niets gedownload.",
  "dashboard.columnIndexer": "Indexer",
  "dashboard.columnSearch": "Zoeken",
  "dashboard.columnGrab": "Ophalen",
  "dashboard.columnFail": "Mislukt",
  "dashboard.columnQuota": "Quota",
  "dashboard.columnStatus": "Status",
  "dashboard.columnClient": "Client",
  "dashboard.columnActive": "Actief",
  "dashboard.columnQueue": "Wachtrij",
  "dashboard.healthCount": "{{healthy}}/{{total}} gezond",
  "dashboard.erroringCount": "{{count}} met fouten",
  "dashboard.erroringCountOne": "1 met fouten",
  "dashboard.downCount": "{{count}} offline",
  "dashboard.downCountOne": "1 offline",
  "dashboard.unmetered": "Onbeperkt",
  "dashboard.statusOk": "OK",
  "dashboard.statusError": "Fout",
  "dashboard.rootCount": "{{count}} rootmappen",
  "dashboard.rootCountOne": "1 rootmap",
  "dashboard.storageFree": "{{size}} vrij",
  "dashboard.storageUnavailable": "Gebruik niet beschikbaar",
  "dashboard.storageUsage": "{{used}}/{{total}} TB",
  "dashboard.storageLibrarySize": "{{size}} in deze bibliotheek",
  "dashboard.storageLibraryUsageHint":
    "Deze bibliotheek beslaat {{library}} TB; {{used}} TB van het volume is in gebruik",
  "dashboard.tagLow": "LAAG",
  "dashboard.tagCrit": "KRITIEK",
  "dashboard.queueCount": "{{count}} actief",
  "dashboard.queueCountOne": "1 actief",

  "discovery.failedToLoad": "Ontdekken laden mislukt",
  "discovery.featured": "Uitgelicht",
  "discovery.add": "Toevoegen",
  "discovery.request": "Aanvragen",
  "discovery.requested": "Aangevraagd",
  "discovery.openFilters": "Filters openen",
  "discovery.closeFilters": "Filters sluiten",
  "discovery.filters": "Filters",
  "discovery.contentType": "Inhoudstype",
  "discovery.type.movies": "Films",
  "discovery.type.series": "Series",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Genres",
  "discovery.selectGenres": "Genres selecteren…",
  "discovery.tags": "Tags",
  "discovery.selectTags": "Tags selecteren…",
  "discovery.emptyTitle": "Nog geen ontdekkingsitems",
  "discovery.emptyDescription":
    "Ontdekkingsfeeds verschijnen hier zodra de sync data heeft.",
  "discovery.clearAll": "Alles wissen",
  "discovery.releaseYear": "Uitgavejaar",
  "discovery.minimumRating": "Minimale score",
  "discovery.studio": "Studio",
  "discovery.section.newOnStreaming": "Nieuw op streaming",
  "discovery.section.newOnPhysical": "Nieuw op Blu-ray",
  "discovery.section.allTimeFavorites": "All-time favorieten",
  "discovery.section.rightNow": "Nu populair",
  "discovery.section.fromYourTaste": "Op basis van jouw smaak",
  "discovery.section.fromYourWatchlist": "Uit je kijklijst",
  "discovery.section.almostComplete": "Bijna compleet",
  "discovery.section.nextAnimeSeason": "Volgend anime-seizoen",
  "discovery.section.popularInAnime": "Populair in anime",
  "discovery.section.thisSeasonInAnime": "Dit seizoen in anime",
  "discovery.section.comingSoonMovies": "Binnenkort: films",
  "discovery.section.comingSoonSeries": "Binnenkort: series",
  "discovery.section.topRatedForYou": "Best beoordeeld voor jou",
  "discovery.section.topRated": "Best beoordeeld",
  "discovery.section.recommended": "Aanbevolen",
  "discovery.notInterested": "Geen interesse",
  "discovery.hiddenTitles": "Verborgen titels",
  "discovery.showHidden": "Verborgen tonen",
  "discovery.updatePending": "Update in behandeling",
  "discovery.updatePendingHint":
    "Nieuwe bibliotheekwijzigingen verschijnen na de volgende sync.",
  "discovery.rail.becauseYouLike.action": "Omdat je actie leuk vindt",
  "discovery.rail.becauseYouLike.adventure": "Omdat je avontuur leuk vindt",
  "discovery.rail.becauseYouLike.comedy": "Omdat je komedies leuk vindt",
  "discovery.rail.becauseYouLike.crime": "Omdat je misdaad leuk vindt",
  "discovery.rail.becauseYouLike.documentary":
    "Omdat je documentaires leuk vindt",
  "discovery.rail.becauseYouLike.drama": "Omdat je drama leuk vindt",
  "discovery.rail.becauseYouLike.family": "Omdat je familievermaak leuk vindt",
  "discovery.rail.becauseYouLike.fantasy": "Omdat je fantasy leuk vindt",
  "discovery.rail.becauseYouLike.history": "Omdat je geschiedenis leuk vindt",
  "discovery.rail.becauseYouLike.horror": "Omdat je horror leuk vindt",
  "discovery.rail.becauseYouLike.mystery": "Omdat je mysteries leuk vindt",
  "discovery.rail.becauseYouLike.romance": "Omdat je romantiek leuk vindt",
  "discovery.rail.becauseYouLike.science-fiction":
    "Omdat je sciencefiction leuk vindt",
  "discovery.rail.becauseYouLike.thriller": "Omdat je thrillers leuk vindt",
  "discovery.rail.becauseYouLike.war": "Omdat je oorlogsverhalen leuk vindt",
  "discovery.rail.becauseYouLike.western": "Omdat je westerns leuk vindt",
  "discovery.rail.becauseYouLike.sports": "Omdat je sportverhalen leuk vindt",
  "discovery.rail.becauseYouLike.supernatural":
    "Omdat je het bovennatuurlijke leuk vindt",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Omdat je opgroeiverhalen leuk vindt",
  "discovery.rail.becauseYouLike.found-family":
    "Omdat je gekozen families leuk vindt",
  "discovery.rail.becauseYouLike.revenge": "Omdat je wraakverhalen leuk vindt",
  "discovery.rail.becauseYouLike.heist": "Omdat je overvallen leuk vindt",
  "discovery.rail.becauseYouLike.time-travel": "Omdat je tijdreizen leuk vindt",
  "discovery.rail.becauseYouLike.dystopia": "Omdat je dystopieën leuk vindt",
  "discovery.rail.becauseYouLike.cyberpunk": "Omdat je cyberpunk leuk vindt",
  "discovery.rail.becauseYouLike.superhero": "Omdat je superhelden leuk vindt",
  "discovery.rail.becauseYouLike.vampire": "Omdat je vampiers leuk vindt",
  "discovery.rail.becauseYouLike.zombie": "Omdat je zombies leuk vindt",
  "discovery.rail.becauseYouLike.survival":
    "Omdat je overlevingsverhalen leuk vindt",
  "discovery.rail.becauseYouLike.space": "Omdat je ruimteavonturen leuk vindt",
  "discovery.rail.becauseYouLike.detective":
    "Omdat je detectiveverhalen leuk vindt",
  "discovery.rail.becauseYouLike.organized-crime":
    "Omdat je georganiseerde misdaad leuk vindt",
  "discovery.rail.becauseYouLike.period-drama":
    "Omdat je historische drama's leuk vindt",
  "discovery.rail.becauseYouLike.psychological":
    "Omdat je psychologische verhalen leuk vindt",
  "discovery.rail.becauseYouLike.mythology": "Omdat je mythologie leuk vindt",
  "discovery.rail.becauseYouLike.isekai": "Omdat je isekai leuk vindt",
  "discovery.rail.becauseYouLike.mecha": "Omdat je mecha leuk vindt",
  "discovery.rail.becauseYouLike.martial-arts":
    "Omdat je vechtsporten leuk vindt",
  "discovery.rail.becauseYouLike.music": "Omdat je muziekverhalen leuk vindt",
  "discovery.rail.becauseYouLike.workplace":
    "Omdat je verhalen op de werkvloer leuk vindt",
  "discovery.rail.becauseYouLike.medical":
    "Omdat je ziekenhuisdrama's leuk vindt",
  "discovery.rail.becauseYouLike.military":
    "Omdat je militaire verhalen leuk vindt",
  "discovery.rail.becauseYouLike.spy": "Omdat je spionageverhalen leuk vindt",
  "discovery.rail.becauseYouLike.royal-politics":
    "Omdat je koninklijke intriges leuk vindt",
  "discovery.rail.becauseYouLike.first-love":
    "Omdat je verhalen over eerste liefde leuk vindt",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Omdat je verboden liefde leuk vindt",
  "discovery.rail.becauseYouLike.lgbtq": "Omdat je LGBTQ+-verhalen leuk vindt",
  "discovery.rail.becauseYouLike.samurai": "Omdat je samoerai leuk vindt",
  "discovery.rail.becauseYouLike.magical-girl":
    "Omdat je magical girls leuk vindt",

  "settings.profile": "Profiel",
  "settings.general": "Algemeen",
  "settings.backups": "Back-ups",
  "settings.enableFormLogin": "Inloggen inschakelen",
  "settings.securityLoginSettings": "Inloginstellingen",
  "settings.securityPasswordMinLength": "Minimale wachtwoordlengte",
  "settings.securityPasswordMinLengthInvalid":
    "Minimale wachtwoordlengte moet minstens {{min}} zijn.",
  "settings.openMediaServers": "Mediaservers openen",
  "settings.securitySkipLocalIps": "Overslaan voor lokale IP's",
  "settings.securitySkipLocalIpsHelp":
    "Wanneer ingeschakeld, kunnen aanroepers van 10.0.0.0/8, 172.16.0.0/12 of 192.168.0.0/16 Scryer gebruiken zonder in te loggen.",
  "settings.securityMfaConfigStepUp":
    "MFA-stap vereisen voor configuratiewijzigingen",
  "settings.securityMfaConfigStepUpHelp":
    "Wanneer ingeschakeld, vereisen systeem- en facetconfiguratiewijzigingen een recente MFA-verificatie.",
  "settings.securityMfaPasswordLogin": "MFA vereisen voor wachtwoordlogin",
  "settings.securityMfaPasswordLoginHelp":
    "Wanneer ingeschakeld, vereist Scryer-inloggen met gebruikersnaam en wachtwoord een eenmalige code. Passkeys blijven ongewijzigd.",
  "settings.securityTotpJellyfinLogin": "MFA vereisen voor Jellyfin-login",
  "settings.securityTotpJellyfinLoginHelp":
    "Wanneer ingeschakeld, vereist Jellyfin-wachtwoord-passthrough een ingeschreven Scryer-passkey of authenticatorfactor van de gebruiker.",
  "settings.securitySavedPreference": "Opgeslagen voorkeur",
  "settings.securityEffectiveMode": "Effectieve runtimemodus",
  "settings.securityOverrideTitle": "Deployment-override actief",
  "settings.securityOverrideDescription":
    "Omgevingsconfiguratie overschrijft momenteel de opgeslagen voorkeur. Wijzig de deploymentconfig en herstart Scryer voor een andere runtimemodus.",
  "settings.securityOverrideReason": "Override-bron: {{override}}",
  "settings.securityModeEnabled": "Formulierlogin ingeschakeld",
  "settings.securityModeDisabled": "Open beheerdersmodus",
  "settings.securityConfirmTitle": "Formulierlogin inschakelen?",
  "settings.securityConfirmDescription":
    "Voer je wachtwoord in voordat Scryer inloggen vereist.",
  "settings.securityConfirmPassword": "Wachtwoord",
  "settings.securityConfirmAction": "Inschakelen",
  "settings.securitySetAdminPasswordTitle": "Beheerderswachtwoord instellen",
  "settings.securitySetAdminPasswordDescription":
    "Je account heeft nog geen wachtwoord. Kies er nu een en Scryer schakelt inloggen ermee in.",
  "settings.securitySetAdminPasswordAction":
    "Wachtwoord instellen en inschakelen",
  "settings.securitySetAdminPasswordMinLength": "Minstens {{count}} tekens.",
  "settings.securityPasswordTooShort":
    "Wachtwoord moet minstens {{count}} tekens bevatten.",
  "settings.securityDisableConfirmTitle": "Formulierlogin uitschakelen?",
  "settings.securityDisableConfirmDescription":
    "Scryer keert na herladen terug naar open beheerdersmodus.",
  "settings.securityDisableConfirmAction": "Uitschakelen",
  "settings.securityCredentialsInvalid": "Ongeldig wachtwoord.",
  "settings.securityCredentialsInsufficient":
    "Dat account kan instellingen niet beheren.",
  "settings.mfaStepUpTitle": "Verifiëren om instellingen te openen",
  "settings.mfaStepUpDescription":
    "Voer een authenticatorcode in voordat je configuratieinstellingen bekijkt of wijzigt.",
  "settings.mfaStepUpSubmit": "Doorgaan",
  "settings.mfaStepUpVerifying": "Verifiëren…",
  "settings.mfaStepUpVerified": "Toegang tot instellingen geverifieerd.",
  "settings.mfaStepUpFailed":
    "Die code kon niet worden geverifieerd. Probeer het opnieuw.",
  "settings.mfaStepUpRequiredAgain":
    "Je instellingsverificatie is verlopen. Voer een nieuwe authenticatorcode in om door te gaan.",
  "settings.mfaStepUpPolicyLoadFailed":
    "Status van instellingsverificatie kon niet worden geladen",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Probeer opnieuw voordat je configuratieinstellingen bekijkt of wijzigt.",
  "settings.mfaStepUpPolicyRetry": "Opnieuw proberen",
  "settings.securityEnabledSuccess": "Formulierlogin ingeschakeld.",
  "settings.securityDisabledSuccess":
    "Formulierlogin uitgeschakeld. Herladen naar open beheerdersmodus…",
  "settings.securityPreferenceSaved": "Beveiligingsvoorkeur opgeslagen.",
  "settings.securityLoadFailed": "Beveiligingsinstellingen laden mislukt.",
  "settings.securitySaveFailed": "Beveiligingsinstellingen opslaan mislukt.",
  "settings.externalAuthLoginEnabled": "Inloggen ingeschakeld",
  "settings.mediaServerLoginRequiresFormLogin":
    "Schakel formulierlogin in voordat je mediaserverlogin inschakelt.",
  "settings.openSecuritySettings": "Beveiligingsinstellingen openen",
  "settings.externalAuthLinkingEnabled": "Koppelen ingeschakeld",
  "settings.externalAccountInvites": "Uitnodigingen extern account",
  "settings.externalAccountInviteRequired":
    "Kies een gebruiker en mediaserveraccount.",
  "settings.externalAccountInviteCreated":
    "Uitnodiging extern account aangemaakt.",
  "settings.externalAccountInviteFailed":
    "Uitnodiging extern account aanmaken mislukt.",
  "settings.mediaServerUser": "Mediaservergebruiker",
  "settings.mediaServerUserSearchPlaceholder": "Mediaservergebruikers zoeken",
  "settings.mediaServerUserSearchFailed":
    "Zoeken naar mediaservergebruikers mislukt.",
  "settings.mediaServerUserPickerEmpty": "Geen mediaservergebruikers gevonden.",
  "settings.mediaServerUserPickerServerEmpty":
    "Geen gebruikers gevonden op deze server.",
  "settings.previousExternalAccountInvites": "Eerdere uitnodigingen",
  "settings.noExternalAccountInvites":
    "Nog geen uitnodigingen voor externe accounts.",
  "settings.externalAccountInviteStatusDisabled": "Uitgeschakeld",
  "settings.externalAccountInviteStatusLoggedIn": "Ingelogd",
  "settings.externalAccountInviteStatusPending": "In behandeling",
  "settings.externalAccountInviteStatusActive": "Actief",
  "settings.externalAccountInviteProviderUser": "Providergebruiker",
  "settings.externalAccountInviteCreatedAt": "Aangemaakt",
  "settings.externalAccountInviteLastLogin": "Laatste login",
  "settings.provider": "Provider",
  "settings.createInvite": "Uitnodiging aanmaken",
  "settings.users": "Gebruikers",
  "settings.indexers": "Indexers",
  "settings.indexerProxies": "Indexer-proxies",
  "settings.qualityProfiles": "Kwaliteitsprofielen",
  "settings.downloadClients": "Downloadclients",
  "settings.mediaServers": "Mediaservers",
  "settings.downloadClientRouting": "Downloadclient-routing",
  "settings.moviesSettings": "Filminstellingen",
  "settings.seriesSettings": "Seriesinstellingen",
  "settings.animeSettings": "Anime-instellingen",
  "facetSettings.general": "Algemeen",
  "facetSettings.quality": "Kwaliteit",
  "facetSettings.renaming": "Hernoemen",
  "facetSettings.routing": "Routing",
  "facetSettings.scoringPersona": "Scoringpersona",
  "facetSettings.scoringPersonaOverrideLabel": "Persona-override",
  "facetSettings.scoringPersonaUseDefault": "Profielstandaard gebruiken",
  "facetSettings.scoringBehavior": "Scoringgedrag",
  "facetSettings.scoringBehaviorHint":
    "Hoe releases worden gescoord bij het zoeken. Bepaald door de persona. Bewerk het kwaliteitsprofiel voor fijnmazige controle.",
  "persona.trait.balanced.source":
    "Bron: standaardvoorkeuren (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "Audio: gebalanceerde codec-weging",
  "persona.trait.balanced.x265": "x265: bestraft onder 4K",
  "persona.trait.balanced.size":
    "Bestandsgrootte: te grote bestanden worden bestraft",
  "persona.trait.balanced.remux": "Remux: standaard niet geprioriteerd",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision en HDR10 beloond",
  "persona.trait.audiophile.source": "Bron: BluRay sterk geprefereerd",
  "persona.trait.audiophile.audio":
    "Audio: lossless codecs zwaar gewogen (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: sterk bestraft onder 4K",
  "persona.trait.audiophile.size":
    "Bestandsgrootte: grotere bestanden geprefereerd",
  "persona.trait.audiophile.remux": "Remux: zeer hoge bonus",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision sterk beloond",
  "persona.trait.efficient.source": "Bron: WEB-DL en WEB-Rip geprefereerd",
  "persona.trait.efficient.audio":
    "Audio: lossy codecs acceptabel (DDP geprefereerd)",
  "persona.trait.efficient.x265": "x265: beloond op alle resoluties",
  "persona.trait.efficient.size":
    "Bestandsgrootte: compacte encodes geprefereerd, te grote bestanden worden zwaar bestraft",
  "persona.trait.efficient.remux": "Remux: niet geprioriteerd",
  "persona.trait.efficient.hdr": "HDR: standaard",
  "persona.trait.compatible.source": "Bron: WEB-DL geprefereerd",
  "persona.trait.compatible.audio":
    "Audio: DDP en AAC geprioriteerd voor brede apparaatondersteuning",
  "persona.trait.compatible.x265": "x265: H.264 geprefereerd boven H.265",
  "persona.trait.compatible.size":
    "Bestandsgrootte: te grote bestanden worden bestraft",
  "persona.trait.compatible.remux": "Remux: niet geprioriteerd",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision bestraft (compatibiliteitsrisico)",
  "settings.moviesLibrarySettings": "Mediainstellingen films",
  "settings.seriesLibrarySettings": "Mediainstellingen series",
  "libraryFilter.all": "Alle bibliotheken",
  "libraryFilter.selectedCount": "{{count}} bibliotheken",
  "settings.librariesLabel": "Bibliotheken",
  "settings.libraryNameLabel": "Bibliotheeknaam",
  "settings.libraryNamePlaceholder": "Kinderen",
  "settings.libraryNewButton": "Nieuwe bibliotheek",
  "settings.librarySaveAndScanButton": "Opslaan & scannen",
  "settings.librarySaveOnlyButton": "Alleen opslaan",
  "settings.libraryDeleteButton": "Bibliotheek verwijderen",
  "settings.libraryDeleteConfirm":
    "{{name}} verwijderen? Mediabestanden op schijf worden niet verwijderd.",
  "settings.libraryEmpty": "Geen bibliotheken beschikbaar.",
  "settings.libraryCreated": "Bibliotheek aangemaakt.",
  "settings.librarySaved": "Bibliotheek opgeslagen.",
  "settings.libraryDeleted": "Bibliotheek verwijderd.",
  "settings.librarySaveFailed": "Bibliotheek opslaan mislukt.",
  "settings.libraryDeleteFailed": "Bibliotheek verwijderen mislukt.",
  "settings.librarySettingsLoadFailed":
    "Bibliotheekinstellingen laden mislukt.",
  "settings.libraryRequiredAudioLabel": "Vereiste audio",
  "settings.libraryEffectiveAudio": "Effectief: {{value}}",
  "settings.libraryMetadataLanguageLabel": "Metadatataal",
  "settings.libraryEffectiveMetadataLanguage": "Effectief: {{value}}",
  "settings.librarySeasonFoldersLabel": "Seizoensmappen",
  "settings.libraryEffectiveSeasonFolders": "Effectief: {{value}}",
  "settings.libraryInheritGlobal": "Globale standaard overnemen",
  "settings.useSeasonFoldersLabel": "Seizoensmappen gebruiken",
  "settings.useSeasonFoldersHelp":
    "Plaats afleveringsbestanden in hun seizoens- of specialsmappen.",
  "settings.libraryQualityProfileLabel": "Kwaliteitsprofiel",
  "settings.libraryRequestQualityProfilesLabel": "Aanvraagprofielen",
  "settings.libraryRequestQualityProfilesHelp":
    "Laat leeg zodat aanvragen het bibliotheekkwaliteitsprofiel gebruiken.",
  "settings.libraryInheritFacet": "Catalogusstandaard overnemen",
  "settings.libraryCustomRouting": "Aangepaste bibliotheekrouting",
  "settings.libraryEffectiveProfile": "Effectief: {{value}}",
  "settings.libraryScoringPersonaLabel": "Scoringpersona",
  "settings.libraryEffectivePersona": "Effectief: {{value}}",
  "settings.rootFoldersLabel": "Rootmappen",
  "settings.rootFoldersEmpty":
    "Geen rootmappen geconfigureerd. Voeg minstens één pad toe.",
  "settings.rootFoldersHelp":
    "Rootmappen zijn de hoofdmappen waar media wordt opgeslagen. De standaardmap wordt gebruikt voor nieuwe titels.",
  "settings.rootFolderAdd": "Rootmap toevoegen",
  "settings.rootFolderEdit": "Rootmap bewerken",
  "settings.rootFolderConflict":
    "Deze rootmap wordt al gebruikt door {{libraries}}.",
  "settings.rootFolderSetDefault": "Als standaard instellen",
  "settings.rootFolderInvalid": "Ongeldig",
  "settings.rootFolderInvalidTooltip":
    "Scryer kon deze rootmap niet doorbladeren vanaf de host.",
  "settings.rootFolderValidationUnavailable":
    "Validatie van rootmappen is tijdelijk niet beschikbaar. Opgeslagen paden zijn niet als ongeldig gemarkeerd.",
  "settings.unsavedLibraryChangesTitle":
    "Niet-opgeslagen bibliotheekwijzigingen",
  "settings.unsavedLibraryChangesConfirm":
    "Je niet-opgeslagen bibliotheekwijzigingen negeren en deze pagina verlaten?",
  "settings.libraryScanTitle": "Bibliotheekscan",
  "settings.libraryScanButton": "Bibliotheek scannen",
  "settings.libraryScanRunning": "Bibliotheek scannen…",
  "settings.libraryScanSummary":
    "{{imported}} geïmporteerd, {{skipped}} overgeslagen, {{unmatched}} niet gematcht.",
  "settings.libraryScanFailed": "Bibliotheekscan mislukt.",
  "settings.libraryScanCancel": "Annuleren",
  "settings.libraryScanRunInBackground": "Op de achtergrond uitvoeren",
  "settings.libraryScanCancelFailed": "Bibliotheekscan annuleren mislukt.",
  "settings.libraryScanCanceledSummary":
    "Bibliotheekscan geannuleerd. {{imported}} geïmporteerd, {{skipped}} overgeslagen, {{unmatched}} niet gematcht.",
  "settings.libraryScanToastTitle": "{{facet}}-bibliotheekscan",
  "settings.libraryScanDiscovering": "Titels ontdekken…",
  "settings.libraryScanProgressPending": "Wachten op ontdekking…",
  "settings.libraryScanProgressCalculatingTotal": "Totaal berekenen…",
  "settings.libraryScanProgressScannedCount": "{{count}} gescand",
  "settings.libraryScanTitleMatch": "Titelmatch",
  "settings.libraryScanFilesScanned": "Mediaanalyse",
  "settings.libraryScanNoTitleMatchNeeded": "Geen titelmatching nodig",
  "settings.libraryScanNoFilesToScan": "Geen mediaanalyse nodig",
  "settings.libraryScanAlreadyRunning":
    "{{facet}}-bibliotheekscan is al actief.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "{{count}} titels gevonden · media analyseren…",
  "settings.libraryScanDoneSubtitle": "Scan voltooid · {{count}} titels",
  "settings.libraryScanIssuesSubtitle":
    "Voltooid met problemen · {{count}} titels",
  "settings.libraryScanFailedSubtitle": "Scan mislukt",
  "settings.libraryScanCanceledSubtitle": "Scan geannuleerd",
  "settings.libraryScanBadgeDone": "Klaar",
  "settings.libraryScanBadgeReview": "Controleren",
  "settings.libraryScanBadgeFailed": "Mislukt",
  "settings.libraryScanBadgeCanceled": "Geannuleerd",
  "settings.libraryScanViewTitles": "{{count}} titels bekijken",
  "settings.libraryScanReviewUnmatched": "{{count}} niet gematcht controleren",
  "jobs.title": "Taken",
  "jobs.schedule": "Schema",
  "jobs.never": "Nooit",
  "jobs.runSummaryCompleted": "Voltooid",
  "jobs.runSummaryRunning": "Actief",
  "jobs.recentRuns": "Recente runs",
  "jobs.loadingRecentRuns": "Recente runs laden…",
  "jobs.noRunsYet": "Nog geen runs geregistreerd.",
  "jobs.healthCheckIssues": "Problemen met controle",
  "jobs.fullHashBackfillFailures": "Bestanden die niet gehasht konden worden",
  "jobs.fullHashBackfillFailuresMore": "…en nog {{count}} niet vermeld",
  "jobs.nextRunPrefix": "Volgende run: {{value}}",
  "jobs.startedAt": "Gestart {{value}}",
  "jobs.completedAt": "Voltooid {{value}}",
  "jobs.failedToTrigger": "Taak starten mislukt",
  "jobs.column.name": "Naam",
  "jobs.column.schedule": "Schema",
  "jobs.column.nextRun": "Volgende run",
  "jobs.column.lastRun": "Laatste run",
  "jobs.column.status": "Status",
  "jobs.action.run": "Uitvoeren",
  "jobs.action.runNow": "Nu uitvoeren",
  "jobs.cancelSearchRequested":
    "Annulering aangevraagd. De huidige zoekstap wordt afgerond voordat de overige stappen stoppen.",
  "jobs.cancelSearchNotRunning":
    "Deze zoekopdracht wordt niet meer uitgevoerd.",
  "jobs.cancelSearchFailed": "De zoekopdracht annuleren is mislukt.",
  "jobs.status.idle": "Inactief",
  "jobs.status.queued": "In wachtrij",
  "jobs.status.discovering": "Ontdekken",
  "jobs.status.running": "Actief",
  "jobs.status.completed": "Voltooid",
  "jobs.status.warning": "Waarschuwing",
  "jobs.status.failed": "Mislukt",
  "jobs.triggerSource.manual": "Handmatig",
  "jobs.triggerSource.scheduledStartup": "Gepland bij opstarten",
  "jobs.triggerSource.scheduledInterval": "Gepland interval",
  "jobs.triggerSource.scheduledDaily": "Dagelijks gepland",
  "jobs.triggerSource.systemInternal": "Systeem intern",
  "deletePreview.counting": "Bestanden tellen om te verwijderen…",
  "deletePreview.error": "Verwijderingsvoorbeeld kon niet worden voorbereid.",
  "deletePreview.folderUnknown":
    "Scryer kan niet bepalen in welke map de bestanden van deze titel staan, dus verwijdert het niets van de schijf.",
  "deletePreview.removeFromCatalogOnly": "Alleen uit catalogus verwijderen",
  "deletePreview.files": "Bestanden",
  "deletePreview.media": "Media",
  "deletePreview.subtitles": "Ondertitels",
  "deletePreview.images": "Afbeeldingen",
  "deletePreview.other": "Overig",
  "deletePreview.folders": "Mappen",
  "deletePreview.samplePaths": "Voorbeeldpaden",
  "deletePreview.confirmPrompt":
    "Typ DELETE om deze verwijdering te bevestigen.",
  "settings.movieSettingsSaved": "Filminstellingen opgeslagen.",
  "settings.seriesSettingsSaved": "Seriesinstellingen opgeslagen.",
  "settings.qualityProfileSection": "Kwaliteitsprofiel",
  "settings.qualityProfileGlobalLabel": "Standaard kwaliteitsprofiel (globaal)",
  "settings.qualityProfileNameRequired": "Naam kwaliteitsprofiel is verplicht.",
  "settings.qualityProfileNameDuplicate":
    "Namen van kwaliteitsprofielen moeten uniek zijn.",
  "settings.qualityProfileGlobalHelp":
    "Gebruikt wanneer een categorie dit niet overschrijft.",
  "settings.qualityProfileOverrideLabel": "{{category}}-kwaliteitsoverride",
  "settings.qualityProfileOverridesLabel":
    "Kwaliteitsprofiel-overrides per categorie",
  "settings.qualityProfileOverrideHelp":
    "Gebruik overerven om terug te vallen op de globale standaard voor deze inhoudscategorie.",
  "settings.qualityProfileInheritLabel": "Overerven van globaal",
  "settings.qualityProfileCatalogInvalid":
    "Kwaliteitsprofielcatalogus is geen geldige JSON.",
  "settings.qualityProfileUnknown": 'Onbekend kwaliteitsprofiel-id "{{id}}".',
  "settings.qualitySettingsSaved": "Kwaliteitsinstellingen opgeslagen.",
  "settings.audioLanguagePreferences": "Voorkeuren audiotaal",
  "settings.audioLanguagePreferencesInfo":
    "Rangschikt releases op audiotaal zonder er een af te wijzen. Anders dan bij vereiste talen wordt een release zonder deze talen toch genomen als er niets beters is, en vervangen zodra er een betere verschijnt.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Eigen waarden voor deze bibliotheek. Een lege lijst of de keuze overnemen gebruikt de standaard van de catalogus.",
  "settings.audioPreferredLanguages": "Voorkeurstalen",
  "settings.audioPreferredLanguagesHint":
    "In volgorde van voorkeur. Een release met de eerste taal staat boven een release met alleen de tweede, enzovoort. Een bestand zonder een van deze talen blijft een upgradedoel.",
  "settings.audioPreferredMoveUp": "{{language}} omhoog",
  "settings.audioPreferredMoveDown": "{{language}} omlaag",
  "settings.audioOptionalLanguages": "Optionele talen",
  "settings.audioOptionalLanguagesHint":
    "Mooi meegenomen. Bij releases van dezelfde kwaliteit wint de release met meer van deze talen.",
  "settings.audioOptionalKeepSearching": "Blijven zoeken naar optionele talen",
  "settings.audioOptionalKeepSearchingHint":
    "Aan: een bestand waarin optionele talen ontbreken blijft een upgradedoel. Uit: zulke releases vervangen het nog steeds als ze gevonden worden, maar er wordt niet naar gezocht.",
  "settings.downloadClientRoutingSaved": "Downloadclient-routing opgeslagen.",
  "settings.downloadClientRoutingSavedFor":
    'Downloadclient-routing opgeslagen voor "{{name}}".',
  "settings.delayProfiles": "Vertragingsprofielen",
  "settings.acquisition": "Ophalen",
  "settings.acquisitionSaved": "Ophaalinstellingen opgeslagen.",
  "settings.acquisitionIntro":
    "RSS is het standaard ophaalpad: elk gewenst item wordt actief één keer per indexer doorzocht en daarna gevolgd via RSS. Actief navullen is getimed en eindig.",
  "settings.acquisitionEnabled": "Automatisch ophalen inschakelen",
  "settings.acquisitionEnabledHelp":
    "Voert de ophaallus op de achtergrond uit: convergentiezoekacties en RSS-matching.",
  "qualityProfile.minUpgradeScoreDelta": "Minimale scoreverschil binnen niveau",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Een release in dezelfde kwaliteitsniveaumoet de score van het huidige bestand met minstens deze waarde overtreffen.",
  "qualityProfile.minMissingEpisodesForPack":
    "Minimum aantal ontbrekende afleveringen voor een pakket",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Een seizoenspakket wordt alleen gezocht wanneer er minstens zoveel afleveringen van het seizoen ontbreken. Standaard 2. Bij 1 kan een automatische zoekopdracht naar één ontbrekende aflevering ook een pakket nemen, waardoor afleveringen die je al hebt opnieuw kunnen worden gedownload.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Minimum ontbrekende afleveringen voor een pakket met meerdere seizoenen (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Een pakket met meerdere seizoenen wordt alleen overwogen wanneer meer dan dit percentage van de afleveringen van de serie ontbreekt. Standaard 30. Bij 0 volstaat elke ontbrekende aflevering; bij 100 worden zulke pakketten nooit genomen.",
  "settings.acquisitionConvergence": "Convergentie & timing",
  "settings.acquisitionPollIntervalSeconds": "Pollinterval (seconden)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Hoe vaak de downloadclients worden gecontroleerd op mislukte downloads.",
  "settings.acquisitionWalkIntervalSeconds": "Interval zoekronde (seconden)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Hoe vaak de bibliotheek wordt gecontroleerd op ontbrekende en te verbeteren media en een reeks titels wordt doorzocht. Een titel toevoegen, een kwaliteitsprofiel bewerken en vergelijkbare wijzigingen starten direct een ronde. Een ronde draait nooit vaker dan het pollinterval.",
  "settings.acquisitionMaxScopesPerCycle": "Max. items geëvalueerd per cyclus",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Evaluatielimiet voor één ophaalcyclus. Indexer-rate limits — niet dit aantal — bepalen het werkelijke verzoektarief.",
  "settings.acquisitionReconvergeDays": "Opnieuw convergeren na (dagen)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 schakelt het uit (aanbevolen): geconvergeerde items worden via RSS gevolgd. Schakel alleen in als noodmaatregel wanneer een feed onvolledig blijkt.",
  "settings.delayProfileExisting": "Bestaande vertragingsprofielen",
  "settings.delayProfileNone":
    "Geen vertragingsprofielen geconfigureerd. Releases worden onmiddellijk opgehaald.",
  "settings.delayProfileCreate": "Profiel aanmaken",
  "settings.delayProfileCreateNew": "Nieuw vertragingsprofiel aanmaken",
  "settings.delayProfileEdit": "Profiel bewerken",
  "settings.delayProfileConfirmDiscardTitle":
    "Huidige vertragingsprofielbewerkingen verwerpen?",
  "settings.delayProfileConfirmDiscardDescription":
    "Je huidige vertragingsprofielbewerkingen gaan verloren.",
  "settings.delayProfileDeleteConfirm": "Dit vertragingsprofiel verwijderen?",
  "settings.delayProfileNameLabel": "Naam",
  "settings.delayProfileNamePlaceholder": "bijv. Wachten op betere kwaliteit",
  "settings.delayProfileNameRequired": "Naam vertragingsprofiel is verplicht.",
  "settings.delayProfileUsenetDelay": "Usenet-vertraging (minuten)",
  "settings.delayProfileUsenetDelayHelp":
    "Hoe lang usenet-releases worden vastgehouden voordat ze worden opgehaald. 0 = onmiddellijk ophalen.",
  "settings.delayProfileTorrentDelay": "Torrent-vertraging (minuten)",
  "settings.delayProfileTorrentDelayHelp":
    "Hoe lang torrent-releases worden vastgehouden voordat ze worden opgehaald. 0 = onmiddellijk ophalen.",
  "settings.delayProfileProtocolModeLabel": "Protocolmodus",
  "settings.delayProfileProtocolModeHelp":
    "Vertragingen worden gemeten vanaf het moment dat je indexer de release publiceerde. Gewenst protocol kiest tussen gelijkwaardige releases en bepaalt bypass-geschiktheid.",
  "settings.delayProfileProtocolMode.preferUsenet": "Usenet prefereren",
  "settings.delayProfileProtocolMode.preferTorrent": "Torrent prefereren",
  "settings.delayProfileProtocolMode.onlyUsenet": "Alleen Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Alleen Torrent",
  "settings.delayProfileMinAge": "Minimale leeftijd (minuten)",
  "settings.delayProfileMinAgeHelp":
    "Alleen Usenet. Harde grens — releases jonger dan dit worden vastgehouden ongeacht de score. Voorkomt ophalen van onvolledige NZB's. 0 = uitgeschakeld.",
  "settings.delayProfileBypassLabel": "Bypass-scoredrempel",
  "settings.delayProfileBypassPlaceholder": "Laat leeg om nooit te bypassen",
  "settings.delayProfileBypassHelp":
    "Als een release op het gewenste protocol deze drempel scoort of overschrijdt, haal deze onmiddellijk op ongeacht de vertraging.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Vertraging bypassen voor hoogste kwaliteit",
  "settings.delayProfileBypassHighestQualityHelp":
    "Haal de hoogstkwalitatieve geschikte release onmiddellijk op wanneer deze op het gewenste protocol staat.",
  "settings.delayProfileFacetsLabel": "Geldt voor",
  "settings.delayProfileFacetsHelp":
    "Voor welke inhoudstypen dit profiel geldt. Laat alles uitgevinkt voor alle typen.",
  "settings.delayProfileLibrariesLabel": "Bibliotheken",
  "settings.delayProfileLibrariesHelp":
    "Bibliotheken waarop dit profiel van toepassing is. Laat alles geselecteerd om het op elke bibliotheek toe te passen. Als de laatste bibliotheek van een profiel wordt verwijderd, wordt het profiel uitgeschakeld.",
  "settings.delayProfileUnknownLibrary": "Onbekende bibliotheek",
  "settings.delayProfileAllFacets": "Alles",
  "settings.delayProfileTagsLabel": "Tags",
  "settings.delayProfileTagsPlaceholder":
    "Kommagescheiden tags (leeg = standaard catch-all)",
  "settings.delayProfileTagsHelp":
    "Match titels op tag. Leeg betekent dat dit profiel de standaard catch-all is.",
  "settings.delayProfilePriorityLabel": "Prioriteit",
  "settings.delayProfilePriorityHelp":
    "Lager getal = hogere prioriteit. Het eerste passende profiel wint.",
  "settings.delayProfileEnabledLabel": "Ingeschakeld",
  "settings.delayProfilesSaved": "Vertragingsprofielen opgeslagen.",
  "settings.delayProfileSaveError": "Vertragingsprofielen opslaan mislukt.",
  "settings.seedingProfiles": "Seedingprofielen",
  "settings.seedingProfileExisting": "Bestaande seedingprofielen",
  "settings.seedingProfileNone":
    "Geen seedingprofielen geconfigureerd. Torrents worden opgehaald zonder Scryer-seeddoelen en volgen de eigen limieten van je downloadclient.",
  "settings.seedingProfileCreate": "Profiel aanmaken",
  "settings.seedingProfileCreateNew": "Nieuw seedingprofiel aanmaken",
  "settings.seedingProfileEdit": "Profiel bewerken",
  "settings.seedingProfileConfirmDiscardTitle":
    "Huidige seedingprofielbewerkingen verwerpen?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Je huidige seedingprofielbewerkingen gaan verloren.",
  "settings.seedingProfileDeleteConfirm": "Dit seedingprofiel verwijderen?",
  "settings.seedingProfileNameLabel": "Naam",
  "settings.seedingProfileNamePlaceholder": "bijv. Privé tracker — 1.0 ratio",
  "settings.seedingProfileGoalPlaceholder":
    "Laat leeg om de eigen limiet van de client te gebruiken",
  "settings.seedingProfileRatioLabel": "Ratio",
  "settings.seedingProfileRatioHelp":
    "Stop met seeden zodra deze deelratio is bereikt. Leeg geeft de limiet van de downloadclient door.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Duur zoals 90m, 36h, 1d, 12h of 2w. Een gewoon getal is minuten.",
  "settings.seedingProfileSeedTimeLabel": "Seedtijd",
  "settings.seedingProfileMinimumSeedersLabel": "Minimale seeders",
  "settings.seedingProfileMinimumSeedersHelp":
    "Releases van een indexer die dit profiel gebruikt, hebben minstens dit aantal seeders nodig om opgehaald te worden. Laat leeg voor de systeemstandaard; voer 0 in om de controle uit te schakelen.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Indexers die geen seedertelling rapporteren, zijn altijd geschikt.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Een profiel dat alleen via een routeringsregel van de downloadclient is toegewezen, past zijn minimum niet toe: de controle draait voordat een client wordt gekozen, dus kijkt naar het indexerprofiel, dan een profiel geïmporteerd van Prowlarr, dan het standaardprofiel.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Een leeg veld neemt de instelling Standaard minimum seeders over, niet een waarde geïmporteerd van Prowlarr — dit profiel toewijzen aan een Prowlarr-beheerde indexer vervangt dat geïmporteerde minimum.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Laat leeg om de systeemstandaard te gebruiken",
  "settings.seedingProfileMinimumSeedersOffBadge": "Seedercontrole uit",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} seeders",
  "settings.seedingMinimumSeedersFloorLabel": "Standaard minimum seeders",
  "settings.seedingMinimumSeedersFloorHelp":
    "Toegepast wanneer geen seedingprofiel de indexer dekt waar een release van komt. Voer 0 in om releases zonder seeders overal toe te staan.",
  "settings.seedingMinimumSeedersFloorSaved":
    "Standaard minimum seeders opgeslagen.",
  "settings.seedingProfileSeedTimeHelp":
    "Stop met seeden zodra de torrent deze tijd heeft geseed. Leeg geeft de limiet van de downloadclient door.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission heeft geen totale seedtijdslimiet, dus dit wordt daar gemapt naar de idle-limiet.",
  "settings.seedingProfileBehaviorColumn": "Gedrag",
  "settings.seedingProfileSeasonPackSummary": "Seizoenspakketten: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Negeert tracker-minima",
  "settings.seedingProfileNoneAvailable":
    "Nog geen profielen — maak er een aan onder Instellingen → Seedingprofielen",
  "settings.seedingProfileSeasonPackAdvanced":
    "Seizoenspakket-overrides (Geavanceerd)",
  "settings.seedingProfileSeasonPackModeLabel": "Seizoenspakketdoelen",
  "settings.seedingProfileSeasonPackModeHelp":
    "Overnemen gebruikt de doelen hierboven ook voor seizoenspakketten. Override past de seizoenspakketdoelen toe.",
  "settings.seedingProfileSeasonPackInherit": "Overnemen",
  "settings.seedingProfileSeasonPackOverride": "Override",
  "settings.seedingProfileSeasonPackRatioLabel": "Seizoenspakketratio",
  "settings.seedingProfileSeasonPackSeedTimeLabel": "Seizoenspakket-seedtijd",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Alleen gebruikt in override-modus. Een leeg veld geeft dat doel door aan de downloadclient.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "Tracker-minima respecteren",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Verhoog de opgeloste doelen naar de minimale ratio en seedtijd die een release aangeeft, zodat privé trackers geen hit-and-run registreren.",
  "settings.seedingProfilePostImportTrackingLabel": "Na import",
  "settings.seedingProfilePostImportTrackingHelp":
    "Of Scryer de torrent blijft beheren zodra de bestanden zijn geïmporteerd.",
  "settings.seedingProfilePostImportTrackingPark":
    "Blijven beheren tot doelen zijn bereikt",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Overdragen aan downloadclient",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Overgedragen",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "Na import stopt Scryer met het beheren van deze torrent: het item blijft in de client, wordt nooit automatisch verwijderd en verlaat de wachtrij. Seeddoelen en de actie bij bereikt doel gelden niet meer — de eigen limieten van je client nemen het over. Bestanden worden nog steeds geïmporteerd via hardlink of kopie terwijl de torrent seed.",
  "settings.seedingProfileGoalMetActionLabel": "Wanneer het doel is bereikt",
  "settings.seedingProfileGoalMetActionHelp":
    "Wat er met de torrent gebeurt zodra het seeddoel is bereikt.",
  "settings.seedingProfileGoalMetRemoveEntry": "Item verwijderen",
  "settings.seedingProfileGoalMetStopSeeding": "Stoppen met seeden",
  "settings.seedingProfileGoalMetKeep": "Blijven seeden",
  "settings.seedingProfileNeverRemoveLabel": "Nooit verwijderen",
  "settings.seedingProfileNeverRemoveHelp":
    "Blokkeert de automatische verwijdering voor torrents opgehaald onder dit profiel, ook nadat het doel bereikt doel is. Je moet ze zelf verwijderen.",
  "settings.seedingProfileNeverRemoveBadge": "Nooit verwijderd",
  "settings.seedingProfileDefaultTitle": "Standaard seedingprofiel",
  "settings.seedingProfileDefaultLabel":
    "Geldt wanneer niets specifieker matcht",
  "settings.seedingProfileDefaultHelp":
    "Gebruikt voor het ophalen van torrent wanneer noch de indexer noch de routeringsregel van de downloadclient een profiel noemt.",
  "settings.seedingProfileDefaultNone":
    "Geen standaard — gebruik de eigen limieten van de client",
  "settings.seedingProfileDefaultBadge": "Standaard",
  "settings.seedingProfileMissing": 'Ontbrekend profiel "{{id}}"',
  "settings.seedingProfileSaved": "Seedingprofiel opgeslagen.",
  "settings.seedingProfileSaveError": "Seedingprofiel opslaan mislukt.",
  "settings.seedingProfileDeleted": "Seedingprofiel verwijderd.",
  "settings.seedingProfileDeleteError": "Seedingprofiel verwijderen mislukt.",
  "settings.seedingProfileDefaultSaved": "Standaard seedingprofiel opgeslagen.",
  "settings.seedingProfileProwlarrManaged": "Beheerd door Prowlarr",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Beheerd door Prowlarr · minimum {{count}} seeders",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Beheerd door Prowlarr · minimum 1 seeder",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Beheerd door Prowlarr · seedercontrole uit",
  "settings.seedingProfileInherit": "Standaard overerven",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Standaard overerven · Prowlarr-minimum {{count}} seeders",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Standaard overerven · Prowlarr-minimum 1 seeder",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Standaard overerven · Prowlarr-seedercontrole uit",
  "settings.seedingProfileRoutingInherit": "Globale standaard overerven",
  "settings.seedingProfileColumn": "Seedingprofiel",
  "settings.seedingProfileIndexerLabel": "Seedingprofiel voor {{name}}",
  "settings.seedingProfileRoutingLabel": "Seedingprofiel voor {{name}}",
  "settings.seedingProfileNotApplicable": "Alleen torrent-indexers",
  "status.indexerSeedingProfileSaving": "Seedingprofiel opslaan…",
  "status.indexerSeedingProfileSaved":
    'Seedingprofiel opgeslagen voor "{{name}}".',
  "settings.mediaServersSection": "Mediaserververbindingen",
  "settings.mediaServerCreate": "Mediaserver opslaan",
  "settings.mediaServerCreateNew": "Nieuwe mediaserver verbinden",
  "settings.mediaServerUpdate": "Mediaserver bijwerken",
  "settings.mediaServerConfirmDiscardTitle":
    "Huidige mediaserverbewerkingen negeren?",
  "settings.mediaServerConfirmDiscardDescription":
    "Je huidige mediaserverbewerkingen gaan verloren.",
  "settings.mediaServerAuthCapabilities": "Rechten",
  "settings.mediaServerAutoAddEnabled":
    "Nieuwe geverifieerde gebruikers automatisch toevoegen",
  "settings.mediaServerRefreshOffer":
    "De bibliotheek van deze server vernieuwen wanneer Scryer media importeert, hernoemt, verwijdert of verplaatst",
  "settings.mediaServerRefreshOfferHelp":
    "Abonneert deze verbinding onder Meldingen op: {{events}}. Je kunt dit daar wijzigen of verwijderen.",
  "settings.mediaServerRefreshPluginMissing":
    "Bibliotheekvernieuwing na imports heeft de meldingsplugin van deze server nodig, die niet is geïnstalleerd. Open om hem te installeren",
  "settings.mediaServerPathMappings": "Padmappings",
  "settings.mediaServerPathMappingsHelp":
    "Elke regel wordt opgeslagen als serverpad => Scryer-pad.",
  "settings.mediaServerValidation": "Naam en basis-URL zijn verplicht.",
  "settings.noMediaServersFound": "Geen mediaserververbindingen gevonden.",
  "settings.capabilities": "Mogelijkheden",
  "settings.credentials": "Inloggegevens",
  "settings.apiKeyConfigured": "API-sleutel opgeslagen",
  "settings.apiKeyMissing": "API-sleutel ontbreekt",
  "settings.plexServerSelected": "Plex-server geselecteerd",
  "settings.plexServerMissing": "Plex-server niet geselecteerd",
  "settings.discoverPlexServers": "Inloggen met Plex om servers te vinden",
  "settings.plexServer": "Plex-server",
  "settings.plexServerDiscoveryEmpty":
    "Plex heeft geen toegankelijke servers teruggegeven.",
  "settings.plexServerDiscoveryRequired":
    "Log in met Plex en selecteer een server voordat je Plex-login, koppelen of auto-add inschakelt.",
  "settings.setupViaApiKey": "Instellen via API-sleutel",
  "settings.loginAsAdmin": "Inloggen als beheerder",
  "settings.clearSavedApiKey": "Opgeslagen API-sleutel wissen",
  "settings.adminUsername": "Beheerdersgebruikersnaam",
  "settings.adminPassword": "Beheerderswachtwoord",
  "settings.downloadClientCreate": "Downloadclient verbinden",
  "settings.downloadClientCreateNew": "Downloadclient verbinden",
  "settings.downloadClientUpdate": "Downloadclient bijwerken",
  "settings.downloadClientConfirmDiscardTitle":
    "Huidige aanpassingen aan de downloadclient verwerpen?",
  "settings.downloadClientConfirmDiscardDescription":
    "Je huidige aanpassingen aan de downloadclient gaan verloren.",
  "settings.downloadClientUseSsl": "SSL gebruiken",
  "settings.downloadClientUrlBase": "URL-basis",
  "settings.downloadClientUrlPreview": "Berekende basis-URL",
  "settings.downloadClientCategory": "Categorie",
  "settings.downloadClientRecentPriority": "Prioriteit recente wachtrij",
  "settings.downloadClientOlderPriority": "Prioriteit oudere wachtrij",
  "settings.downloadClientPriorityForce": "Geforceerd",
  "settings.downloadClientPriorityVeryHigh": "Zeer hoog",
  "settings.downloadClientPriorityHigh": "Hoog",
  "settings.downloadClientPriorityNormal": "Normaal",
  "settings.downloadClientPriorityLow": "Laag",
  "settings.downloadClientPriorityVeryLow": "Zeer laag",
  "settings.downloadClientPriority": "Prioriteit",
  "settings.downloadClientRemoveCompleted": "Voltooide verwijderen",
  "settings.downloadClientRemoveFailed": "Mislukte verwijderen",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "'Mislukte verwijderen' geldt voor downloads die in de client zijn mislukt. Een torrent waarvan Scryer de import weigerde, wordt altijd opgeruimd als een geïmporteerde: hij seedt tot zijn doel en daarna verwijdert de client hem.",
  "settings.downloadClientUseSslInfo":
    "Gebruik SSL/TLS bij verbinden met deze downloadclient.",
  "settings.downloadClientFilesystemPathMapping":
    "Koppeling van bestandssysteempaden (Geavanceerd)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Externe koppeling van mappen is zelden nodig. Gebruik dit alleen wanneer Scryer en deze downloadclient dezelfde downloadmap op verschillende bestandssysteempaden zien.",
  "settings.downloadClientRemotePathMappings": "Externe koppeling van mappen",
  "settings.downloadClientRemotePathMappingsHelp":
    "Elke regel wordt opgeslagen als EXTERN => LOKAAL.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Externe pad",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Pad gerapporteerd door de downloadclient.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Lokaal pad",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Pad dat Scryer op deze machine moet gebruiken.",
  "settings.downloadClientRemotePathMappingsAdd": "Koppeling toevoegen",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Nog geen koppelingen geconfigureerd. Voeg er een toe alleen als Scryer het pad van de downloadclient niet kan lezen.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Voorbeeld",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Extern pad is verplicht wanneer een koppeling aanwezig is.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Lokaal pad is verplicht wanneer een koppeling aanwezig is.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Lokaal pad moet een absoluut pad zijn.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Extern pad dupliceert een andere koppeling in deze client.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd ondersteunt een API-sleutel of gebruikersnaam/wachtwoord. Voor Decypharr is dit doorgaans host :8282, URL-basis /sabnzbd, gebruikersnaam = je Arr-URL, wachtwoord = je Arr-token.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "Voor NzbDav wijs je SAB-compatibele voltooide downloads naar het aangekoppelde completed-symlinks-pad, zorg dat Scryer dit aankoppelpunt lokaal kan lezen en voeg externe koppelingen toe als NzbDav een ander zichtbaar pad rapporteert.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "Voor Decypharr-ondersteunde qBittorrent gebruik je je Arr-URL als gebruikersnaam en je Arr-token als wachtwoord. Stel de overeenkomstige Arr-naam, zoals radarr of sonarr, in bij Downloadclient-routing voor die facet.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Import van voltooide downloads werkt alleen vanaf paden die Scryer lokaal kan lezen. Voor Decypharr en NzbDav importeert Scryer vanuit de voltooide symlinkmap gerapporteerd door de client, dus koppel dit pad aan Scryer en voeg externe koppelingen toe wanneer de gerapporteerde paden verschillen.",
  "settings.downloadClientNamePlaceholder": "Mijn downloadclient",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "bijv. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Status",
  "settings.downloadClientLastError": "Fout",
  "settings.downloadClientLastSeen": "Gezien {{time}}",
  "settings.downloadClientNoActivity": "Geen activiteit",
  "settings.downloadClientRoutingScope":
    "Downloadclientmetadata voor {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Globaal ingeschakeld",
  "settings.downloadClientRoutingEnabled": "Ingeschakeld",
  "settings.noDownloadClientsFound": "Geen downloadclients gevonden.",
  "settings.indexerRoutingScope": "Indexermetadata voor {{scope}}",
  "settings.indexerRoutingCategories": "Categorieën",
  "settings.indexerRoutingGloballyEnabled": "Globaal ingeschakeld",
  "settings.indexerRoutingEnabled": "Ingeschakeld",
  "settings.indexerRoutingCategoriesPlaceholder": "Categorieën selecteren",
  "settings.indexerRoutingNoIndexers": "Geen indexers gevonden.",
  "settings.indexerRoutingCustomCategories": "Aangepaste codes",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "Numerisch id uit de indexer caps",
  "settings.indexerRoutingCustomCategoryAdd": "Toevoegen",
  "settings.indexerRoutingIndexerCategories": "Ook op deze indexer",
  "settings.indexerCategorySeries": "Series",
  "settings.indexerCategoryMovies": "Films",
  "settings.indexerCategoryOther": "Overig",
  "settings.indexerCategoryForeign": "Buitenlands",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Sport",
  "settings.indexerCategoryAnime": "Anime",
  "settings.indexerCategoryDocumentary": "Documentaire",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Overig",
  "indexerCategory.labelCategory": "Categorie",
  "settings.downloadClientValidation": "Naam en host zijn verplicht.",
  "settings.downloadClientBaseUrlRequired":
    "Een geldige host en poort zijn verplicht.",
  "settings.folderTemplateLabel": "Maptemplate",
  "settings.folderTemplatePlaceholder": "Voorbeeld",
  "settings.folderTemplateRequired": "Maptemplate is verplicht.",
  "settings.seasonFolderTemplateLabel": "Maptemplate voor seizoenen",
  "settings.seasonFolderTemplatePlaceholder": "Seizoen {season}",
  "settings.seasonFolderTemplateRequired":
    "Maptemplate voor seizoenen is verplicht.",
  "settings.specialsFolderTemplateLabel": "Maptemplate voor specials",
  "settings.specialsFolderTemplatePlaceholder": "Specials",
  "settings.specialsFolderTemplateRequired":
    "Maptemplate voor specials is verplicht.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Maptemplate voor seizoenen moet {season} bevatten.",
  "settings.seasonFolderValidationUnknownToken":
    "Seizoensmaptemplates ondersteunen {season}, titel, jaar en externe ID-tokens. Ongeldig token: {{token}}",
  "settings.folderRenameSectionTitle": "Map hernoemen",
  "settings.folderValidationUnknownToken":
    "Maptemplates ondersteunen {title}, {year} en externe ID-tokens. Ongeldig token: {{token}}",
  "settings.folderValidationEmpty": "Maptemplate mag niet leeg zijn",
  "settings.folderValidationLeafTitleToken":
    "De laatste map in de template moet een titel- of extern ID-token bevatten",
  "settings.folderValidationIllegalCharacter":
    "Maptemplate bevat een ongeldig teken: {{character}}",
  "settings.renameTemplateLabel": "Template voor hernoemen",
  "settings.renameTemplateNoExtensionTitle": "Opslaan zonder {ext}?",
  "settings.renameTemplateNoExtensionDescription":
    "Deze template voor hernoemen bevat geen {ext}-token. Scryer voegt de extensie van elk bestand toe aan het einde van de naam.",
  "settings.renameTemplateNoExtensionConfirm": "Toch opslaan",
  "settings.renameTemplatePlaceholder": "Voorbeeld",
  "settings.renameTemplateRequired": "Template voor hernoemen is verplicht.",
  "settings.renameCollisionPolicyLabel": "Conflictbeleid",
  "settings.renameCollisionPolicySkip": "Overslaan",
  "settings.renameCollisionPolicyError": "Fout",
  "settings.renameCollisionPolicyReplaceIfBetter": "Vervangen indien beter",
  "settings.renameMissingMetadataPolicyLabel":
    "Beleid bij ontbrekende metadata",
  "settings.renameMissingMetadataPolicyFallbackTitle": "Terugvallen op titel",
  "settings.renameMissingMetadataPolicySkip": "Overslaan",
  "settings.renameSectionTitle": "Bestand hernoemen",
  "settings.renameReferenceTitle": "Referentie",
  "settings.renameReferenceTokens": "Tokens",
  "settings.renameReferenceFunctions": "Functies",
  "settings.renameReferenceFiles": "Bestanden",
  "settings.renameReferenceFolders": "Mappen",
  "settings.renameLiteralBracesLabel": "Letterlijke accolades",
  "settings.renameFunctionTruncateTitle": "Lengte",
  "settings.renameFunctionOptionalGroupTitle": "Optionele groep",
  "settings.renameOptionalGroupDescription":
    "Render de groep alleen wanneer het guard-token een waarde heeft. Optionele groepen kunnen niet genest worden.",
  "settings.renameFunctionWhitespaceTitle": "Witruimte",
  "settings.renameFunctionWhitespaceDescription":
    "Gebruik één spatiefilter om het scheidingsteken voor tokentekst te kiezen.",
  "settings.renameFunctionPaddingTitle": "Nummeropvulling",
  "settings.renameFunctionChainTitle": "Koppelen",
  "settings.renameFunctionBracesTitle": "Accolades",
  "settings.renameTruncateFilterLabel":
    "Beperk een token tot de eerste N tekens.",
  "settings.renameNumberPaddingLabel":
    "Vul numerische tokens aan tot N cijfers.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Vervang witruimte door underscores.",
  "settings.renameSpaceDotFilterLabel": "Vervang witruimte door punten.",
  "settings.renameSpaceDashFilterLabel": "Vervang witruimte door streepjes.",
  "settings.renameSpaceRemoveFilterLabel":
    "Verwijder witruimte uit de tokenwaarde.",
  "settings.renameFilterChainLabel": "Voer filters van links naar rechts uit.",
  "settings.renameTokenTitle": "Titelnaam",
  "settings.renameTokenYear": "Jaar van uitgave",
  "settings.renameTokenTitleWithYear":
    "Titelnaam gevolgd door het jaar, alleen toegevoegd als de naam er nog niet mee eindigt",
  "settings.renameTokenTitleWithoutYear":
    "Titelnaam zonder een jaartal aan het einde",
  "settings.renameTokenQuality": "Kwaliteit (bijv. 1080p)",
  "settings.renameTokenEdition": "Editie (bijv. Director's Cut)",
  "settings.renameTokenImdbId": "IMDb ID",
  "settings.renameTokenTmdbId": "TMDb ID",
  "settings.renameTokenTvdbId": "TVDb ID",
  "settings.renameTokenAnidbId": "AniDB ID",
  "settings.renameTokenMalId": "MAL ID",
  "settings.renameTokenAnilistId": "AniList ID",
  "settings.renameTokenSource": "Bron (bijv. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange":
    "Dynamisch bereik (bijv. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Release-revisie (Proper/REPACK)",
  "settings.renameTokenIs3d": "3D-aanduiding",
  "settings.renameTokenVideoCodec": "Video-codec (bijv. x265)",
  "settings.renameTokenAudioCodec": "Audio-codec (bijv. DTS)",
  "settings.renameTokenAudioChannels": "Audiokanalen (bijv. 5.1)",
  "settings.renameTokenSeason": "Seizoennummer",
  "settings.renameTokenSeasonOrder": "Seizoensvolgorde (verhaalpositie)",
  "settings.renameTokenSeasonName": "Seizoensnaam bij communitynummering",
  "settings.renameTokenEpisode": "Afleveringsnummer",
  "settings.renameTokenAbsoluteEpisode": "Absoluut afleveringsnummer",
  "settings.renameTokenEpisodeTitle": "Afleveringstitel",
  "settings.renameTokenGroup": "Releasegroep",
  "settings.renameTokenExt": "Bestandsextensie",
  "settings.renameValidationUnmatchedOpen":
    "Niet-gekoppelde openingsaccolade '{'",
  "settings.renameValidationUnmatchedClose":
    "Niet-gekoppelde sluitingsaccolade '}'",
  "settings.renameValidationUnknownToken": "Onbekend token: {{token}}",
  "settings.renameValidationInvalidPadding":
    "Voorloopnullen moeten een ASCII-geheel getal tussen 0 en 240 zijn: {{padding}}",
  "settings.renameValidationInvalidFilter": "Ongeldig tokenfilter: {{filter}}",
  "settings.renameValidationEmpty": "Hernoemsjabloon mag niet leeg zijn",
  "settings.renameValidationInvalidOptionalGroup": "Ongeldige optionele groep",
  "settings.renameValidationNestedOptionalGroup":
    "Optionele groepen kunnen niet genest worden",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Optionele groepen ondersteunen geen fallback-takken",
  "settings.mediaSettingsSaved": "Media-instellingen opgeslagen.",
  "rename.previewButton": "Hernoemen voorvertonen",
  "rename.previewing": "Voorvertonen…",
  "rename.applyButton": "Hernoemen toepassen",
  "rename.applying": "Toepassen…",
  "rename.currentPath": "Huidig",
  "rename.proposedPath": "Voorgesteld",
  "rename.planSummary":
    "{{total}} item(s), {{renamable}} hernoembaar, {{noop}} geen wijziging, {{conflicts}} conflicten, {{errors}} fouten",
  "rename.noRenamableFiles": "Geen bestanden hoeven hernoemd te worden.",
  "rename.blockedFiles":
    "{{count}} bestand(en) kunnen niet hernoemd worden en blokkeren het hernoemen van deze titel.",
  "rename.sampleNote":
    "Eerste {{shown}} van {{renamable}} te hernoemen bestanden getoond.",
  "settings.sectionTitle": "Instellingen • {{section}}",
  "settings.generalText": "Algemene applicatie-instellingen.",
  "settings.generalPlaceholder":
    "Configureer taal en andere globale voorkeuren.",
  "settings.dateTimeFormatLabel": "Datum- en tijdformaat",
  "settings.dateTimeFormatLocale": "Regionale standaard",
  "settings.dateTimeFormatIso24h": "JJJJ-MM-DD, 24-uurs",
  "settings.dateTimeFormatHelp":
    "Bepaalt hoe datums en tijden in de interface worden getoond.",
  "settings.historyRetentionTitle": "Geschiedenisbehoud",
  "settings.historyRetentionHelp":
    "Dit bewaart Scryers gebruikersgeschiedenis en audit trail. Wijzigingen worden toegepast bij de volgende opschoonrun.",
  "settings.historyRetentionExternalHelp":
    "Operationele opschoning van acquisitie-tijdelijke data blijft lopen, en dit regelt niet de geschiedenis die SABnzbd, NZBGet of Weaver bewaren.",
  "settings.keepHistoryForever": "Geschiedenis altijd bewaren",
  "settings.historyRetentionDaysHeader": "Geschiedenis bewaren gedurende",
  "settings.historyRetentionDaysSuffix": "dagen",
  "settings.securitySessionDurationSuffix": "dagen",
  "settings.generalSaved": "Algemene instellingen opgeslagen.",
  "settings.uiSaved": "Weergave-instellingen opgeslagen.",
  "settings.historyRetentionValidation":
    "Dagen voor geschiedenisbehoud moeten minstens 1 zijn, tenzij geschiedenis altijd bewaard wordt.",
  "settings.imageCacheTitle": "Afbeeldingscache",
  "settings.imageCacheMaxSizeLabel": "Grootte afbeeldingscache",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES is actief. Die waarde geldt; de opgeslagen limiet wordt toegepast zodra de environment override is verwijderd.",
  "settings.imageCacheMaxSizeValidation":
    "Maximale grootte van de afbeeldingscache moet minstens 1 MiB zijn.",
  "settings.clearImageCache": "Afbeeldingscache wissen",
  "settings.clearingImageCache": "Afbeeldingscache wissen…",
  "settings.imageCacheClearQueued": "Reset afbeeldingscache in wachtrij gezet.",
  "settings.pluginHttpTrustTitle": "Vertrouwde certificaten voor plugin-HTTPS",
  "settings.pluginHttpTrustAdvancedLabel": "Geavanceerde functie",
  "settings.pluginHttpTrustStoredCount": "{{count}} opgeslagen",
  "settings.pluginHttpTrustDescription":
    "Breid uitgaand HTTPS-vertrouwen voor WASM-plugins uit met extra private of zelfbeheerde certificaatautoriteiten.",
  "settings.pluginHttpTrustWarningTitle":
    "Gebruik dit alleen als je de certificaatautoriteit vertrouwt",
  "settings.pluginHttpTrustWarningBody":
    "Deze certificaten breiden HTTPS-vertrouwen uit voor uitgaande plugin-requests. Upload alleen certificaatautoriteitsbestanden die je beheert of expliciet vertrouwt.",
  "settings.pluginHttpTrustUploadButton": "Vertrouwde certificaten uploaden",
  "settings.pluginHttpTrustClearButton": "Alles wissen",
  "settings.pluginHttpTrustEmpty":
    "Geen extra vertrouwde certificaten geüpload.",
  "settings.pluginHttpTrustEntryLabel": "Vertrouwd certificaat",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "Het geüploade bestand bevatte geen PEM-certificaatblok of DER-certificaat.",
  "settings.pluginHttpTrustUploadTrailingText":
    "Het geüploade PEM-bestand bevatte onverwachte tekst buiten certificaten.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Het geüploade certificaat kon niet worden geparsed.",
  "settings.pluginHttpTrustUploadReadError":
    "Het geüploade certificaatbestand kon niet worden verwerkt.",
  "settings.languageChangeTitle": "Taal wijzigen",
  "settings.languageChangeWarning":
    "Overschakelen naar {{language}} downloadt metadata opnieuw voor alle titels in je bibliotheek (namen, beschrijvingen, sorteertitels) in de nieuwe taal. De interface wijzigt meteen, maar het kan tot 24 uur duren voordat alle taalinhoud is aangepast.",
  "settings.languageChangeConfirm": "Taal wijzigen",
  "settings.metadataRehydrationStarted":
    "Metadata-herladen gestart. Titels worden op de achtergrond bijgewerkt.",

  "theme.light": "Licht",
  "theme.dark": "Donker",
  "theme.system": "Systeem",

  "search.globalPlaceholder":
    "Zoek films, series, anime, acties en instellingen…",
  "search.globalPlaceholderNoLibrary":
    "Zoek films, series, anime, acties en instellingen…",
  "search.overlayPlaceholder":
    "Zoek in je bibliotheken, acties, instellingen en overal anders…",
  "search.overlayPlaceholderNoLibrary":
    "Zoek films, series, anime, acties en instellingen…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Globaal zoeken",
  "search.subtitle":
    "Zoek films, series, anime, je bibliotheek, acties en instellingen.",
  "search.subtitleNoLibrary":
    "Zoek films, series, anime, acties en instellingen.",
  "search.subtitleWithQuery": "Resultaten voor “{{query}}”",
  "search.statusLoading": "Zoeken naar “{{query}}”…",
  "search.statusResultOne": "1 resultaat voor “{{query}}”",
  "search.statusResultOther": "{{count}} resultaten voor “{{query}}”",
  "search.statusNoResults": "Geen treffers voor “{{query}}”",
  "search.tabAll": "Alles",
  "search.tabLibrary": "In bibliotheek",
  "search.inLibrary": "In bibliotheek",
  "search.actionsAndSettings": "Acties en instellingen",
  "search.alreadyInCollection": "al in je collectie",
  "search.resultCountOne": "1 resultaat",
  "search.resultCountOther": "{{count}} resultaten",
  "search.monitored": "Gemonitord",
  "search.unmonitored": "Niet gemonitord",
  "search.view": "Bekijken",
  "search.viewAll": "Alles bekijken",
  "search.add": "Toevoegen",
  "search.footerTip":
    "Niet gevonden? Probeer een andere term of controleer je indexers.",
  "search.searchTips": "Zoektips",
  "search.tipTitles":
    "Zoek op film-, serie- of animetitel, catalogusnaam, actie of instelling.",
  "search.tipTitlesNoLibrary":
    "Zoek op film-, serie- of animetitel, actie of instelling.",
  "search.tipTabs":
    "Gebruik tabbladen om resultaten te beperken tot je bibliotheek of één catalogustype.",
  "search.tipTabsNoLibrary":
    "Gebruik tabbladen om resultaten te beperken tot één catalogustype.",
  "search.tipIndexers":
    "Gebruik een bredere term voordat je indexers controleert voor titels die niet in metadata-resultaten staan.",
  "search.noMatchesFor": "Geen treffers voor “{{query}}”",
  "search.emptyHint":
    "Probeer een andere film-, serie- of animetitel, catalogusnaam, actie of instelling.",
  "search.emptyHintNoLibrary":
    "Probeer een andere film-, serie- of animetitel, actie of instelling.",
  "search.minimumQueryTitle": "Blijf typen",
  "search.minimumQueryHint":
    "Typ minstens 2 tekens om je bibliotheek en metadata te doorzoeken.",
  "search.minimumQueryHintNoLibrary":
    "Typ minstens 2 tekens om metadata te doorzoeken.",
  "search.noCatalogMatches": "Nog geen treffers in beheerde catalogus.",
  "search.noMetadataMatches": "Nog geen metadata-treffers in dit onderdeel.",
  "search.alreadyCataloged": "Al in catalogus",
  "search.cataloged": "In catalogus",
  "search.unavailable": "Niet beschikbaar",
  "search.configureAdd": "Toevoegopties configureren",
  "search.addConfigLibrary": "Bibliotheek",
  "search.addConfigQualityProfile": "Kwaliteitsprofiel",
  "search.addConfigInheritLibrary": "Bibliotheek overnemen",
  "search.addConfigRootFolder": "Rootmap",
  "search.addConfigSeasonFolder": "Seizoenmap",
  "search.addConfigMonitorType": "Monitortype",
  "search.addConfigNoQualityProfiles":
    "Geen kwaliteitsprofielen geconfigureerd.",
  "search.seasonFolder.enabled": "Ingeschakeld",
  "search.seasonFolder.disabled": "Uitgeschakeld",
  "search.monitorType.monitored": "Gemonitord",
  "search.monitorType.unmonitored": "Niet gemonitord",
  "search.monitorType.futureEpisodes": "Toekomstige afleveringen",
  "search.monitorType.missingAndFutureEpisodes":
    "Ontbrekend + toekomstige afleveringen",
  "search.monitorType.allEpisodes": "Alle afleveringen",
  "search.monitorType.none": "Geen",
  "search.monitorType.advanced": "Geavanceerd",

  "monitorSelection.seasons": "Seizoenen",
  "monitorSelection.seriesMovies": "Seriefilms",
  "monitorSelection.specials": "Specials",
  "monitorSelection.season": "Seizoen {{number}}",
  "monitorSelection.seasonNamed": "Seizoen {{number}}: {{name}}",
  "monitorSelection.selectAll": "Alles selecteren",
  "monitorSelection.clear": "Wissen",
  "monitorSelection.retry": "Opnieuw proberen",
  "monitorSelection.loading": "Seizoenen laden…",
  "monitorSelection.loadFailed": "Kon seizoenen voor deze titel niet laden.",
  "monitorSelection.noSeasons":
    "Er werden geen seizoenen voor deze titel teruggegeven.",
  "monitorSelection.unavailable":
    "Geavanceerd monitoren vereist een TVDB-match, die dit resultaat niet heeft.",
  "monitorSelection.emptyHint": "Kies minstens één seizoen of seriefilm.",
  "monitorSelection.summaryPrefix": "Aangevraagd: {{selection}}",
  "monitorSelection.summaryMovies": "Films: {{movies}}",
  "search.adding": "Toevoegen…",
  "search.request": "Aanvragen",
  "search.requesting": "Aanvragen…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Serie",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Metadata zoeken",

  "toast.catalogAdded": "Toegevoegd aan catalogus",
  "toast.catalogAddedAutoSearch": "Automatisch zoeken in wachtrij gezet.",
  "toast.releaseGrabbed": "Release opgehaald",
  "toast.titleImported": "Titel geïmporteerd",
  "toast.viewInCatalog": "Bekijken in catalogus",

  "label.back": "Terug",
  "label.close": "Sluiten",
  "label.copy": "Kopiëren",
  "label.copied": "Gekopieerd",
  "label.dismiss": "Negeren",

  "pwa.offline":
    "Je bent offline. Sommige functies zijn misschien niet beschikbaar.",
  "pwa.installApp": "Scryer installeren",
  "pwa.iosInstallHint":
    'Tik op de deelknop en kies "Zet op beginscherm" om te installeren.',
  "smgUpgrade.deprecatedTitle": "Scryer-update aanbevolen",
  "smgUpgrade.deprecatedBody":
    "Deze Scryer-versie nadert het einde van de ondersteuning. Werk binnenkort bij om Scryer te blijven gebruiken.",
  "smgUpgrade.blockedTitle": "Scryer-update vereist",
  "smgUpgrade.blockedBody":
    "Deze Scryer-versie wordt niet meer ondersteund. Werk nu bij om Scryer te blijven gebruiken.",
  "smgUpgrade.minimumVersion": "Minimaal ondersteunde versie: {{version}}",
  "smgUpgrade.deadline": "Einde ondersteuning: {{date}}",
  "smgUpdate.title": "Scryer-update beschikbaar",
  "smgUpdate.body": "Je draait {{current}}. Nieuwste is {{latest}}.",
  "smgUpdate.releaseNotes": "Uitgaveopmerkingen",

  "title.addAndQueue": "Titel toevoegen en in wachtrij zetten",
  "title.addToCatalog": "Toevoegen aan catalogus",
  "title.name": "Titelnaam",
  "title.namePlaceholder": "Zoek TVDB op titel",
  "title.facet": "Facet",
  "title.manageMovies": "Films beheren",
  "title.manageSeries": "Series beheren",
  "title.manageAnime": "Anime beheren",
  "title.monitored": "Gemonitord",
  "title.unmonitored": "Niet gemonitord",
  "title.ended": "Afgelopen",
  "title.continuing": "Lopend",
  "title.upcoming": "Binnenkort",
  "title.backToFacet": "Terug naar {{facet}}",
  "title.notFound": "Titel niet gevonden.",
  "title.noPoster": "Geen poster",
  "title.addedAt": "Toegevoegd {{date}}",
  "title.monitorAction": "Monitoren",
  "title.unmonitorAction": "Stoppen met monitoren",
  "title.renameAction": "Hernoemen",
  "title.filterPlaceholder": "Beheerde titels filteren",
  "title.loading": "Geen gegevens geladen",
  "title.noManaged": "Geen titels gevonden voor dit onderdeel.",
  "title.statusTemplate": "{{count}} titel(s) geladen.",
  "title.contextPanelTitle": "Titeldetails",
  "title.contextTitleList": "Titellijst",
  "title.contextListDisclosure": "Lijst",
  "title.showTitleList": "Lijst tonen",
  "title.sortBy": "Sorteren op",
  "title.sortAscending": "Oplopend",
  "title.sortDescending": "Aflopend",
  "title.sameFilmAsSeriesMovie":
    "Wordt ook gevolgd als film van de serie {{titles}}.",
  "title.sameFilmAsMovieTitle": "Wordt ook gevolgd als film: {{titles}}.",
  "title.sameFilmBeforeAdd":
    "Wordt al gevolgd als film van de serie {{titles}}.",
  "title.sameFilmMarker": "Wordt ook gevolgd als film",
  "title.hideTitleList": "Lijst verbergen",
  "title.contextForYouTitle": "Ontdekken",
  "title.contextForYouTop": "Top",
  "title.contextForYouTopMoviesThisWeek": "Topfilms deze week",
  "title.contextForYouTopSeriesThisWeek": "Topseries deze week",
  "title.contextForYouTopAnimeThisWeek": "Topanime deze week",
  "title.contextForYouGenre": "Omdat je van {{genre}} houdt",
  "title.contextForYouTag": "Omdat je van {{tag}} houdt",
  "title.contextForYouAcclaimed": "Bekroond – niet in je bibliotheek",
  "title.contextForYouCompleteCollection": "Maak de collectie compleet",
  "title.contextForYouReasonTop": "Sterke bibliotheekmatch",
  "title.contextForYouReasonWeekly": "Wekelijks bibliotheeksignaal",
  "title.contextForYouReasonGenre": "Past bij je {{genre}}-plank",
  "title.contextForYouReasonTag": "Past bij je {{tag}}-plank",
  "title.contextForYouReasonAcclaimed":
    "Hoog gewaardeerd en niet in je bibliotheek",
  "title.contextForYouReasonCollection": "Deel van een collectie die je hebt",
  "title.contextForYouEmptyTitle": "Nog geen aanbevelingen",
  "title.contextForYouEmptyBody":
    "Voeg titels toe of scan ze om deze bibliotheekweergave op te bouwen.",
  "title.topBilledCast": "Hoofdcast",
  "title.dubCast": "Dubcast",
  "title.dubCastLanguage": "Taal",
  "title.contextMoreLikeThis": "Meer zoals dit",
  "title.contextBlockedReleases": "Geblokkeerde releases",
  "title.contextAdded": "Toegevoegd",
  "title.columns": "Kolommen",
  "title.toggleColumns": "Kolommen wisselen",
  "title.table.groupCore": "Kern",
  "title.table.groupRatings": "Beoordelingen",
  "title.table.groupMedia": "Media",
  "title.table.groupOperational": "Operationeel",
  "title.table.facet": "Facet",
  "title.table.library": "Bibliotheek",
  "title.table.monitored": "Gemonitord",
  "title.table.qualityTier": "Kwaliteit",
  "title.table.profile": "Profiel",
  "title.table.episodes": "Afleveringen",
  "title.table.year": "Jaar",
  "title.table.runtime": "Speelduur",
  "title.table.avgRuntime": "Gem. speelduur",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} afleveringen",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} afleveringen (totaal: {{total}})",
  "title.table.status": "Status",
  "title.table.root": "Root",
  "title.table.popularity": "Populariteit",
  "title.table.resolution": "Resolutie",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Audio-codec",
  "title.table.size": "Grootte",
  "title.viewModeToggle": "Weergavemodus",
  "title.viewModeCompact": "Compact",
  "title.viewModePosterTable": "Lijst",
  "title.viewModePoster": "Posterview",
  "title.viewModeGraph": "Grafiekweergave",
  "libraryGraph.regionLabel": "Bibliotheekgraaf",
  "libraryGraph.resetView": "Graaf passend maken",
  "libraryGraph.clustersLabel": "Clusters",
  "libraryGraph.clusterAroundTitle": "Rond {{title}}",
  "libraryGraph.unplaced": "Niet-ingedeelde titels",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}} titels)",
  "libraryGraph.linkedBy": "Verbonden door",
  "libraryGraph.empty":
    "Geen enkele titel in deze weergave staat al in de bibliotheekgraaf.",
  "libraryGraph.edgeKind.semantic": "Vergelijkbaar",
  "libraryGraph.edgeKind.sequel": "Vervolg",
  "libraryGraph.edgeKind.prequel": "Prequel",
  "libraryGraph.edgeKind.coWatch": "Vaak samen bekeken",
  "libraryGraph.edgeKind.relation": "Verwant",
  "libraryGraph.edgeKind.affinity": "Gedeelde interesse: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Gedeelde interesse",
  "libraryGraph.edgeKind.other": "Gekoppeld",
  "libraryGraph.edgeKind.recommendation": "Aanbevolen",
  "libraryGraph.notBuilt": "De bibliotheekgraaf is nog niet opgebouwd.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Deze titel kan niet verder worden verkend.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Deze titel past niet bij het mediatype van deze bibliotheek en kan hier niet worden verkend.",
  "libraryGraph.moreLikeThisEmpty": "Nog niets vergelijkbaars.",
  "libraryGraph.backToOverview": "Terug naar overzicht",
  "libraryGraph.findingMoreLikeThis": "Vergelijkbare titels zoeken…",
  "libraryGraph.reason.recommendedBy": "Aanbevolen op {{sources}}",
  "libraryGraph.reason.similarOn": "Vergelijkbaar op {{sources}}",
  "libraryGraph.reason.shares": "Gedeeld: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Aanbevelingsgroepen",
  "libraryGraph.notInLibrary": "Niet in je bibliotheek",
  "libraryGraph.inLibrary": "In je bibliotheek",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, niet in je bibliotheek",
  "libraryGraph.trailLabel": "Verkend",
  "libraryGraph.canvasLabel":
    "Bibliotheekgraaf. Gebruik de pijltjestoetsen om tussen titels in een cluster te wisselen en Enter om er een te openen.",
  "title.bulkSelectionCount": "{{count}} geselecteerd",
  "title.bulkSelectionPanelTitle": "Bulkselectie",
  "title.bulkEditTitle": "Geselecteerde titels bewerken",
  "title.bulkEditDescription":
    "Wijzigingen toepassen op {{count}} geselecteerde titels.",
  "title.bulkDeleteTitle": "Geselecteerde titels verwijderen",
  "title.bulkDeleteDescription":
    "Verwijder {{count}} geselecteerde titels uit de catalogus.",
  "title.bulkRenameTitle": "Geselecteerde titels hernoemen",
  "title.bulkRenameDescription":
    "Hernoemingen voorvertonen en toepassen voor {{count}} geselecteerde titels.",
  "title.selectTitle": "{{name}} selecteren",
  "title.selectAllTitles": "Alle zichtbare titels selecteren",
  "title.seasonMonitored": "Seizoen gemonitord",
  "title.episodeMonitored": "Aflevering gemonitord",
  "title.seriesMovieMonitored": "Seriefilm gemonitord",
  "title.deleteFilesOnDisk": "Bestanden permanent van schijf verwijderen",
  "title.seasonsAndEpisodes": "Seizoenen en afleveringen",
  "title.noTrackedSeasons":
    "Er worden nog geen seizoenen voor deze show gevolgd.",
  "title.fetchingData": "Gegevens ophalen",
  "title.files": "Bestanden",
  "title.noFilesTracked": "Geen bestanden gevolgd.",
  "title.noFilesTrackedHint":
    "Voer een bibliotheekscan uit om bestanden op schijf te detecteren.",
  "title.configureRootFoldersHint":
    "Configureer je root-datamappen in facetinstellingen voordat je deze bibliotheek scant.",
  "title.invalidRootFoldersTitle": "Eén of meer rootmappen zijn ongeldig.",
  "title.invalidRootFoldersHint":
    "Herstel je geconfigureerde root-datamappen in facetinstellingen voordat je een bibliotheekscan uitvoert.",
  "title.configureRootFoldersButton": "Root-datamappen configureren",
  "title.descriptionUnavailable": "Geen beschrijving beschikbaar.",
  "title.canon": "Canon",
  "title.mixed": "Gemengd",
  "title.specials": "Specials",
  "title.seasonNumber": "Seizoen {{number}}",
  "title.episodeRange": "Afleveringen {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} aflevering",
  "title.episodeCountOther": "{{count}} afleveringen",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} releases · {{indexerCount}} indexers doorzocht",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} releases · {{done}}/{{total}} indexers",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} releases · {{searched}}/{{total}} indexers doorzocht",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} indexer(s) mislukt: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} indexer(s) overgeslagen: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} indexer(s) deels doorzocht, boven hun querylimiet: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: kan over {{seconds}} s opnieuw worden gevraagd",
  "indexerSearch.skipReason.queryBudget": "Boven de querylimiet",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Boven de querylimiet tot {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Boven de querylimiet, opnieuw over {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Deels doorzocht: de querylimiet hield de overige verzoeken tegen. Resultaten van de verzonden verzoeken blijven behouden.",
  "title.noReleasesFound": "Geen releases gevonden voor {{name}}.",
  "title.searchNeedsDownloadClientTitle": "Zoeken vereist een downloadclient",
  "title.searchNeedsDownloadClientDescription":
    "Configureer minstens één downloadclient voordat je zoeken of interactief zoeken gebruikt vanaf deze titelpagina.",
  "title.searchNeedsDownloadClientAction": "Downloadclients openen",
  "title.qualityProfile": "Kwaliteitsprofiel",
  "title.rootFolder": "Rootmap",
  "title.catalogFilters.allRootFolders": "Alle rootmappen",
  "title.catalogFilters.selectedCount": "{{count}} geselecteerd",
  "title.catalogFilters.minimumYear": "Minimaal releasejaar",
  "title.catalogFilters.maximumYear": "Maximaal releasejaar",
  "title.catalogFilters.loadError": "Filteropties konden niet worden ververst.",
  "title.catalogFilters.retry": "Filteropties opnieuw proberen",
  "title.defaultRootFolder": "Standaard ({{path}})",
  "title.inheritDefault": "Standaard overnemen",
  "title.monitoredSection": "Gemonitorde {{facet}}",
  "title.searchReleasesAction": "Releases zoeken",
  "title.queueLatest": "Nieuwste in wachtrij",
  "search.addConfigRequiredAudio": "Vereiste audiotaal",
  "search.addConfigPreferredAudio": "Voorkeursaudiotaal",
  "search.addConfigAudioChoose": "Talen kiezen",
  "search.addConfigAudioRequireNone": "Geen vereisen",
  "title.preferredAudioLanguages": "Voorkeursaudiotalen",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer herkent die audiotaal niet.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "De sleutel voor automatische back-ups kan niet worden gewist zolang automatische back-ups aanstaan. Zet automatische back-ups eerst uit.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Dit mediatype heeft geen standaardbibliotheek.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "De standaardbeschikbaarheid van films moet announced, in_cinemas of released zijn.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Elke routeringsvermelding voor downloadclients moet een downloadclient noemen.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Elke routeringsvermelding voor indexers moet een indexer noemen.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "‘Specials & OVA's monitoren’ is alleen beschikbaar voor animebibliotheken.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Kies een persona als deze instelling niet van globaal overerft.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "‘.plexmatch schrijven bij import’ is alleen beschikbaar voor series en anime.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "‘.plexmatch schrijven bij import’ is alleen beschikbaar voor serie- en animebibliotheken.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED":
    "Een kwaliteitsprofiel is vereist.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Kies een kwaliteitsprofiel als deze instelling niet van globaal overerft.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Geen enkele geïnstalleerde ondertitelplug-in ondersteunt dit aanbiedertype.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "De instellingen van de ondertitelaanbieder moeten een geldig JSON-object zijn.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Deze ondertitelaanbieder is niet ingesteld.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer herkent de audiotaal van een route niet.",
  "requests.requestedAudioLanguages": "Aangevraagde audiotalen",
  "requests.requestedRequiredAudio": "Vereist: {{languages}}",
  "requests.requestedPreferredAudio": "Voorkeur: {{languages}}",
  "title.requiredAudioLanguages": "Vereiste audiotalen",
  "title.originalAudioLanguagePerTitle": "Oorspronkelijke taal (per titel)",
  "title.requiredAudioLanguagesFacetInfo":
    "Deze talen worden afgedwongen tijdens releasekeuze en importvalidatie voor dit facet.",
  "title.fixMatchHeading": "Metadatamatch herstellen",
  "title.fixMatchAction": "Match herstellen",
  "title.fixMatchDescriptionMovie":
    "Herstel de TVDB-match voor deze film. Lokale titel en mapnaam blijven hetzelfde.",
  "title.fixMatchDescriptionSeries":
    "Herstel de TVDB-match voor deze titel. Lokale titel en mapnaam blijven hetzelfde.",
  "title.fixMatchDialogTitle": "Match herstellen",
  "title.fixMatchDialogDescription":
    "Herstel de TVDB-match voor {{name}}. De lokale titel en mapnaam blijven hetzelfde. Series en anime bouwen seizoenen en afleveringen intern opnieuw op.",
  "title.fixMatchUnnamed": "deze titel",
  "title.fixMatchSearchPlaceholder": "TVDB-titels zoeken",
  "title.fixMatchCurrentTvdbId": "Huidige TVDB ID",
  "title.fixMatchCurrentTvdbNone": "geen",
  "title.fixMatchSearching": "Metadata zoeken…",
  "title.fixMatchNoResults": "Geen metadata-treffers gevonden.",
  "title.fixMatchSelected": "Geselecteerd",
  "title.fixMatchChoose": "Kiezen",
  "title.fixMatchApplying": "Match herstellen…",
  "title.fixMatchApply": "Match toepassen",
  "title.fixMatchSearchFailed": "Metadata zoeken mislukt.",
  "title.fixMatchApplyFailed": "Titelmatch herstellen mislukt.",

  "pendingImports.title": "Openstaande imports",
  "pendingImports.description":
    "Los niet-gematchte items op schijf op voor {{facet}} door de juiste metadatamatch te kiezen.",
  "pendingImports.unresolvedCountOne": "1 onopgelost",
  "pendingImports.unresolvedCountOther": "{{count}} onopgelost",
  "pendingImports.loading": "Openstaande imports laden…",
  "pendingImports.loadFailed": "Openstaande imports laden mislukt.",
  "pendingImports.empty": "Geen openstaande imports voor dit facet.",
  "pendingImports.path": "Pad",
  "pendingImports.searchPlaceholder": "Metadatatitels zoeken",
  "pendingImports.searchYearLabel": "Jaar",
  "pendingImports.searchYearPlaceholder": "Jaar",
  "pendingImports.searchYearClear": "Jaar wissen",
  "pendingImports.searchYearHint":
    "Het jaar komt uit de scan. Wis het om de zoekopdracht te verbreden als het jaartal in de bestandsnaam fout is.",
  "pendingImports.searching": "Metadata zoeken…",
  "pendingImports.searchFailed": "Metadata zoeken mislukt.",
  "pendingImports.searchRequestFailed":
    "Metadata-zoekopdracht mislukt: {{error}}",
  "pendingImports.noSearchResults": "Geen metadata-treffers gevonden.",
  "pendingImports.searchAction": "Zoeken en matchen",
  "pendingImports.match": "Matchen",
  "pendingImports.alreadyInLibrary": "Al in deze bibliotheek",
  "pendingImports.attachToExistingTitle": "Koppelen aan bestaande titel",
  "pendingImports.attachSuccess": "Openstaande import gekoppeld aan {{name}}.",
  "pendingImports.ignoredSection": "Genegeerde imports",
  "pendingImports.ignore": "Negeren",
  "pendingImports.ignoreConfirmTitle": "Import negeren?",
  "pendingImports.ignoreSuccess": "Import genegeerd voor {{name}}.",
  "pendingImports.ignoreFailed": "Openstaande import negeren mislukt.",
  "pendingImports.resolveSuccess": "Openstaande import opgelost voor {{name}}.",
  "pendingImports.resolveFailed": "Openstaande import oplossen mislukt.",
  "pendingImports.prev": "Vorige",
  "pendingImports.next": "Volgende",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Bibliotheek:",
  "pendingImports.knownTitle": "Bekende titel:",
  "pendingImports.reason.title_already_owns_another_folder":
    "Titel heeft al een andere map",
  "pendingImports.ownershipConflictHelp":
    "De media van deze titel staan in een andere map, en een titel heeft precies één map. Verplaats dit bestand naar de map van de titel (of verwijder deze dubbele map) en scan opnieuw; gebruik Negeren om het te verbergen. Als dit een andere film is die alleen de naam deelt (een remake of het origineel), matcht een rescan na update 0.18.13 het vanzelf.",
  "pendingImports.bindEpisodes": "Afleveringen koppelen",
  "pendingImports.bindPreviewLoadFailed":
    "Koppelingsvoorvertoning laden mislukt",
  "pendingImports.bindFailed": "Openstaande import koppelen mislukt.",
  "pendingImports.selectAtLeastOneEpisode":
    "Selecteer minstens één aflevering.",
  "pendingImports.loadingEpisodeBindings": "Afleveringskoppelingen laden…",
  "pendingImports.parsedHints": "Geparseerde hints:",
  "pendingImports.parsedHintSeason": " seizoen {{season}}",
  "pendingImports.parsedHintEpisodes": " • afleveringen {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • absoluut {{absolute}}",
  "pendingImports.useSuggested": "Suggestie gebruiken",
  "pendingImports.specials": "Specials",
  "pendingImports.seasonNumber": "Seizoen {{number}}",
  "pendingImports.selectSeason": "Seizoen selecteren",
  "pendingImports.bindSelectedEpisodes": "Geselecteerde afleveringen koppelen",
  "pendingImports.episodeNumberLabel": "Aflevering {{number}}",

  "tvdb.searchResults": "Metadata-zoekresultaten",
  "tvdb.searchPrompt": "Zoek metadata door hierboven een titel in te voeren.",
  "tvdb.searchByTvdb": "Metadata zoeken",

  "nzb.searchResultsFor": "NZB-resultaten voor {{name}}",
  "nzb.audioLanguagePreferred": "Voorkeurstaal",
  "nzb.audioLanguagePreferredRank": "Voorkeurstaal #{{rank}}",
  "nzb.audioLanguageNotPreferred": "Geen voorkeurstaal",
  "nzb.audioLanguageOptionalHits": "+{{count}} optioneel",
  "nzb.audioLanguageHint":
    "Hoe deze release scoort tegenover de voorkeuren voor audiotaal",
  "nzb.noResultsYet": "Nog geen release-treffers.",
  "nzb.searchFailed": "Release-zoekopdracht mislukt.",
  "nzb.queue": "In wachtrij",
  "nzb.queueAdditionalFile": "Als extra bestand in wachtrij zetten",
  "nzb.noConsideredResults": "Geen releases passeerden het kwaliteitsprofiel.",
  "nzb.showScoringLog": "Scoringlog tonen",
  "nzb.hideScoringLog": "Scoringlog verbergen",
  "nzb.score": "Score",
  "nzb.size": "Grootte",
  "nzb.scoringLog": "Scoringlog",
  "nzb.total": "Totaal",

  "media.posterAlt": "Poster van {{name}}",

  "activity.filterBarLabel": "Filter downloadactiviteit",
  "activity.import": "Import",
  "activity.activity": "Activiteit",
  "activity.history": "Geschiedenis",
  "activity.importFilter.pending": "In afwachting",
  "activity.importFilter.blocked": "Geblokkeerd",
  "activity.importFilter.failed": "Mislukt",
  "activity.activityFilter.downloading": "Downloaden",
  "activity.activityFilter.queued": "In wachtrij",
  "activity.activityFilter.paused": "Gepauzeerd",
  "activity.activityFilter.postProcessing": "Post-processing",
  "activity.activityFilter.seeding": "Seeden",
  "activity.activityFilter.warning": "Waarschuwing",
  "activity.historyFilter.all": "Alles",
  "activity.scryerSubmitted": "Scryer ingediend",
  "activity.selectAllImportItems": "Alle importitems selecteren",
  "activity.selectImportItem": "Importitem selecteren",
  "activity.selectedImportCount": "{{count}} geselecteerd",
  "activity.importEmpty": "Geen importitems.",
  "activity.activityEmpty": "Geen actieve downloads.",
  "activity.queueStale":
    "Wachtrijgegevens zijn verouderd; laatste succesvolle verversing getoond.",
  "queue.title": "Titel",
  "queue.client": "Client",
  "queue.status": "Status",
  "queue.source": "Bron",
  "queue.progress": "Voortgang",
  "queue.size": "Grootte",
  "queue.state.queued": "In wachtrij",
  "queue.state.downloading": "Downloaden",
  "queue.state.verifying": "Verifiëren",
  "queue.state.repairing": "Repareren",
  "queue.state.extracting": "Uitpakken",
  "queue.state.postProcessing": "Post-processing",
  "queue.state.paused": "Gepauzeerd",
  "queue.state.completed": "Voltooid",
  "queue.state.importedSeeding": "Geïmporteerd · Seeding",
  "queue.state.importing": "Importeren",
  "queue.state.importPending": "Import in afwachting",
  "queue.state.importBlocked": "Import geblokkeerd",
  "queue.state.warning": "Waarschuwing",
  "queue.state.failed": "Mislukt",
  "queue.state.ignored": "Genegeerd",
  "queue.state.unknown": "Onbekend",
  "queue.manualImport": "Handmatige import",
  "queue.manualImporting": "In wachtrij zetten…",
  "queue.transfer.copying": "Kopiëren",
  "queue.transfer.extracting": "Uitpakken",
  "queue.transfer.finalizing": "Afronden",
  "queue.manualImportQueued": "Handmatige import in wachtrij gezet.",
  "queue.manualImportFailed": "Handmatige import mislukt.",
  "queue.manualImportMultipleEpisodes": "Meerdere afleveringen in dit bestand",
  "queue.manualImportMultipleEpisodesLabel":
    "Meerdere afleveringen aan dit bestand toewijzen",
  "queue.manualImportApplySuggestions": "Suggesties op alles toepassen",
  "queue.manualImportApplySuggestionsSelected":
    "Suggesties op selectie toepassen",
  "queue.manualImportSelectAll": "Alles selecteren",
  "queue.manualImportSelectNone": "Niets selecteren",
  "queue.manualImportSelectInvert": "Selectie omkeren",
  "queue.manualImportSelectMatching": "Overeenkomende selecteren",
  "queue.manualImportSelectMatchingLabel": "Bestandsnaam bevat…",
  "queue.manualImportSelectedCount": "{{count}} geselecteerd",
  "queue.manualImportSkipSelected": "Selectie overslaan",
  "queue.manualImportAssignSelected": "Doel toewijzen aan selectie…",
  "queue.manualImportVerdict.UPGRADE": "Upgrade",
  "queue.manualImportVerdict.EQUAL": "Zelfde kwaliteit",
  "queue.manualImportVerdict.DOWNGRADE": "Downgrade",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Nieuw bestand",
  "queue.manualImportVerdictEstimated": "geschat",
  "queue.removeFailed": "Mislukte verwijderen",
  "queue.manualImportTooltip":
    "Handmatige import is beschikbaar voor wachtrijitems die aandacht vereisen.",
  "queue.releaseTitle": "Release",
  "queue.blockReason": "Blokkeringsreden",
  "queue.blockReasonFallbackUnassigned":
    "Automatische import kon geen bibliotheektitel identificeren. Wijs een titel toe om verder te gaan.",
  "queue.blockReasonFallbackEpisodic":
    "Automatische import kon geen unieke seizoen- en afleveringskoppeling bepalen. Open Handmatige import en wijs het juiste seizoen en de juiste aflevering toe.",
  "queue.blockReasonFallbackReview":
    "Automatische import vereist operatorcontrole. Open Handmatige import en bevestig de bestandskoppeling om verder te gaan.",
  "queue.seeding.stateSeeding": "Seeden",
  "queue.seeding.stateGoalMet": "Seeddoel bereikt",
  "queue.seeding.stateHeldPrivate": "Seeding · privé",
  "queue.seeding.stateNeverRemove": "Altijd seeden",
  "queue.seeding.ratio": "Ratio {{value}}",
  "queue.seeding.seedTime": "Geseed {{value}}",
  "queue.seeding.private": "Privé tracker",
  "queue.seeding.privateTooltip":
    "Privé tracker. Scryer verwijdert deze torrent nooit zelfstandig uit de client, tenzij een seedingprofieldoel is bereikt.",
  "queue.errorCode": "Foutcode",
  "queue.showDetails": "Details tonen",
  "queue.hideDetails": "Details verbergen",
  "queue.assignTitle": "Titel toewijzen",
  "queue.reassignTitle": "Titel wijzigen",
  "queue.assignTitleTitle": "Downloadtitel toewijzen",
  "queue.assignTitleDescription":
    "Kies de bibliotheektitel waartoe deze geblokkeerde download hoort. Scryer controleert de import opnieuw na toewijzing.",
  "queue.assignTitlePlaceholder": "Titels zoeken…",
  "queue.assignTitleResults": "Overeenkomende titels",
  "queue.assignTitleEmpty": "Geen overeenkomende titels gevonden.",
  "queue.assignTitleQueued":
    "Titel toegewezen. Import wordt opnieuw geëvalueerd.",
  "queue.assignTitleFailed": "Titel toewijzen mislukt.",
  "queue.assignTitleBeforeImport":
    "Wijs een titel toe voordat je handmatige import start.",
  "queue.ignore": "Negeren",
  "queue.ignoreSuccess": "Download genegeerd.",
  "queue.ignoreFailed": "Download negeren mislukt.",
  "queue.releaseHeldSources": "Vastgehouden bronnen vrijgeven",
  "queue.releaseHeldSourcesConfirmTitle": "Vastgehouden bronnen vrijgeven?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} in {{client}} is geïmporteerd, maar de bronnen worden nog vastgehouden. Vrijgeven heft de blokkade op voor elke import van deze download. Tijdelijke uitpakmappen worden alleen verwijderd als elke video erin is geïmporteerd en niets anders ze gebruikt.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} is ingesteld om voltooide downloads te verwijderen. Zodra Scryer de import bevestigt, worden deze download en zijn bestanden uit de downloadclient verwijderd.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} is ingesteld om voltooide downloads te bewaren, dus deze download blijft in de downloadclient.",
  "queue.releaseHeldSourcesSuccess": "Vastgehouden bronnen vrijgegeven.",
  "queue.releaseHeldSourcesFailed": "Vastgehouden bronnen vrijgeven mislukt.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "De bronnen worden bewaard voor ondertitels die nog aandacht nodig hebben. Vrijgeven stopt het wachten en wist de waarschuwing.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "De bronnen worden bewaard omdat het verwijderen van de bestanden die deze import verving niet is voltooid.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "Het uitpakken van archieven is voor deze download mislukt en de niet-uitgepakte archieven zijn nooit geïmporteerd. Vrijgeven markeert de download alleen als geïmporteerd, waarna de downloadclient hem mag verwijderen, als bewezen is dat elk verwacht bestand is geïmporteerd; alles wat nooit is geïmporteerd, wordt ermee verwijderd.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer weet niet waarom deze bronnen worden vastgehouden. Vrijgeven markeert de download alleen als geïmporteerd, waarna de downloadclient hem mag verwijderen, als bewezen is dat elk verwacht bestand is geïmporteerd; alles wat nooit is geïmporteerd, wordt ermee verwijderd.",
  "queue.releaseHeldSourcesTitles": "Deze vrijgave betreft: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} verwijdert voltooide downloads zodra aan de seedvereisten is voldaan. Zodra Scryer de import bevestigt, worden deze download en zijn bestanden verwijderd wanneer het seeden klaar is.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer kon niet bepalen wat {{client}} na het vrijgeven met deze download doet.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Vastgehouden bronnen vrijgegeven. De download is niet volledig geïmporteerd, dus hij is teruggezet naar importeren en er is niets verwijderd.",
  "queue.releaseHeldSourcesNotSettled":
    "Vastgehouden bronnen vrijgegeven, maar de download kon niet worden bijgewerkt. Geef opnieuw vrij om af te ronden.",
  "queue.releaseHeldSourcesUnproven":
    "Vastgehouden bronnen vrijgegeven, maar niets bewijst dat elk bestand van de download is geïmporteerd, dus hij is niet als geïmporteerd gemarkeerd en er is niets opgeruimd. Importeer de rest of verwijder hem zelf.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Vastgehouden bronnen vrijgegeven, maar de download is niet afgerond en er is niets opgeruimd.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Sommige tijdelijke uitpakmappen zijn behouden: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "eigenaarschap kon niet worden bevestigd",
  "queue.releaseHeldSourcesPreservedUnsafe": "onverwachte of onleesbare inhoud",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "bevat een video die nooit is geïmporteerd",
  "queue.releaseHeldSourcesPreservedInUse": "nog nodig voor een andere import",
  "queue.releaseHeldSourcesPreservedUnverified":
    "geïmporteerde bestanden konden niet worden bevestigd",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "verwijderen mislukt",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "de download is niet aantoonbaar geïmporteerd",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "niet elke map kon worden gecontroleerd",
  "queue.markFailedSearchAgain": "Blokkeer, verwijder gegevens en zoek opnieuw",
  "queue.markFailedOnly": "Blokkeer en verwijder gegevens",
  "queue.markFailedSearchSuccess":
    "Blokkeren en gegevens verwijderen aangevraagd; opnieuw zoeken ingeschakeld.",
  "queue.markFailedOnlySuccess":
    "Blokkeren en gegevens verwijderen aangevraagd zonder opnieuw te zoeken.",
  "queue.markFailedFailed": "Download als mislukt markeren mislukt.",
  "queue.bulkIgnoreSuccess": "{{count}} downloads genegeerd.",
  "queue.bulkIgnorePartial":
    "{{count}} downloads genegeerd; {{failed}} mislukt.",
  "queue.bulkIgnoreFailed": "Geselecteerde downloads negeren mislukt.",
  "queue.pause": "Pauzeren",
  "queue.pauseSuccess": "Download gepauzeerd.",
  "queue.pauseFailed": "Download pauzeren mislukt.",
  "queue.resume": "Hervatten",
  "queue.resumeSuccess": "Download hervat.",
  "queue.resumeFailed": "Download hervatten mislukt.",
  "queue.deleting": "Verwijderen…",
  "queue.deleteQueued": "Verwijderen uit downloader in wachtrij gezet.",
  "queue.deleteFailed": "Download uit downloader verwijderen mislukt.",
  "queue.removeFromDownloader": "Uit downloader verwijderen",
  "queue.deleteConfirmTitle": "Uit downloader verwijderen",
  "queue.deleteConfirmDescription":
    "Deze download uit de downloader verwijderen? Hij wordt genegeerd nadat de downloader de verwijdering bevestigt.",
  "queue.bulkDeleteQueued":
    "Verwijderen uit downloader in wachtrij gezet voor {{count}} downloads.",
  "queue.bulkDeletePartial":
    "Verwijderen in wachtrij gezet voor {{count}} downloads; {{failed}} mislukt.",
  "queue.bulkDeleteFailed": "Geselecteerde downloads verwijderen mislukt.",
  "queue.bulkDeleteConfirmTitle": "Geselecteerde uit downloader verwijderen",
  "queue.bulkDeleteConfirmDescription":
    "{{count}} geselecteerde downloads uit de downloader verwijderen? Ze worden genegeerd nadat verwijdering is gelukt.",
  "queue.manualUnavailableForResult":
    "Handmatige wachtrij niet beschikbaar voor dit resultaat.",
  "queue.belowMinimumSeeders":
    "Te weinig seeders voor het minimum van deze indexer.",

  "importHistory.retry": "Import opnieuw proberen",
  "importHistory.retryHelp":
    "Beoordeelt de bestaande gedownloade bestanden opnieuw met de huidige toewijzing en het huidige kwaliteitsprofiel. Start geen nieuwe download.",
  "importHistory.retryWithPassword": "Import opnieuw proberen met wachtwoord",
  "importHistory.passwordRequired": "Wachtwoord vereist",
  "importHistory.passwordPlaceholder": "Archiefwachtwoord",
  "importHistory.retrySuccess": "Import opnieuw gestart",

  "system.title": "Systeemstatus",
  "system.diagnosticsBundle.download": "Diagnosebundel downloaden",
  "system.diagnosticsBundle.preparing": "Diagnose voorbereiden…",
  "system.diagnosticsBundle.helper":
    "Logboeken, metrics en een overzicht van de instellingen in één bestand voor de beheerder. De bundel wordt zo goed mogelijk opgeschoond en kan veilig in een Discord-ticket worden gedeeld, maar delen in GitHub-issues of openbare Discord-kanalen wordt afgeraden.",
  "system.diagnosticsBundle.failed": "Kan de diagnosebundel niet downloaden.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Meld je opnieuw aan om de diagnose te downloaden.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Voor het downloaden van de diagnose is de machtiging voor systeeminstellingen nodig.",
  "system.diagnosticsBundle.refusal.failed":
    "De diagnosebundel kon niet worden gemaakt. Zie het serverlogboek voor details.",
  "system.jobsTitle": "Taken",
  "system.auditTitle": "Auditlog",
  "system.auditLoaded": "Auditlog geladen.",
  "system.auditEmpty": "Geen auditgebeurtenissen gevonden.",
  "system.auditTarget": "Doel",
  "system.auditStream": "Stream",
  "system.loaded": "Systeemstatus geladen.",
  "system.notReady": "Service niet gereed.",
  "system.serviceReady": "Service gereed",
  "system.monitoredTitlesLabel": "Gemonitorde titels",
  "system.dbPathLabel": "DB-pad",
  "system.totalTitlesLabel": "Totaal titels",
  "system.usersLabel": "Gebruikers",
  "system.facetLabel": "Facets",
  "system.recentEventSample": "Recente gebeurtenisvoorbeeld",
  "system.sourcesTitle": "Gegevensbronnen",
  "system.sourcesSupport":
    "Als deze diensten je bibliotheek helpen aandrijven, overweeg dan een donatie als je dat kunt.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",

  "settings.knownUsers": "Bekende gebruikers",
  "settings.user": "Gebruiker",
  "settings.createUser": "Gebruiker aanmaken",
  "settings.username": "Gebruikersnaam",
  "settings.password": "Wachtwoord",
  "settings.passwordMinLengthError":
    "Wachtwoord moet minstens {{min}} tekens bevatten.",
  "settings.permissions": "Rechten",
  "settings.noUsers": "Geen gebruikers geladen.",
  "settings.temporaryPassword": "Tijdelijk wachtwoord",
  "settings.resetPassword": "Wachtwoord resetten",
  "settings.setTemporaryPassword": "Tijdelijk wachtwoord instellen",
  "settings.temporaryPasswordHelp":
    "De gebruiker moet dit wachtwoord vervangen na lokale aanmelding. Stuur het via een veilig out-of-band kanaal.",
  "settings.passwordChangeRequired": "Wachtwoordwijziging vereist",
  "settings.temporaryPasswordResetTitle": "Tijdelijk wachtwoord instellen?",
  "settings.temporaryPasswordResetDescription":
    "Dit trekt actieve sessies van {{name}} in en vereist dat ze na lokale aanmelding een nieuw wachtwoord kiezen.",
  "settings.apiKey": "API Key",
  "settings.existingIndexers": "Bestaande indexers",
  "settings.indexerProvider": "Provider",
  "settings.indexerInteractiveSearch": "Interactief",
  "settings.indexerAutoSearch": "Auto",
  "settings.indexerStatus": "Status",
  "settings.indexerDisabledUntil": "Uitgeschakeld tot {{time}}",
  "settings.indexerCoolingDownUntil": "Gepauzeerd · hervat {{time}}",
  "settings.indexerCoolingDownHelp":
    "De indexer vroeg Scryer om rustiger aan te doen. Zoeken wordt automatisch hervat.",
  "settings.indexerLastError": "Fout {{time}}",
  "settings.indexerLastSearched": "Gezocht {{time}}",
  "settings.indexerNoActivity": "Geen activiteit",
  "settings.indexerSyncNow": "Nu synchroniseren",
  "settings.indexerUpdate": "Indexer bijwerken",
  "settings.indexerCreate": "Indexer koppelen",
  "settings.indexerCreateNew": "Indexer koppelen",
  "settings.indexerManagedParentHint":
    "Prowlarr-parentconfiguraties zijn alleen voor beheer. Zoekmodi komen van gesynchroniseerde child-indexers.",
  "settings.indexerConfirmDiscardTitle": "Huidige indexerwijzigingen negeren?",
  "settings.indexerConfirmDiscardDescription":
    "Je huidige indexerwijzigingen gaan verloren.",
  "settings.indexerFilterPlaceholder": "Filteren op providertype",
  "settings.noIndexersFound": "Geen indexers gevonden.",
  "settings.indexerConfig": "Providerconfiguratie",
  "settings.indexerDynamicFieldsLoading": "Velden voor deze selectie laden…",
  "settings.indexerDynamicFieldsError":
    "Kan de velden voor deze selectie niet laden: {{error}}",
  "settings.indexerLoginChallengeLoading": "Aanmeldafbeelding laden…",
  "settings.indexerLoginChallengeImageAlt": "Aanmeldafbeelding",
  "settings.indexerLoginChallengeError":
    "Kan de aanmeldafbeelding niet laden: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Nieuwe afbeelding",
  "settings.indexerLoginChallengeRefusal.malformed":
    "De aanmeldafbeelding van de plugin kon niet worden gelezen.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Deze indexer vraagt om een soort aanmeldcontrole die Scryer niet kan tonen.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "De aanmeldafbeelding heeft een formaat dat Scryer niet toont.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "De aanmeldafbeelding is te groot om te tonen.",
  "settings.managedIndexerBadge": "Beheerd",
  "settings.managedByIndexer": "Beheerd door {{name}}",
  "settings.managedByParent": "Beheerd door parent",
  "settings.managesIndexerCount": "Beheert {{count}} indexers",
  "settings.managedIndexerReadOnly":
    "Beheerde indexers worden door hun parent-sync bestuurd en kunnen niet direct worden bewerkt.",
  "settings.indexerDownloadClient": "Downloadclient",
  "settings.indexerDownloadClientLabel": "Downloadclient voor {{name}}",
  "settings.indexerDownloadClientAutomatic": "Automatisch",
  "settings.indexerDownloadClientLoading": "Downloadclients laden…",
  "settings.indexerDownloadClientLoadRetry": "Downloadclients opnieuw laden",
  "settings.indexerDownloadClientCatalogStale":
    "Downloadclientopties zijn mogelijk verouderd.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Kies Automatisch of een downloadclient die compatibel is met deze indexer.",
  "settings.indexerDownloadClientNotApplicable": "Niet van toepassing",
  "settings.indexerDownloadClientDisabled": "Uitgeschakeld",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} is uitgeschakeld. Ophalen zal mislukken totdat het is ingeschakeld.",
  "settings.indexerDownloadClientChooseAutomatic": "Automatisch kiezen",
  "settings.indexerDownloadClientInvalidOption": "Ongeldig: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "De toegewezen downloadclient ontbreekt. Kies een geldige client of Automatisch.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "De toegewezen downloadclient is niet compatibel met deze indexer.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "De toegewezen downloadclient is niet beschikbaar. Kies een geldige client of Automatisch.",
  "settings.downloadClientDeleteConfirmDescription":
    "{{name}} verwijderen? Indexers die eraan gekoppeld zijn, vallen terug op Automatisch.",
  "settings.mfa": "MFA",
  "settings.passkey": "Passkey",
  "settings.setUp": "Instellen",
  "settings.notSetUp": "Niet ingesteld",
  "settings.resetMfa": "Authenticatiefactoren resetten",
  "settings.resetMfaConfirm":
    "Authenticatiefactoren resetten voor {{name}}? Alle actieve sessies en geregistreerde authenticatiefactoren worden ingetrokken. Ze hebben hun primaire credentials opnieuw nodig. Als het loginbeleid MFA vereist, moeten ze een nieuwe passkey of authenticator registreren; anders slaagt hun volgende wachtwoordlogin zonder registratie.",
  "settings.loginEnabled": "Login ingeschakeld",
  "settings.loginDisabled": "Login uitgeschakeld",
  "settings.accountOrigin.scryer": "Scryer-account",
  "settings.accountOrigin.mediaServerLogin":
    "Aangemaakt via {{provider}}-login",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Aangemaakt via mediaserver-login",
  "settings.linkedMediaServer": "Gekoppeld aan {{provider}}",
  "settings.enableLogin": "Login inschakelen",
  "settings.disableLogin": "Login uitschakelen",
  "settings.disableLoginConfirm":
    "Login uitschakelen voor {{name}}? Hun credentials en factoren blijven bewaard, maar bestaande sessies worden ingetrokken.",

  "settings.rules": "Aangepaste regels",
  "settings.noRulesFound": "Geen aangepaste regels geconfigureerd.",
  "settings.trashPacksTitle": "TRaSH Guides Locale Packs",
  "settings.trashPacksHelp":
    "Alleen-score packs afgeleid van TRaSH Guides. Selecteer een pack om het vooraf gedefinieerde locale-beleid toe te passen.",
  "settings.trashPackFrenchConflict":
    "“{{name}}” is al ingeschakeld. Schakel het uit voordat je een ander Frans pack inschakelt.",
  "settings.ruleCreate": "Regel aanmaken",
  "settings.ruleCreateNew": "Nieuwe regel aanmaken",
  "settings.ruleCopyAsCustom": "Kopiëren als aangepaste regel",
  "settings.ruleUpdate": "Regel bijwerken",
  "settings.ruleApplyTemplate": "Sjabloon toepassen",
  "settings.ruleConfirmDiscardTitle": "Huidige regelwijzigingen negeren?",
  "settings.ruleConfirmDiscardDescription":
    "Je huidige regelwijzigingen gaan verloren.",
  "settings.ruleDescription": "Beschrijving",
  "settings.ruleRegoSource": "Rego Source",
  "settings.ruleAppliedFacets": "Toegepaste facets",
  "settings.ruleAppliedFacetsHelp":
    "Laat leeg om toe te passen op alle mediatypes.",
  "settings.ruleValidating": "Valideren…",
  "settings.ruleValid": "Regel is geldig.",
  "settings.ruleValidationRequired": "Naam en Rego source zijn verplicht.",
  "settings.ruleLibrary": "Regelbibliotheek",
  "settings.ruleLibraryDescription":
    "Voorgebouwde regels die je met één klik kunt toevoegen. Selecteer een sjabloon om de editor te vullen.",
  "settings.ruleLibraryAll": "Alles",
  "settings.ruleLibraryCommunityEmpty":
    "Geen community-regelpakketten beschikbaar. Ververs de plugin registry om te controleren op nieuwe packs.",
  "settings.arrImportAction": "Importeren uit Arr",
  "settings.arrImportTitle": "Arr custom formats importeren",
  "settings.arrImportDescription":
    "Plak een Sonarr- of Radarr-custom-format-export om een nieuw Rego-regelconcept te maken.",
  "settings.arrImportSource": "Bronapplicatie",
  "settings.arrImportJson": "Custom-format JSON",
  "settings.arrImportJsonPlaceholder":
    "Plak één custom format of een array van custom formats.",
  "settings.arrImportReviewAction": "Formats beoordelen",
  "settings.arrImportReview": "{{count}} custom format(s) klaar om te vertalen",
  "settings.arrImportNoFormats":
    "Geen geldige custom formats gevonden in deze JSON.",
  "settings.arrImportInvalidJson":
    "Plak geldige JSON geëxporteerd door Sonarr of Radarr.",
  "settings.arrImportRefusalTooLarge":
    "Plak niet meer dan {{maxBytes}} bytes JSON.",
  "settings.arrImportRefusalEmpty": "Plak minstens één custom format.",
  "settings.arrImportRefusalTooMany":
    "Plak niet meer dan {{maxFormats}} custom formats tegelijk.",
  "settings.arrImportReviewFailed":
    "Deze custom formats kunnen niet worden beoordeeld.",
  "settings.arrImportScore": "Score",
  "settings.arrImportScoreRequired":
    "Voer een gehele score in voor {{name}} voordat je vertaalt.",
  "settings.arrImportSuggestedScore": "Voorgestelde score: {{score}}.",
  "settings.arrImportUseSuggestion": "Suggestie gebruiken",
  "settings.arrImportScoreReasonExported": "Gebruikt de score uit de export.",
  "settings.arrImportScoreReasonDefault":
    "Gebruikt de standaardscore uit de export; andere profielkeuzes staan hieronder.",
  "settings.arrImportScoreReasonPreference":
    "De formatnaam drukt een voorkeur uit.",
  "settings.arrImportScoreReasonPenalty":
    "De formatnaam identificeert iets ongewensts.",
  "settings.arrImportScoreReasonExtras":
    "Het format lijkt extras of samples te identificeren.",
  "settings.arrImportAmbiguousScore":
    "Dit format heeft meer dan één voorgestelde score. Kies de score die je wilt toepassen.",
  "settings.arrImportTranslate": "Vertalen naar Rego",
  "settings.arrImportTranslationFailed":
    "Vertaling mislukt. Je geplakte JSON is nog beschikbaar om te beoordelen of opnieuw te proberen.",
  "settings.arrImportResultSummary":
    "{{translated}} vertaald; {{disabled}} uitgeschakeld voor handmatige reparatie.",
  "settings.arrImportDraftName": "Geïmporteerde Arr custom formats",
  "settings.arrImportDraftDescription":
    "Geïmporteerd uit Arr custom-format JSON.",
  "settings.arrImportDiagnostics": "Vertaalnotities",
  "settings.arrImportApply": "Geïmporteerd concept gebruiken",

  "settings.refTitle": "Referentie voor de input-context",
  "settings.refSubtitle":
    "Klik om de volledige referentie uit te klappen voor alle velden die beschikbaar zijn voor je Rego-regels.",
  "settings.refIntro":
    "Elke regel ontvangt een inputobject met vijf top-level documenten. Je Rego-code benadert deze via input.release, input.profile, input.context, input.builtin_score en input.file. input.file is null wanneer een indexer-resultaat wordt gescoord, en is gevuld zodra het bestand zelf is geanalyseerd: bij de importcontrole na download, en wanneer een bestand dat al in de bibliotheek staat opnieuw wordt gescoord.",
  "settings.refColField": "Veld",
  "settings.refColType": "Type",
  "settings.refColDescription": "Beschrijving",
  "settings.refColFunction": "Functie",
  "settings.refColReturns": "Retourneert",

  "settings.refSectionRelease": "— Geparseerde release-metadata",
  "settings.refReleaseRawTitle":
    "Originele ongeparseerde releasetitel van de indexer",
  "settings.refReleaseQuality":
    "Gedetecteerd kwaliteitsniveau, in kleine letters (bijv. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Mediabron zoals uit de naam geparsed (bijv. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source geeft de vorm in hoofdletters (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Video-codec (bijv. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Primaire audio-codec (bijv. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs": "Alle gedetecteerde audio-codecs als array",
  "settings.refReleaseAudioChannels":
    "Audiokanaalconfiguratie (bijv. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "ISO 639-3 audiotaalcodes (bijv. eng, jpn). Bevat de talen die de indexer-listing meldde, vastgelegd toen de release werd gegrabd, en talen die Scryer afleidt: een dual-audio- of MULTi-markering voegt de oorspronkelijke taal van de titel toe (en eng wanneer geen taal wordt genoemd), en een release zonder label voegt de oorspronkelijke taal toe wanneer het profiel audiotalen vereist. Bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard, dragen alleen bij wat de naam en het bestand tonen",
  "settings.refReleaseIndexerLanguages":
    "ISO 639-3 audiotaalcodes die de indexer-listing zelf meldde, vastgelegd toen de release werd gegrabd. Nooit afgeleid uit de naam of de titel; leeg als de indexer niets meldde",
  "settings.refReleaseLangsSub": "ISO 639-3 ondertitelingstaalcodes",
  "settings.refReleaseIsDualAudio":
    "True wanneer de releasenaam een dual-audio-markering bevat",
  "settings.refReleaseIsAtmos": "True wanneer Dolby Atmos-audio aanwezig is",
  "settings.refReleaseIsDV":
    "True wanneer Dolby Vision-metadata gedetecteerd is",
  "settings.refReleaseDetectedHdr":
    "True wanneer HDR gedetecteerd is (niet-DV)",
  "settings.refReleaseIsRemux": "True voor volledige remux (geen transcoding)",
  "settings.refReleaseIsBdDisk": "True voor Blu-ray disc-bron",
  "settings.refReleaseIsProper": "True wanneer de release als Proper getagd is",
  "settings.refReleaseIsRepack": "True wanneer de release als Repack getagd is",
  "settings.refReleaseIsAiEnhanced":
    "True wanneer de parser een AI-enhanced encode-markering detecteerde",
  "settings.refReleaseIsHardcodedSubs":
    "True wanneer hardcoded ondertitels gedetecteerd zijn in de releasenaam",
  "settings.refReleaseIsPasswordProtected":
    "True wanneer de indexer-listing de release als met wachtwoord beveiligd markeerde. Een indexer-listinggegeven dat is vastgelegd toen de release werd gegrabd; null wanneer de indexer het niet meldde, en null voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard",
  "settings.refReleaseIsHdr10Plus":
    "True wanneer HDR10+ gedetecteerd is uit de release-metadata",
  "settings.refReleaseIsHlg":
    "True wanneer HLG gedetecteerd is uit de release-metadata",
  "settings.refReleaseIs10Bit":
    "True wanneer 10-bit video gedetecteerd is uit de release-metadata",
  "settings.refReleaseIsUncensored":
    "True wanneer de release als uncensored getagd is",
  "settings.refReleaseIsDubsOnly":
    "True wanneer de release als dubs-only getagd is",
  "settings.refReleaseHasReleaseGroup":
    "True wanneer een niet-lege releasegroep geparsed is",
  "settings.refReleaseIsObfuscated":
    "True wanneer de releasenaam obfuscated lijkt",
  "settings.refReleaseIsRetagged":
    "True wanneer de releasenaam retagged of reposted lijkt",
  "settings.refReleaseStreamingService":
    "Gedetecteerde streaming service-tag, indien aanwezig",
  "settings.refReleaseEdition": "Editietag zoals extended, IMAX of criterion",
  "settings.refReleaseAnimeVersion":
    "Animeversienummer zoals v2 of v3, indien aanwezig",
  "settings.refReleaseEpisodeReleaseType":
    "Afleveringsverpakkingstype zoals single_episode, multi_episode, season_pack of unknown",
  "settings.refReleaseIsSeasonPack":
    "True wanneer de release een volledig of gedeeltelijk seizoenspakket lijkt te bevatten",
  "settings.refReleaseIsMultiEpisode":
    "True wanneer de release meerdere afleveringen lijkt te bevatten",
  "settings.refReleaseGroup": "Releasegroep of uploadernaam",
  "settings.refReleaseYear": "Releasejaar",
  "settings.refReleaseParseConf":
    "Betrouwbaarheidsscore voor de parse (0.0 tot 1.0)",
  "settings.refReleaseSizeBytes":
    "Bestandsgrootte in bytes (gebruik scryer.size_gib() om te converteren)",
  "settings.refReleaseAgeDays":
    "Hele dagen van de publicatietijd bij de indexer tot het moment dat de release werd gegrabd. Een indexer-listinggegeven dat bij de grab is vastgelegd: de leeftijd bij de grab, die daarna niet meer verandert. Een nog niet gegrabde release wordt nu gemeten. Null wanneer de publicatietijd onbekend is, en null voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard",
  "settings.refReleaseThumbsUp":
    "Indexer thumbs-up-stemmen. Een indexer-listinggegeven dat is vastgelegd toen de release werd gegrabd; null wanneer de indexer geen stemmen meldde, en null voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard",
  "settings.refReleaseThumbsDown":
    "Indexer thumbs-down-stemmen. Een indexer-listinggegeven dat is vastgelegd toen de release werd gegrabd; null wanneer de indexer geen stemmen meldde, en null voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard",
  "settings.refReleaseExtra":
    "Indexerspecifieke listingattributen (platte waarden en lijsten van waarden), leesbaar als input.release.extra.<key>. Indexer-listinggegevens die zijn vastgelegd toen de release werd gegrabd; een leeg object voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard, dus elke opzoeking van input.release.extra.<key> is undefined (niet null) en een vergelijking zoals == null komt niet overeen",

  "settings.refSectionProfile": "— Actieve kwaliteitsprofielconfiguratie",
  "settings.refProfileId": "Unieke profielidentifier",
  "settings.refProfileName": "Weergavenaam profiel",
  "settings.refProfileQualityTiers":
    "Geordende lijst van acceptabele kwaliteitsniveaus",
  "settings.refProfileArchivalQuality":
    "Hoogste kwaliteitsniveau beschouwd als archief",
  "settings.refProfileAllowUnknown":
    "Of onherkende kwaliteiten geaccepteerd worden",
  "settings.refProfileSourceAllow":
    "Toegestane bronnen (leeg betekent alles toegestaan)",
  "settings.refProfileSourceBlock": "Geblokkeerde bronnen",
  "settings.refProfileVCodecAllow":
    "Toegestane video-codecs (leeg betekent alles toegestaan)",
  "settings.refProfileVCodecBlock": "Geblokkeerde video-codecs",
  "settings.refProfileACodecAllow":
    "Toegestane audio-codecs (leeg betekent alles toegestaan)",
  "settings.refProfileACodecBlock": "Geblokkeerde audio-codecs",
  "settings.refProfileAtmosPreferred":
    "Profiel geeft de voorkeur aan Dolby Atmos indien beschikbaar",
  "settings.refProfileDVAllowed": "Dolby Vision-releases worden geaccepteerd",
  "settings.refProfileHdrAllowed": "HDR-releases worden geaccepteerd",
  "settings.refProfilePreferRemux":
    "Profiel geeft de voorkeur aan volledige remux-releases",
  "settings.refProfileAllowBdDisk": "Blu-ray disc-bronnen worden geaccepteerd",
  "settings.refProfileAllowUpgrades":
    "Upgraden van bestaande bestanden is toegestaan",
  "settings.refProfilePreferDualAudio":
    "Profiel geeft de voorkeur aan dual-audio releases",
  "settings.refProfileRequiredLangs": "Verplichte audiotalen (ISO 639-3-codes)",

  "settings.refSectionContext": "— Titel- en zoekcontext",
  "settings.refCtxTitleId":
    "Interne Scryer-titel-id wanneer een concrete titel al bekend is",
  "settings.refCtxLibraryName":
    "Opgeloste bibliotheeknaam wanneer evaluatie op een specifieke bibliotheek is begrensd",
  "settings.refCtxMediaType":
    "Mediafacet dat wordt geëvalueerd, doorgaans movie, series of anime",
  "settings.refCtxCategory": "Categoriehint voor scoring en regelevaluatie",
  "settings.refCtxOriginalLanguage":
    "Genormaliseerde originele titeltaal, wanneer metadata die levert",
  "settings.refCtxOriginalCountry":
    "Genormaliseerd origineel titelland, wanneer metadata dat levert",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Genormaliseerde originele audiotaal afgeleid voor releases zonder label",
  "settings.refCtxTags": "Door de gebruiker gedefinieerde tags op de titel",
  "settings.refCtxHasExisting":
    "True wanneer er al een bestand in dit slot staat. Alleen gezet bij de importcontrole na download; altijd false wanneer een indexer-resultaat wordt gescoord",
  "settings.refCtxExistingScore":
    "Volledige score van het bestand dat al in het slot staat, inclusief regels. Alleen gezet bij de importcontrole na download; anders null",
  "settings.refCtxSearchMode":
    "Waar de score wordt gebruikt: canonical (zoeken, grabben en bibliotheekscoring) of post_download (de importcontrole van het gedownloade bestand)",
  "settings.refCtxRuntimeMin":
    "Speelduur in minuten van wat wordt gescoord; opgeteld over de afleveringen bij een release met meerdere afleveringen of een volledig seizoen",
  "settings.refCtxIsAnime":
    "True wanneer de titel als anime is gecategoriseerd",
  "settings.refCtxIsFiller":
    "True wanneer de aflevering als filler is gemarkeerd",

  "settings.refSectionBuiltinScore":
    "— Resultaten van de ingebouwde scoring-engine",
  "settings.refBuiltinTotal":
    "Totale score van de ingebouwde scoring-engine. Wanneer er baseline-regels zijn, zien latere regels hier in plaats daarvan het baseline-subtotaal, en een baseline-regel zelf ziet 0",
  "settings.refBuiltinBlocked":
    "True wanneer ingebouwde regels deze release hebben geblokkeerd",
  "settings.refBuiltinCodes":
    "Lijst van toegepaste scoringcodes (bijv. quality_resolution_1080p). Wanneer er baseline-regels zijn, zijn hun codes inbegrepen",

  "settings.refSectionFile":
    "— Geanalyseerde bestandsmetadata (null wanneer een indexer-resultaat wordt gescoord)",
  "settings.refFileVideoCodec": "Geverifieerde video codec uit media-analyse",
  "settings.refFileVideoWidth": "Geverifieerde videobreedte in pixels",
  "settings.refFileVideoHeight": "Geverifieerde videohoogte in pixels",
  "settings.refFileVideoBitrateKbps": "Geverifieerde video bitrate in kbps",
  "settings.refFileVideoBitDepth": "Geverifieerde video bit depth",
  "settings.refFileVideoHdrFormat":
    "Geverifieerd HDR-formaat zoals Dolby Vision, HDR10, HDR10+ of HLG",
  "settings.refFileDoviProfile": "Dolby Vision-profielnummer indien aanwezig",
  "settings.refFileDoviBlCompatId":
    "Dolby Vision base-layer compatibility-id indien aanwezig",
  "settings.refFileVideoFrameRate":
    "Geverifieerde frame rate-string uit media-analyse",
  "settings.refFileVideoProfile":
    "Geverifieerd codec-profiel zoals Main 10 of High",
  "settings.refFileAudioCodec": "Primaire geverifieerde audio codec",
  "settings.refFileAudioProfile":
    "Primair geverifieerd audioprofiel of extensielabel, zoals LC, Dolby TrueHD + Dolby Atmos, of DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels": "Primair geverifieerd aantal audiokanalen",
  "settings.refFileAudioBitrateKbps":
    "Primaire geverifieerde audio bitrate in kbps",
  "settings.refFileAudioLanguages":
    "Alle gedetecteerde audiotalen uit het daadwerkelijke bestand",
  "settings.refFileAudioStreams":
    "Details per audiostroom; zie input.file.audio_streams[] hieronder",
  "settings.refFileSubtitleLanguages":
    "Alle gedetecteerde ondertiteltalen uit het daadwerkelijke bestand",
  "settings.refFileSubtitleCodecs":
    "Alle gedetecteerde ondertitel codecs uit het daadwerkelijke bestand",
  "settings.refFileSubtitleStreams":
    "Details per ondertitelstroom; zie input.file.subtitle_streams[] hieronder",
  "settings.refFileHasMultiAudio":
    "True wanneer meerdere audiostromen aanwezig zijn in het daadwerkelijke bestand",
  "settings.refFileDurationSeconds": "Geverifieerde speelduur in seconden",
  "settings.refFileNumChapters":
    "Geverifieerd aantal hoofdstukken wanneer de container hoofdstukken blootstelt",
  "settings.refFileContainerFormat":
    "Geverifieerd containerformaat zoals matroska of mp4",

  "settings.refSectionAudioStreams": "— Geneste audiostroomvermeldingen",
  "settings.refAudioStreamCodec": "Audio codec per stroom",
  "settings.refAudioStreamProfile":
    "Geverifieerd audioprofiel of extensielabel per stroom",
  "settings.refAudioStreamChannels": "Aantal kanalen per stroom",
  "settings.refAudioStreamLanguage": "Taalcode per stroom",
  "settings.refAudioStreamName":
    "Titel van audiotrack per stroom, indien beschikbaar",
  "settings.refAudioStreamBitrateKbps": "Bitrate in kbps per stroom",

  "settings.refSectionSubtitleStreams":
    "— Geneste ondertitelstroomvermeldingen",
  "settings.refSubtitleStreamCodec": "Ondertitel codec per stroom",
  "settings.refSubtitleStreamLanguage": "Taalcode per stroom",
  "settings.refSubtitleStreamName":
    "Titel van ondertiteltrack per stroom, indien beschikbaar",
  "settings.refSubtitleStreamForced":
    "True wanneer de ondertitelstroom als forced is gemarkeerd",
  "settings.refSubtitleStreamDefault":
    "True wanneer de ondertitelstroom als default is gemarkeerd",

  "settings.refSectionBuiltins": "Aangepaste Scryer-functies",
  "settings.refBuiltinsIntro":
    "Deze helperfuncties zijn beschikbaar in je Rego-regels naast de kern-builtins van Rego, regex en time. Andere OPA-builtingroepen, zoals encoding, glob, semver, net en http, zijn niet beschikbaar.",
  "settings.refFnBlockScore":
    "Geeft -10000 terug, de constante om een release hard te blokkeren",
  "settings.refFnSizeGib":
    "Converteert bytes naar GiB (bijv. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Matcht ISO 639-3-codes met aliassen (bijv. scryer.lang_matches("jpn", "ja") is true)',
  "settings.refFnNormalizeSource":
    'Normaliseert bronnaamen (bijv. "webdl" wordt "WEB-DL")',
  "settings.refFnNormalizeCodec":
    'Normaliseert codecnamen (bijv. "h264" wordt "H.264")',

  "settings.refSectionSandbox": "Sandbox & beperkingen",
  "settings.refSandboxIntro":
    "Alle gebruikersregels draaien in een gesandboxte Rego-evaluator met de volgende beperkingen:",
  "settings.refSandboxNoIO":
    "Geen netwerk- of bestandssysteemtoegang — regels kunnen geen HTTP-requests doen, bestanden lezen of I/O uitvoeren. Standaard OPA builtins zoals http.send zijn niet beschikbaar.",
  "settings.refSandboxPkgIsolation":
    "Package-isolatie — elke regel wordt automatisch in een eigen package geplaatst en kan geen andere regel wijzigen. Een regel die geen baseline-regel is, kan de uitvoer van een andere regel lezen via data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Alleen-lezen input — regels kunnen alleen het inputdocument lezen. Ze kunnen geen applicatiestatus wijzigen of data bewaren tussen evaluaties.",
  "settings.refSandboxOutputRestricted":
    "Output beperkt tot score_entry — alleen de score_entry-map wordt uit elke regel geëxtraheerd. Andere definities of toewijzingen worden genegeerd.",
  "settings.refSandboxIntegerOnly":
    "Alleen integer scoredeltas — waarden in score_entry moeten integers binnen het i32-bereik zijn. Floats worden geweigerd bij validatie (gebruik round() of ceil() om te converteren).",
  "settings.refSandboxValidation":
    "Validatie vóór opslaan — regels worden gecompileerd en dry-run getest tegen synthetische input voordat ze kunnen worden opgeslagen. Ongeldige regels worden geweigerd.",
  "settings.refSandboxErrorIsolation":
    "Foutisolatie — als één regel faalt tijdens runtime, blijven alle andere regels normaal evalueren. Tijdens scoring wordt een fout gelogd en draagt de regel 0 bij. Bij de importcontrole na download houdt een fout in je regel de import vast voor beoordeling.",

  "settings.refSectionOutput": "Regel-outputformaat",
  "settings.refOutputIntro":
    "Regels moeten een score_entry-regel definiëren die een map teruggeeft van string-keys (scorecodes) naar integer-waarden (puntendelta's). Positieve waarden verhogen de release, negatieve waarden bestraffen ze, en scryer.block_score() blokkeert ze hard. Bestandsregels doen van nature niets vóór download omdat input.file null is tot post-download evaluatie.",

  "settings.subtitles": "Ondertitels",
  "settings.subtitlesDescription":
    "Configureer ondertiteltalen, matchdrempels, sync-gedrag en providerverbindingen.",
  "settings.existingSubtitleProviders": "Geconfigureerde ondertitelproviders",
  "settings.subtitleProviderType": "Provider",
  "settings.subtitleProviderStatus": "Status",
  "settings.subtitleProviderFacets": "Contenttypes",
  "settings.subtitleProviderFacetsHelp":
    "Scryer doorzoekt deze provider alleen voor de geselecteerde contenttypes. Pluginaanbevelingen vullen deze standaardwaarden in, maar beperken je keuzes niet.",
  "settings.subtitleProviderEmpty":
    "Nog geen ondertitelproviders geconfigureerd.",
  "settings.subtitleProviderCreate": "Ondertitelprovider toevoegen",
  "settings.subtitleProviderCreateNew": "Nieuwe ondertitelprovider maken",
  "settings.subtitleProviderEdit": "Ondertitelprovider bewerken",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Huidige wijzigingen aan ondertitelprovider negeren?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Je huidige wijzigingen aan de ondertitelprovider gaan verloren.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Ondertitelprovider aangemaakt.",
  "settings.subtitleProviderUpdated": "Ondertitelprovider bijgewerkt.",
  "settings.subtitleProviderDeleted": "{{name}} verwijderd.",
  "settings.subtitleProviderNoActivity": "Nog geen activiteit",
  "settings.subtitleProviderDisabledUntil": "Uitgeschakeld tot {{time}}",
  "settings.subtitleProviderLastError": "Laatste fout {{time}}",
  "settings.subtitleProviderUnknownType":
    "Dit providertype is geïnstalleerd maar het veldschema is nog niet beschikbaar.",
  "settings.subtitleProviderSecretStored":
    "Opgeslagen waarde behouden tenzij vervangen",
  "settings.sub.languages": "Ondertiteltalen",
  "settings.sub.languagePickerAriaLabel": "Ondertiteltalen selecteren",
  "settings.sub.languagePickerSelect": "Talen selecteren…",
  "settings.sub.languagePickerSearch": "Talen zoeken…",
  "settings.sub.languagePickerEmpty": "Geen talen gevonden",
  "settings.sub.languagePickerRemove": "{{language}} verwijderen",
  "settings.sub.hiPreference": "Slechthorenden",
  "settings.sub.forcedOnly": "Alleen forced ondertitels",
  "settings.sub.minScoreSeries": "Minimale matchpercent voor series",
  "settings.sub.minScoreMovie": "Minimale matchpercent voor films",
  "settings.sub.minScoreHelp":
    "Ondertitels onder dit matchpercentage worden overgeslagen. Series hebben een hogere drempel nodig omdat matching op afleveringsniveau exact moet zijn.",
  "settings.sub.searchInterval": "Zoekinterval (uren)",
  "settings.sub.autoDownload": "Automatisch downloaden bij import",
  "settings.sub.excludeAi": "AI-vertaalde ondertitels uitsluiten",
  "settings.sub.excludeMachine": "Machinevertaalde ondertitels uitsluiten",
  "settings.sub.syncEnabled": "Ondertiteltiming automatisch corrigeren",
  "settings.sub.syncEnabledHelp":
    "Gebruikt audio-analyse om timingafwijking in gedownloade ondertitels te herstellen.",
  "settings.sub.syncThresholdSeries":
    "Automatisch corrigeren bij of onder dit percentage (series)",
  "settings.sub.syncThresholdMovie":
    "Automatisch corrigeren bij of onder dit percentage (films)",
  "settings.sub.syncThresholdHelp":
    "Ondertitels met een lage score hebben vaker timingproblemen. Ondertitels boven dit matchpercentage worden als goed getimed beschouwd.",
  "settings.sub.syncMaxOffset": "Maximale correctie (seconden)",
  "settings.sub.syncMaxOffsetHelp":
    "Sla timingwijzigingen groter dan deze waarde over om een ondertitel die waarschijnlijk al goed genoeg is niet te beschadigen.",
  "settings.sub.syncPluginRequiredTitle": "Enhanced Subtitle Sync vereist",
  "settings.sub.syncPluginRequiredDescription":
    "Installeer {{plugin}} om instellingen voor automatische timingcorrectie te ontgrendelen.",
  "settings.sub.syncPluginLoadingCatalog": "Plugincatalogus controleren…",
  "settings.sub.syncPluginInstall": "Plugin installeren",
  "settings.sub.syncPluginInstalling": "Installeren…",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync is niet beschikbaar in de plugincatalogus.",
  "settings.sub.syncPluginBlocked":
    "Enhanced Subtitle Sync kan niet worden geïnstalleerd: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync is geïnstalleerd maar uitgeschakeld. Schakel het in bij Plugins om timingcorrectie te gebruiken.",
  "settings.sub.syncPluginInstalled": "{{plugin}} geïnstalleerd",
  "settings.sub.syncPluginLoadFailed": "Kon de plugincatalogus niet laden.",
  "settings.sub.syncPluginInstallFailed":
    "Kon {{plugin}} niet installeren: {{error}}",
  "settings.postProcessing": "Post-processing",
  "settings.pp.title": "Post-processing scripts",
  "settings.pp.description":
    "Scripts draaien automatisch nadat media is geïmporteerd. Blokkerende scripts worden in prioriteitsvolgorde uitgevoerd. Achtergrondscripts draaien parallel zonder de importpipeline te vertragen.",
  "settings.pp.noScripts": "Geen post-processing scripts geconfigureerd.",
  "settings.pp.name": "Scriptnaam",
  "settings.pp.namePlaceholder": "bijv. Plex notificeren",
  "settings.pp.descriptionLabel": "Beschrijving",
  "settings.pp.descriptionPlaceholder": "Wat doet dit script?",
  "settings.pp.scriptType": "Scripttype",
  "settings.pp.filePath": "Bestandspad",
  "settings.pp.filePathHelp":
    "Absoluut pad naar een uitvoerbaar script op de server. Argumenten, redirectie en shell-expansie worden niet toegepast.",
  "settings.pp.blocking": "Blokkerend",
  "settings.pp.fireAndForget": "Op de achtergrond",
  "settings.pp.executionMode": "Uitvoeringsmodus",
  "settings.pp.timeout": "Timeout (seconden)",
  "settings.pp.timeoutLabel": "Timeout",
  "settings.pp.priority": "Prioriteit",
  "settings.pp.priorityHelp": "Lager nummer draait eerst.",
  "settings.pp.facets": "Geldt voor",
  "settings.pp.debug": "Scriptoutput vastleggen",
  "settings.pp.runHistory": "Runhistorie",
  "settings.pp.noRuns": "Nog geen uitvoeringen.",
  "settings.pp.outputNotCaptured":
    "Output niet vastgelegd. Schakel debugmodus in op dit script om output te zien.",
  "settings.pp.envHeading": "Omgevingsvariabelen",
  "settings.pp.envDescription":
    "Scripts ontvangen een JSON-payload in SCRYER_METADATA, plus de onderstaande convenience-variabelen. Waarden kunnen null zijn wanneer Scryer ze niet heeft.",
  "settings.pp.created": "Script aangemaakt.",
  "settings.pp.updated": "Script bijgewerkt.",
  "settings.pp.deleted": "Script verwijderd.",
  "settings.pp.toggled": "Script {{state}}.",
  "settings.pp.createNewScript": "Nieuw script maken",
  "settings.pp.confirmDiscardTitle":
    "Huidige wijzigingen aan post-processing script negeren?",
  "settings.pp.confirmDiscardDescription":
    "Je huidige wijzigingen aan het post-processing script gaan verloren.",
  "settings.pp.inlineShellConfirmTitle": "Inline shellscript toestaan?",
  "settings.pp.inlineShellConfirmDescription":
    "Inline post-processing scripts draaien via de server shell na imports. Sla alleen scripts op die je hebt gecontroleerd en vertrouwt.",
  "settings.pp.inlineShellConfirm": "Inline shell toestaan",

  "settings.plugins": "Plugins",
  "settings.scripts": "Scripts",
  "settings.pluginRuntimeMemoryEstimate":
    "Geschat geheugengebruik tijdens plugin runtime",
  "settings.pluginsRefresh": "Catalogus vernieuwen",
  "settings.pluginAutoUpdateEnabled": "Plugin patches automatisch updaten",
  "settings.pluginAutoUpdateEnabledHelp":
    "Indien ingeschakeld werkt de geplande Plugin Catalog Refresh (of het handmatig uitvoeren van die job) officiële plugins bij naar hun laatste patchversie, bijv. 1.0.1 → 1.0.2, en installeert geoptimaliseerde builds van de geïnstalleerde versie wanneer die beschikbaar zijn. Minor- en majorversies blijven in handen van de operator.",
  "settings.pluginsUpdateAll": "Alles updaten",
  "settings.pluginsUpdatingAll": "Alles updaten…",
  "settings.host": "Host",
  "settings.port": "Poort",
  "settings.baseUrl": "Base URL",
  "settings.externalUrl": "Externe URL",
  "settings.externalUrlHint":
    "Browser-URL voor Jellyfin- of Emby-afspeellinks.",
  "label.watchIn": "Bekijken in",
  "settings.pluginsInstalled": "Geïnstalleerd",
  "settings.pluginsAvailable": "Beschikbaar",
  "settings.pluginsNoInstalled": "Geen plugins geïnstalleerd.",
  "settings.pluginsNoAvailable": "Geen plugins passen bij het huidige filter.",
  "settings.pluginsNoPlugins":
    "Geen plugins gevonden. Vernieuw de catalogus om beschikbare plugins te controleren.",
  "settings.pluginAllCategories": "Alle categorieën",
  "settings.pluginCategoryIndexer": "Indexer",
  "settings.pluginCategoryUsenetIndexer": "Usenet Indexer",
  "settings.pluginCategoryTorrentIndexer": "Torrent Indexer",
  "settings.pluginCategoryDownloadClient": "Downloadclient",
  "settings.pluginCategoryArchiveExtractor": "Archiefextractie",
  "settings.pluginCategoryNotification": "Notificatie",
  "settings.pluginCategorySubtitleProvider": "Ondertitelprovider",
  "settings.pluginOfficialOnly": "Alleen officieel",
  "settings.pluginInstall": "Installeren",
  "settings.pluginInstalling": "Installeren…",
  "settings.pluginInstallDownloading": "Downloaden",
  "settings.pluginInstallVerifying": "Verifiëren",
  "settings.pluginInstallInstalling": "Installeren",
  "settings.pluginUninstall": "Deïnstalleren",
  "settings.pluginRevertToBundled": "Terug naar bundled",
  "settings.pluginRevert": "Terugzetten",
  "settings.pluginUninstallWarning":
    "Het verwijderen van deze plug-in wist al zijn instellingen definitief. Schakel de plug-in liever uit als je je instellingen wilt behouden.",
  "settings.pluginRevertToBundledWarning":
    "Dit verwijdert de gedownloade override voor '{{name}}' en zet terug naar de ingebouwde bundled plugin.",
  "settings.pluginBuiltin": "Ingebouwd",
  "settings.pluginInstalled": "Geïnstalleerd",
  "settings.pluginOfficial": "Officieel",
  "settings.pluginVerifiedCommunity": "Geverifieerde community",
  "settings.pluginUnverified": "Niet geverifieerd",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Verouderd",
  "settings.pluginSource": "Bron",
  "settings.pluginDocs": "Documentatie",
  "settings.pluginInstallManually": "Handmatig installeren",
  "settings.pluginManualUploadTitle": "Lokaal bestand uploaden",
  "settings.pluginManualUploadHelp":
    "Upload een lokale plugin build voor snelle iteratie. Scryer accepteert ruwe .wasm-bestanden en .wasm.zst-bundels.",
  "settings.pluginManualUploadSelect": "Pluginbestand kiezen",
  "settings.pluginManualUploadInstall": "Bestand bekijken en installeren",
  "settings.pluginManualUploadNoFile": "Geen pluginbestand geselecteerd.",
  "settings.pluginManualUploadFormats":
    "Geaccepteerde formaten: .wasm en .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Handmatige plugin-upload moet een .wasm- of .wasm.zst-bestand zijn.",
  "settings.pluginManualUploadConfirmTitle":
    "Lokaal pluginbestand installeren?",
  "settings.pluginManualUploadConfirmDescription":
    "Je gaat niet-geverifieerde lokale plugincode in Scryer uitvoeren. Installeer alleen bestanden die je zelf hebt gebouwd of expliciet vertrouwt.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Ik begrijp dat deze plugin custom code uitvoert met de permissies die in het manifest staan.",
  "settings.pluginManualUploadConfirmAction": "Lokale plugin installeren",
  "settings.pluginManualRepoTitle": "GitHub repo installatie",
  "settings.pluginManualRepoHelp":
    "Installeer een niet-geverifieerde plugin direct vanuit een GitHub plugin repository die het Scryer plugincatalogusformaat publiceert.",
  "settings.pluginManualRepoUrl": "GitHub plugin repo",
  "settings.pluginInspectManual": "Repo inspecteren",
  "settings.pluginOverride": "Override",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Update: v{{version}}",
  "settings.pluginUpgrade": "Upgraden naar v{{version}}",
  "settings.pluginOptimizedBuildAvailable":
    "Geoptimaliseerde build beschikbaar",
  "settings.pluginInstallOptimizedBuild": "Geoptimaliseerde build installeren",

  "status.pluginInstalled": "Plugin '{{name}}' geïnstalleerd.",
  "status.pluginInstallAlreadyInProgress":
    "Plugin '{{name}}' wordt al geïnstalleerd of geüpgraded.",
  "status.pluginInstallFailedWithReason":
    "Kon plugin '{{name}}' niet installeren: {{reason}}",
  "status.pluginRevertedToBundled":
    "Plugin '{{name}}' teruggezet naar de ingebouwde bundled versie.",
  "status.pluginUninstalled": "Plugin '{{name}}' gedeïnstalleerd.",
  "status.pluginUpgraded": "Plugin '{{name}}' geüpgraded naar v{{version}}.",
  "status.pluginsUpgradeQueued":
    "Upgrades in wachtrij gezet voor {{count}} plugins.",
  "status.pluginAutoUpdateSettingsSaved":
    "Instelling voor automatische plugin-updates opgeslagen.",
  "status.pluginToggled": "Plugin '{{name}}' {{state}}.",
  "status.catalogRefreshed": "Plugincatalogus vernieuwd.",

  "form.indexerNamePlaceholder": "Mijn Newznab Indexer",
  "form.providerTypePlaceholder": "Providertype",
  "form.subtitleProviderValidation": "Naam en providertype zijn verplicht.",
  "form.apiKeyInputPlaceholder": "api key",
  "form.apiKeyStoredPlaceholder": "opgeslagen (leeg laten om te behouden)",
  "form.usernamePlaceholder": "gebruikersnaam",
  "form.passwordPlaceholder": "wachtwoord",
  "form.newPasswordPlaceholder": "nieuw wachtwoord",
  "form.indexerValidation": "Naam, providertype en base URL zijn verplicht.",

  "qualityProfile.noProfilesFound": "Geen profielen gevonden.",
  "qualityProfile.createNewProfile": "Nieuw kwaliteitsprofiel maken",
  "qualityProfile.editProfile": "Kwaliteitsprofiel bewerken",
  "qualityProfile.confirmDiscardTitle":
    "Huidige wijzigingen aan kwaliteitsprofiel negeren?",
  "qualityProfile.confirmDiscardDescription":
    "Je huidige wijzigingen aan het kwaliteitsprofiel gaan verloren.",
  "qualityProfile.profileNameLabel": "Profielnaam",
  "qualityProfile.qualityTiersAndArchival":
    "Kwaliteitslagen en archiefkwaliteit",
  "qualityProfile.noQualityTiersSelected": "Geen kwaliteitslagen geselecteerd.",
  "qualityProfile.removeQualityTier": "{{value}} kwaliteitslaag verwijderen",
  "qualityProfile.addQualityTier": "{{value}} aan selectie toevoegen",
  "qualityProfile.availableQualityTiers": "Beschikbare kwaliteitslagen",
  "qualityProfile.allQualityTiersSelected":
    "Alle bekende kwaliteitslagen geselecteerd.",
  "qualityProfile.archivalQuality": "Archiefkwaliteit",
  "qualityProfile.archivalQualityInfo":
    "Het kwaliteitsniveau om langdurig te bewaren. Scryer kan eerst een hogere kwaliteit downloaden als er nog geen archiefkwaliteit is, en die later vervangen wanneer de release in archiefkwaliteit wordt gevonden.",
  "qualityProfile.qualityTiers": "Kwaliteitslagen",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR toegestaan",
  "qualityProfile.detectedHdrAllowedInfo":
    "Sta releases toe die als HDR worden gedetecteerd (HDR10, HLG, Dolby Vision, enz.). Let op: veel releasenamen vermelden HDR niet expliciet, dus dit garandeert niet dat HDR-releases worden uitgefilterd.",
  "qualityProfile.allowUnknownQuality": "Onbekende kwaliteit toegestaan",
  "qualityProfile.allowUnknownQualityInfo":
    "Sta releases toe waar kwaliteit niet kan worden bepaald door parserregels. Dit kan helpen bij ongewone encodes maar kan matches met lagere confidence toestaan.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Sta Dolby Vision releases toe. Sommige schermen kunnen Dolby Vision content niet correct weergeven, dus dit is niet voor iedereen gewenst.",
  "qualityProfile.preferRemux": "Remux voorkeur",
  "qualityProfile.preferRemuxInfo":
    "Remux zijn kopieën van fysieke media in volledige kwaliteit. Dit is vooral nuttig met de Audiofiel persona.",
  "qualityProfile.allowBdDisk": "BD disk",
  "qualityProfile.allowBdDiskInfo":
    "Sta BD/Disc image releases toe (ISO/Blu-ray disk-stijl releases) om het profiel te passeren.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Upgrades toegestaan",
  "qualityProfile.allowUpgradesInfo":
    "Sta toe dat beheerde kopieën later worden vervangen door een betere match, maar nooit boven de geselecteerde archiefkwaliteit.",
  "qualityProfile.sourceAllowlist": "Bronnen",
  "qualityProfile.videoCodecAllowlist": "Videocodecs",
  "qualityProfile.audioCodecAllowlist": "Audiocodecs",
  "qualityProfile.sourceAllowlistInfo":
    "Sta alleen releases toe die overeenkomen met een van de geselecteerde source-waarden (bijvoorbeeld WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "Standaard geen source-blokkades toegepast.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Sta alleen releases toe die met een van deze video codecs zijn geëncodeerd.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Standaard geen geblokkeerde video codecs.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Sta alleen releases toe met overeenkomende audio codecs.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Standaard geen geblokkeerde audio codecs.",
  "qualityProfile.noSelectedItems": "Niets geselecteerd.",
  "qualityProfile.aboutSection": "Over {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Standaard kwaliteitsfallback gebruiken",
  "qualityProfile.defaultCategoryProfiles": "Standaard categorieprofielen",
  "qualityProfile.scoringAndPreferences": "Scoring & voorkeuren",
  "qualityProfile.scoringAndPreferencesInfo":
    "Bepaal hoe releases worden gerangschikt en gefilterd. Stel een scoring persona, voorkeuren en upgradegedrag in.",
  "qualityProfile.facetPersonaUseDefault": "Standaard gebruiken",
  "qualityProfile.scoringPersona": "Scorepersona",
  "qualityProfile.scoringPersonaInfo":
    "Vooraf ingestelde scoringgewichten die verschillende releasekwaliteiten prioriteren. Balanced wordt aanbevolen voor de meeste gebruikers.",
  "qualityProfile.personaBalanced": "Gebalanceerd",
  "qualityProfile.personaAudiophile": "Audiofiel",
  "qualityProfile.personaEfficient": "Efficiënt",
  "qualityProfile.personaCompatible": "Compatibel",
  "qualityProfile.scoringOverrides": "Score-overschrijvingen",
  "qualityProfile.scoringOverridesInfo":
    "Overschrijf specifiek scoringgedrag ongeacht de geselecteerde persona. Laat op 'Default' staan om de instelling van de persona te gebruiken.",
  "qualityProfile.overrideAllowX265Non4k": "x265 toestaan bij non-4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Sta x265/HEVC-gecodeerde releases toe bij resoluties onder 4K. Sommige apparaten hebben moeite met x265 bij lagere resoluties.",
  "qualityProfile.overrideBlockDvNoFallback": "DV blokkeren zonder fallback",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Blokkeer Dolby Vision releases zonder HDR10 fallback-laag, die groen/paars kunnen lijken op non-DV schermen.",
  "qualityProfile.overridePreferCompact": "Compacte encodes voorkeur",
  "qualityProfile.overridePreferCompactInfo":
    "Beloon kleinere, bandbreedte-efficiënte encodes. Handig bij beperkte opslag of streamen over trage verbindingen.",
  "qualityProfile.overridePreferLossless": "Lossless audio voorkeur",
  "qualityProfile.overridePreferLosslessInfo":
    "Geef bonuspunten aan releases met lossless audiotracks (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "AI upscaled blokkeren",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Blokkeer releases die AI-upscaled zijn. Deze releases hebben vaak artefacten en zijn niet de echte native resolutie.",
  "qualityProfile.cutoffTier": "Grenskwaliteit",
  "qualityProfile.cutoffTierInfo":
    "Stop met upgraden zodra deze kwaliteitslaag (of beter) is opgehaald. Voorkomt onnodige herdownloads.",
  "qualityProfile.cutoffNone": "Geen cutoff",
  "qualityProfile.minScoreToGrab": "Minimale score om te ophalen",
  "qualityProfile.minScoreToGrabInfo":
    "Ophalen alleen releases die op of boven deze drempel scoren. Laat leeg voor geen minimum.",
  "qualityProfile.minScorePlaceholder": "Geen minimum",
  "qualityProfile.confirmDeleteTitle": "Kwaliteitsprofiel verwijderen",
  "qualityProfile.confirmDeleteDescription":
    'Weet je zeker dat je het kwaliteitsprofiel "{{name}}" wilt verwijderen? Dit kan niet ongedaan worden gemaakt.',
  "qualityProfile.deleteDisabledInUse":
    "Dit profiel is in gebruik. Verwijder het van alle titels en categorie-standaarden voordat je het verwijdert.",

  "episode.details": "Details",
  "episode.search": "Zoeken",
  "episode.blocklist": "Blokkeerlijst",
  "episode.overview": "Overzicht",
  "episode.fileOnDisk": "Bestand op schijf",
  "episode.airDate": "Uitzenddatum",
  "episode.numberLabel": "Aflevering",
  "episode.quality": "Kwaliteit",
  "episode.missing": "Ontbreekt",
  "episode.noBlockedReleases":
    "Geen geblokkeerde releases geregistreerd voor deze aflevering.",
  "episode.untitledRelease": "Naamloze release",
  "episode.filler": "Filler",
  "episode.recap": "Recap",
  "episode.titleTba": "Nog niet bekend",
  "episode.special": "Special",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternatief",
  "seasonSection.noEpisodeRecords": "Geen afleveringsrecords voor dit seizoen.",
  "seriesOverview.selectColumn": "Selecteren",
  "seriesOverview.selectEpisodeForDelete": "{{name}} selecteren",
  "seriesOverview.selectSeasonForDelete":
    "Alle afleveringen in {{name}} selecteren",
  "seriesOverview.deleteSelectedEpisodeFiles":
    "{{count}} geselecteerde verwijderen",
  "seriesOverview.deleteEpisodeFilesTitle":
    "Geselecteerde afleveringsbestanden verwijderen",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Dit verwijdert permanent de bestanden op schijf voor de geselecteerde afleveringen. Afleveringsrecords blijven behouden.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{files}} bestanden over {{episodes}} afleveringen",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "{{count}} bestanden konden niet worden bekeken en verwijderen kan mislukken.",
  "mediaFile.pendingScan": "Scan in afwachting",
  "mediaFile.scanFailed": "Scan mislukt",
  "mediaFile.primary": "Primair",
  "mediaFile.additional": "Extra",
  "mediaFile.makePrimary": "Primair maken",
  "mediaFile.audioCount": "{{count}} audio",
  "mediaFile.subtitleCount": "{{count}} subs",
  "mediaFile.delete": "Bestand verwijderen",
  "subtitle.search": "Ondertitels zoeken",
  "subtitle.searching": "Zoeken…",
  "subtitle.download": "Downloaden",
  "subtitle.downloading": "Downloaden…",
  "subtitle.noResults": "Geen ondertitels gevonden",
  "subtitle.score": "Score",
  "subtitle.scoreWithValue": "Score: {{score}}",
  "subtitle.hearingImpaired": "HI",
  "subtitle.forced": "Forced",
  "subtitle.aiTranslated": "AI",
  "subtitle.machineTranslated": "Machine",
  "subtitle.external": "Extern",
  "subtitle.manualSearch": "Handmatig zoeken",
  "subtitle.providersRequiredTitle": "Ondertitelprovider vereist",
  "subtitle.providersRequiredBody":
    "Voeg minstens één ondertitelprovider toe en schakel die in voordat je naar ondertitels zoekt.",
  "subtitle.providersRequiredAction": "Ondertitelproviders openen",
  "subtitle.providerUnavailableTitle": "Ondertitelservice niet beschikbaar",
  "subtitle.providerUnavailableBody":
    "Ondertitelservice is momenteel niet beschikbaar voor dit bestand.",
  "subtitle.blocklist": "Blokkeerlijst",
  "subtitle.blocklisted": "Ondertitel toegevoegd aan blocklist",
  "subtitle.deleted": "Ondertitel verwijderd",
  "subtitle.onDisk": "Op schijf",
  "subtitle.releaseInfo": "Release",
  "subtitle.provider": "Provider",
  "subtitle.flags": "Vlaggen",
  "subtitle.synced": "Gesynchroniseerd",

  "settings.fillerPolicyLabel": "Filler-afleveringsbeleid",
  "settings.fillerPolicyDownloadAll": "Alle afleveringen downloaden",
  "settings.fillerPolicySkipFiller": "Filler-afleveringen overslaan",
  "settings.recapPolicyLabel": "Recap-afleveringsbeleid",
  "settings.recapPolicyDownloadAll": "Alle afleveringen downloaden",
  "settings.recapPolicySkipRecap": "Recap-afleveringen overslaan",
  "settings.monitorSpecialsLabel": "Specials & OVA's monitoren",
  "settings.monitorSpecialsDescription":
    "Monitor automatisch speciale afleveringen en OVA's bij het toevoegen van anime",
  "settings.interSeasonMoviesLabel": "Tussenseizoensfilms",
  "settings.interSeasonMoviesDescription":
    "Maak narratieve entries voor canonische films tussen seizoenen",
  "settings.monitorFillerMoviesLabel": "Fillerfilms monitoren",
  "settings.monitorFillerMoviesDescription":
    "Neem films die als filler zijn geclassificeerd op in de downloadwachtrij",
  "settings.importModeLabel": "Importmodus",
  "settings.importModeDescription":
    "Kies of Scryer het bestand aan de downloadzijde behoudt of verwijdert na een geverifieerde bibliotheekimport.",
  "settings.importModeHardlinkCopy": "Hardlink / Copy",
  "settings.importModeMove": "Verplaatsen",
  "settings.setPermissionsLinuxLabel": "Unix-permissies instellen",
  "settings.setPermissionsLinuxDescription":
    "Pas geconfigureerde file mode en groep toe bij Unix-imports. Numerieke groepen worden als GID's behandeld.",
  "settings.fileChmodLabel": "File chmod",
  "settings.folderChmodLabel": "Folder chmod",
  "settings.chownGroupLabel": "Groepseigenaar",
  "settings.fileChmodDeriveFromFolder": "Afleiden van folder chmod",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Eigenaar schrijven, overige lezen",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Eigenaar & groep schrijven, overige lezen",
  "settings.chmodPresetOwnerGroupWrite": "Eigenaar & groep schrijven",
  "settings.chmodPresetOwnerWriteGroupRead": "Eigenaar schrijven, groep lezen",
  "settings.chmodPresetEveryoneWrite": "Iedereen schrijven",
  "settings.chmodPresetCustom": "Custom",
  "settings.sidecarFilesTitle": "Sidecar-bestanden",
  "settings.libraryFullHashBackfillTitle": "Hashen op de achtergrond",
  "settings.libraryFullHashBackfillLabel": "Bestanden 's nachts hashen",
  "settings.libraryFullHashBackfillDescription":
    "Leest elk bestand in deze bibliotheek één keer 's nachts om de volledige inhoudshash vast te leggen. Zet dit uit voor bibliotheken op schijven die je in slaapstand houdt; de hash van een bestand wordt dan alleen gelezen wanneer een verplaatsing, import of controle die nodig heeft.",
  "settings.libraryFullHashBackfillDisableTitle":
    "Nachtelijk hashen uitschakelen?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Als je dit uitschakelt, kan Scryer minder goed garanderen dat bepaalde bestandsverplaatsingen 100% veilig zijn.",
  "settings.libraryFullHashBackfillDisableConfirm": "Uitschakelen",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Nachtelijk hashen ingeschakeld voor deze bibliotheek.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Nachtelijk hashen uitgeschakeld voor deze bibliotheek.",
  "settings.identityStorageTitle": "Identiteit & opslag",
  "settings.mediaProfilesTitle": "Mediaprofielen",
  "settings.mediaProfilesHelp":
    "Laat op Catalogusstandaard overnemen staan om de catalogus te volgen, of overschrijf per bibliotheek. De opgeloste waarde wordt onder elk control getoond.",
  "settings.importBehaviorTitle": "Importgedrag",
  "settings.libraryUnsavedChanges": "Niet-opgeslagen wijzigingen",
  "settings.nfoWriteOnImportLabel": "NFO schrijven bij import",
  "settings.nfoWriteOnImportDescription":
    "Schrijf Kodi/Jellyfin/Emby-compatibele .nfo-metadatabestanden naast geïmporteerde media; een bestaand .nfo-bestand wordt nooit overschreven",
  "settings.plexmatchWriteOnImportLabel": ".plexmatch schrijven bij import",
  "settings.plexmatchWriteOnImportDescription":
    "Schrijf Plex hintbestanden voor nauwkeurige seriesmatching zonder naam te raden",
  "settings.minAvailabilityLabel": "Minimale beschikbaarheid",
  "settings.minAvailability.announced": "Aangekondigd",
  "settings.minAvailability.in_cinemas": "In de bioscoop",
  "settings.minAvailability.released": "Uitgebracht",

  "status.titleRequired": "Titel is verplicht.",
  "status.facetRequired": "Facet is verplicht.",
  "status.catalogAddSuccess": "{{name}} toegevoegd aan catalogus.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} toegevoegd aan catalogus. Automatisch zoeken in wachtrij gezet.",
  "status.requestSubmitted": "Aanvraag ingediend voor {{name}}.",
  "status.queueSuccess": "{{name}} in wachtrij gezet",
  "status.primaryMovieFileUpdated": "Primair filmbestand bijgewerkt",
  "status.episodeFilesDeleteQueued":
    "Verwijdering van {{count}} afleveringsbestanden in wachtrij gezet",
  "status.episodeFilesDeleted": "{{count}} afleveringsbestanden verwijderd",
  "status.queuedLatest": "Laatste release voor {{name}} in wachtrij gezet",
  "status.nothingFound": "Geen resultaten gevonden.",
  "status.searchingTvdb": 'TVDB-metadata zoeken voor "{{query}}".',
  "status.foundTvdb": "{{count}} TVDB-resultaat/resultaten gevonden.",
  "status.foundNzb": "{{count}} NZBGeek-resultaat/resultaten gevonden.",
  "status.renamePreviewGenerated":
    "Hernoemvoorbeeld klaar: {{renamable}} van {{total}} bestand(en) kunnen worden hernoemd.",
  "status.renameQueued":
    "Hernoemen op de achtergrond; voortgang verschijnt in Activiteit.",
  "status.releaseMissingCandidateToken":
    "Geselecteerde release mist een geverifieerde candidate token.",
  "status.searchResultsExpired": "Zoekresultaten verlopen, zoek opnieuw",
  "status.deleteCatalogConfirm":
    "{{name}} uit catalogus verwijderen? Gebruik de optie hieronder om ook lokale bestanden te verwijderen.",
  "status.bulkMonitorSuccess": "{{count}} titels gemonitord.",
  "status.bulkMonitorPartial":
    "{{count}} titels gemonitord; {{failed}} mislukt.",
  "status.bulkMonitorFailed": "Kon geselecteerde titels niet monitoren.",
  "status.bulkUnmonitorSuccess": "{{count}} titels niet meer gemonitord.",
  "status.bulkUnmonitorPartial":
    "{{count}} titels niet meer gemonitord; {{failed}} mislukt.",
  "status.bulkUnmonitorFailed": "Kon geselecteerde titels niet demonitoreren.",
  "status.bulkTitleUpdateSuccess": "{{count}} titels bijgewerkt.",
  "status.bulkTitleUpdatePartial":
    "{{count}} titels bijgewerkt; {{failed}} mislukt.",
  "status.bulkTitleUpdateFailed": "Kon geselecteerde titels niet bijwerken.",
  "status.bulkDeletePreviewFailed":
    "Kon verwijdervoorbeeld niet voorbereiden voor {{failed}} geselecteerde titels.",
  "status.bulkTitleDeleteFailed": "Kon geselecteerde titels niet verwijderen.",
  "status.bulkRenamePreviewFailed":
    "Kon hernoemvoorbeeld niet tonen voor {{failed}} titels.",
  "status.bulkRenameFailed": "Kon geselecteerde titels niet hernoemen.",
  "status.bulkRenameQueued":
    "{{count}} titels worden op de achtergrond hernoemd; voortgang verschijnt in Activiteit.",
  "status.bulkRenameForbidden":
    "Je hebt geen permissie om titels te hernoemen in elke geselecteerde bibliotheek.",
  "status.titleMatchUpdated": "Match bijgewerkt voor {{name}}.",
  "status.languageChanged": "Taal van de interface ingesteld op {{language}}.",

  "status.editingIndexer": "Indexer {{name}} bewerken",
  "status.editingDownloadClient": "Downloadclient {{name}} bewerken",
  "status.editingSubtitleProvider": "Ondertitelprovider {{name}} bewerken",
  "status.deletingUser": "Gebruiker {{name}} verwijderen?",
  "status.deletingUserListsWarning":
    "De lijsten die deze gebruiker volgt en hun synchronisatiegeschiedenis worden ook verwijderd.",
  "status.userLoginEnabled": "Login ingeschakeld voor {{name}}.",
  "status.userLoginDisabled": "Login uitgeschakeld voor {{name}}.",
  "status.deletingIndexer": "Indexer {{name}} verwijderen?",
  "status.deletingSubtitleProvider": "Ondertitelprovider {{name}} verwijderen?",
  "status.userRequired": "Gebruikersnaam en wachtwoord zijn verplicht.",
  "status.passwordRequired": "Wachtwoord is verplicht.",
  "status.failedToCreate": "Kon item niet aanmaken.",
  "status.failedToDelete": "Kon item niet verwijderen.",
  "status.failedToLoad": "Kon data niet laden.",
  "status.failedToUpdate": "Kon item niet bijwerken.",
  "status.managePermissionsRequired":
    "Manage Permissions is vereist om permissies te bewerken.",
  "status.indexerCreated": "Indexer opgeslagen.",
  "status.indexerUpdated": "Indexer bijgewerkt.",
  "status.indexerSynced": "Indexers beheerd door {{name}} gesynchroniseerd.",
  "status.mismatchRecoveryQueued":
    "{{count}} mismatch recovery item(s) in wachtrij gezet.",
  "status.titleScanSuccess":
    "Scan voltooid. {{imported}} geïmporteerd, {{skipped}} overgeslagen, {{unmatched}} niet gematcht.",
  "status.titleMonitoringEnabled": "Titelmonitoring ingeschakeld.",
  "status.titleMonitoringDisabled": "Titelmonitoring uitgeschakeld.",
  "status.indexerDeleted": "Indexer {{name}} verwijderd.",
  "plugins.failure.invalidConfig":
    "De plug-in kan deze instellingen niet gebruiken. Controleer ze en probeer het opnieuw.",
  "plugins.failure.authFailed":
    "De dienst heeft de inloggegevens geweigerd. Controleer de API-sleutel, gebruikersnaam of het wachtwoord.",
  "plugins.failure.rateLimited":
    "De dienst vroeg Scryer om het rustiger aan te doen. Probeer het over een tijdje opnieuw.",
  "plugins.failure.upstreamUnavailable":
    "De dienst was niet bereikbaar of gaf geen antwoord. Controleer het adres en probeer het opnieuw.",
  "plugins.failure.unsupported": "De plug-in ondersteunt dit niet.",
  "plugins.failure.temporary":
    "De plug-in liep tegen een tijdelijk probleem aan. Probeer het over een tijdje opnieuw.",
  "plugins.failure.permanent":
    "De plug-in kon dit verzoek niet uitvoeren. Opnieuw proberen helpt pas als er iets verandert.",
  "plugins.failure.hostFailure":
    "De plug-in is onverwacht gestopt. Het Scryer-logboek bevat de details.",
  "plugins.failure.timedOut":
    "De plug-in deed er te lang over om te antwoorden.",
  "plugins.failure.resourceLimit": "De plug-in had onvoldoende geheugen.",
  "plugins.failure.withDetail": "{{reason}} Details: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "De dienst heeft de gebruikersnaam of het wachtwoord geweigerd. Controleer beide en probeer het opnieuw.",
  "plugins.failure.invalidApiKey":
    "De dienst heeft de API-sleutel geweigerd. Controleer de sleutel en probeer het opnieuw.",
  "plugins.failure.invalidPasskey":
    "De dienst heeft de passkey geweigerd. Controleer de passkey en probeer het opnieuw.",
  "plugins.failure.invalidCookie":
    "De dienst heeft de sessiecookie geweigerd. Kopieer een nieuwe cookie uit je browser en probeer het opnieuw.",
  "plugins.failure.captchaRequired":
    "De dienst vraagt om een CAPTCHA. Log één keer in op de website van de dienst en probeer het daarna opnieuw.",
  "plugins.failure.twoFactorRequired":
    "De dienst vereist een tweestapsverificatiecode voor deze aanmelding. Gebruik in plaats daarvan een API-sleutel of app-wachtwoord.",
  "plugins.failure.accountBanned":
    "De dienst heeft dit account verbannen. Neem contact op met de dienst om dit op te lossen.",
  "plugins.failure.accountDisabled":
    "De dienst heeft dit account uitgeschakeld. Controleer het account op de website van de dienst.",
  "plugins.failure.endpointNotFound":
    "De dienst is niet gevonden op dit adres. Controleer de URL en het basispad.",
  "plugins.failure.tlsError":
    "Een beveiligde verbinding met de dienst is mislukt. Controleer het adres en het certificaat.",
  "plugins.failure.invalidResponse":
    "De dienst stuurde een antwoord dat de plug-in niet kon lezen. Controleer of het adres naar de juiste dienst verwijst.",
  "plugins.failure.quotaExceeded":
    "Het account heeft zijn quotum bij de dienst opgebruikt. Wacht tot het wordt gereset of verhoog de limiet.",
  "plugins.failure.itemNotFound": "De dienst heeft dit item niet meer.",
  "plugins.failure.downloadRejected":
    "De downloadclient heeft deze download geweigerd.",
  "plugins.failure.pathNotWritable":
    "De plug-in kon niet schrijven naar de ingestelde map. Controleer of de map bestaat en beschrijfbaar is.",
  "plugins.failure.unknown": "De plug-in heeft een probleem gemeld: {{code}}.",
  "status.testingIndexerConnection": "Verbinding testen…",
  "status.indexerConnectionTestPassed":
    "Verbindingstest voor indexer geslaagd.",
  "status.indexerConnectionTestFailed": "Verbindingstest voor indexer mislukt.",
  "status.testingSubtitleProviderConnection":
    "Verbinding met ondertitelprovider testen…",
  "status.subtitleProviderConnectionTestPassed":
    "Verbindingstest voor ondertitelprovider geslaagd.",
  "status.subtitleProviderConnectionTestFailed":
    "Verbindingstest voor ondertitelprovider mislukt.",
  "status.ruleCreated": "Regel opgeslagen.",
  "status.ruleUpdated": "Regel bijgewerkt.",
  "status.ruleDeleted": "Regel {{name}} verwijderd.",
  "status.ruleToggled": "Regel {{name}} {{state}}.",
  "status.editingRule": "Regel {{name}} bewerken",
  "status.deletingRule": "Regel {{name}} verwijderen?",
  "status.mediaServerCreated": "Mediaserververbinding opgeslagen.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Mediaserververbinding opgeslagen, maar deze abonnementen voor bibliotheekvernieuwing zijn niet aangemaakt: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Mediaserververbinding bijgewerkt.",
  "status.mediaServerDeleted": "Mediaserver {{name}} verwijderd.",
  "status.plexServersDiscovered": "Plex-servers geladen.",
  "status.editingMediaServer": "Mediaserver {{name}} bewerken",
  "status.deletingMediaServer": "Mediaserver {{name}} verwijderen?",
  "status.testingMediaServerConnection":
    "Verbinding met mediaserver {{server}} testen…",
  "status.mediaServerConnectionTestPassed":
    "Verbindingstest voor mediaserver {{server}} geslaagd.",
  "status.mediaServerConnectionTestFailed":
    "Verbindingstest voor mediaserver {{server}} mislukt.",
  "status.downloadClientCreated": "Downloadclient opgeslagen.",
  "status.downloadClientUpdated": "Downloadclient bijgewerkt.",
  "status.downloadClientDeletedWithMappings":
    "Downloadclient {{name}} verwijderd. {{count}} indexer(s) teruggezet naar Automatic.",
  "status.indexerDownloadClientMappingSaving":
    "Downloadclient-routering opslaan…",
  "status.indexerDownloadClientMappingSaved":
    "Downloadclient-routering opgeslagen voor {{name}}.",
  "status.testingDownloadClient": "{{client}}-verbinding testen…",
  "status.downloadClientConnectionTestPassed":
    "{{client}}-verbindingstest geslaagd.",
  "status.downloadClientConnectionTestFailed":
    "{{client}}-verbindingstest mislukt.",
  "status.autoSearchNoCandidates":
    "Geen release gevonden voor {{name}}: geen indexer gaf een candidate terug. Controleer indexer routing-categorieën en indexerstatus.",
  "status.autoSearchAllRejected":
    "Geen release gevonden voor {{name}}: automatisch zoeken wees alle {{count}} candidates af. {{reasons}}",
  "status.queueFailed": "Wachtrijoperatie mislukt.",
  "status.apiError": "Verzoek mislukt",
  "status.permissionDenied": "Je hebt geen permissie voor deze actie.",

  "user.created": "Gebruiker {{name}} aangemaakt.",
  "user.permissionsUpdated": "Permissies bijgewerkt voor {{name}}.",
  "user.passwordUpdated": "Wachtwoord bijgewerkt voor {{name}}.",
  "user.mfaReset": "Authenticatiefactoren gereset voor {{name}}.",

  "profile.accountInfo": "Account",
  "profile.appearance": "Weergave",
  "profile.appearanceDescription":
    "Personaliseer hoe Scryer eruitziet voor je account.",
  "profile.highlightColor": "Accentkleur",
  "profile.highlightColorHelp":
    "Gebruikt bij selectie, actieve navigatie, badges en primaire acties.",
  "profile.highlightColorCustom": "Custom kleur",
  "profile.highlightColorModel": "Kleurmodel",
  "profile.highlightColorApply": "Kleur toepassen",
  "profile.highlightColorCancel": "Annuleren",
  "profile.highlightColorSaved": "Accentkleur bijgewerkt.",
  "profile.highlightColorSaveFailed": "Kon accentkleur niet bijwerken.",
  "color.indigo": "Indigo",
  "color.violet": "Paars",
  "color.sky": "Hemelsblauw",
  "color.teal": "Turkoois",
  "color.emerald": "Smaragdgroen",
  "color.green": "Groen",
  "color.cyan": "Cyaan",
  "color.rose": "Roze",
  "color.red": "Rood",
  "color.fuchsia": "Fuchsia",
  "color.magenta": "Magenta",
  "color.crab": "Krab",
  "profile.changePassword": "Wachtwoord wijzigen",
  "profile.currentPassword": "Huidig wachtwoord",
  "profile.newPassword": "Nieuw wachtwoord",
  "profile.confirmPassword": "Wachtwoord bevestigen",
  "profile.passwordMismatch": "Wachtwoorden komen niet overeen",
  "profile.passwordUpdated": "Wachtwoord succesvol bijgewerkt.",
  "profile.passkeys": "Passkeys",
  "profile.passkeysDescription":
    "Voeg passkeys toe of verwijder ze voor sneller inloggen op je apparaten.",
  "profile.passkeyAdd": "Passkey toevoegen",
  "profile.passkeyAdding": "Passkey toevoegen…",
  "profile.passkeyLabel": "Passkey",
  "profile.passkeyCreatedAt": "Aangemaakt",
  "profile.passkeyLastUsedAt": "Laatst gebruikt",
  "profile.passkeyNeverUsed": "Nooit gebruikt",
  "profile.passkeyAdded": "Passkey toegevoegd.",
  "profile.passkeyDeleted": "Passkey verwijderd.",
  "profile.passkeyDeleteConfirmTitle": "Passkey verwijderen?",
  "profile.passkeyDeleteConfirmDescription":
    "Met deze passkey kun je niet meer inloggen op je account.",
  "profile.passkeyDeleteFailed": "Kon passkey niet verwijderen.",
  "profile.passkeyOperationFailed": "Passkey-verzoek mislukt.",
  "profile.totp": "Authenticator app",
  "profile.totpDescription":
    "Gebruik een eenmalige code uit 1Password of een andere authenticator voor step-up verificatie.",
  "profile.totpStartEnrollment": "Authenticator instellen",
  "profile.totpOpenSetupLink": "Setuplink openen",
  "profile.totpSecret": "Setup key",
  "profile.totpCode": "Eenmalige code",
  "profile.totpVerifyAndEnable": "Verifiëren en inschakelen",
  "profile.totpEnabled": "Authenticator app ingeschakeld.",
  "profile.totpDisabled": "Authenticator app ontkoppeld.",
  "profile.totpEnabledAt": "Ingeschakeld",
  "profile.totpLastUsedAt": "Laatst gebruikt",
  "profile.totpRecoveryRemaining": "Herstelcodes over",
  "profile.totpRecoveryCodes": "Herstelcodes",
  "profile.totpActionDescription":
    "Voer een authenticatorcode in om deze authenticator te beheren.",
  "profile.totpDisable": "Authenticator ontkoppelen",
  "profile.totpRegenerateRecoveryCodes": "Nieuwe herstelcodes",
  "profile.totpRecoveryCodesRegenerated": "Herstelcodes opnieuw gegenereerd.",
  "profile.totpOperationFailed": "Authenticator-verzoek mislukt.",
  "profile.linkedAccountsEmpty": "Er zijn nog geen externe accounts gekoppeld.",
  "profile.linkedAccountsLoadFailed": "Kon gekoppelde accounts niet laden.",
  "profile.linkAccountLoadFailed": "Kon koppelopties niet laden.",
  "profile.linkedAccountConnection": "Verbinding",
  "profile.linkedAccountUnknownConnection": "Onbekende verbinding",
  "profile.linkedAccountStatus": "Status",
  "profile.linkJellyfinAccount": "Jellyfin / Silo koppelen",
  "profile.linkPlexAccount": "Plex koppelen",
  "profile.linkAccountConnection": "Verbinding",
  "profile.linkAccountUsername": "Gebruikersnaam",
  "profile.linkAccountChooseAccount": "Kies een account",
  "profile.linkAccountAlreadyLinked": "{{username}} (al gekoppeld)",
  "profile.linkAccountPassword": "Wachtwoord",
  "profile.linkAccountPasswordlessHint":
    "Laat leeg als dit Jellyfin-account geen wachtwoord heeft. Accounts zonder wachtwoord kunnen worden gekoppeld, maar niet gebruikt om in te loggen op Scryer.",
  "profile.linkAccountSubmit": "Account koppelen",
  "profile.linkAccountCancel": "Annuleren",
  "profile.linkAccountNoConnections": "Geen geschikte verbinding beschikbaar.",
  "profile.linkAccountLinked": "Extern account gekoppeld.",
  "profile.linkAccountFailed": "Kon extern account niet koppelen.",
  "profile.signInWithPlexToLink": "Inloggen met Plex",
  "profile.unlinkAccount": "Ontkoppelen",
  "profile.linkedAccountUnlinked": "Gekoppeld account verwijderd.",
  "profile.linkedAccountUnlinkFailed": "Kon account niet ontkoppelen.",

  "auth.signIn": "Inloggen",
  "auth.signingIn": "Inloggen…",
  "auth.username": "Gebruikersnaam",
  "auth.password": "Wachtwoord",
  "auth.totpCode": "Eenmalige code",
  "auth.signInFailedGeneric":
    "Inloggen mislukt. Controleer je inloggegevens en probeer het opnieuw.",
  "auth.signInRateLimited":
    "Te veel inlogpogingen. Wacht even en probeer het opnieuw.",
  "auth.signInWithScryerPassword": "Inloggen met Scryer-wachtwoord",
  "auth.signInWithJellyfin": "Inloggen met Jellyfin / Silo",
  "auth.jellyfinFailed": "Jellyfin-inloggen mislukt.",
  "auth.signInWithPlex": "Inloggen met Plex",
  "auth.plexFailed": "Plex-inloggen mislukt.",
  "auth.plexPinFlowPending": "Voltooi het inloggen in het Plex-venster.",
  "auth.passkeySigningIn": "Inloggen met passkey…",
  "auth.passkeyUnsupported": "Deze browser ondersteunt geen passkeys.",
  "auth.passkeyCancelled": "Passkey-verzoek is geannuleerd.",
  "auth.totpCodeRequired":
    "Voer je Scryer eenmalige code in om het inloggen te voltooien.",
  "auth.mfaSetupTitle": "Scryer MFA instellen",
  "auth.mfaSetupDescription":
    "Je inloggen is gelukt. Stel nu Scryer eenmalige codes in zodat toekomstige inlogpogingen kunnen worden geverifieerd.",
  "auth.mfaSetupStartFailed": "Kon MFA-setup niet starten.",
  "auth.mfaSetupCompleteFailed": "Kon MFA-setup niet voltooien.",
  "auth.mfaSetupCancel": "Terug naar inloggen",
  "auth.mfaRecoveryCodesDescription":
    "Bewaar deze herstelcodes op een veilige plek. Elke code kan één keer worden gebruikt als je geen toegang hebt tot je authenticator.",
  "auth.continue": "Doorgaan",
  "auth.logoutButton": "Uitloggen",

  "nav.wanted": "Gezocht",
  "nav.requests": "Aanvragen",
  "requests.empty": "Geen openstaande aanvragen voor dit filter.",
  "requests.emptyMine": "Geen aanvragen voor dit filter.",
  "requests.mode.admin": "Wachtrij",
  "requests.mode.mine": "Mijn",
  "requests.approve": "Goedkeuren",
  "requests.approveTitle": "Aanvraag goedkeuren",
  "requests.approvedQualityProfile": "Goedgekeurd kwaliteitsprofiel",
  "requests.approvedMonitorType": "Goedgekeurde monitoring",
  "requests.dismiss": "Afwijzen",
  "requests.reopen": "Heropenen",
  "requests.requesterFilter.label": "Aanvrager",
  "requests.requesterFilter.all": "Alle aanvragers",
  "status.requestReopened": "Aanvraag voor {{name}} heropend.",
  "requests.modify": "Wijzigen",
  "requests.modifyTitle": "Aanvraag wijzigen",
  "requests.saveChanges": "Wijzigingen opslaan",
  "requests.cancelRequest": "Aanvraag annuleren",
  "requests.requesters": "Aanvragers",
  "requests.requestedQualityProfile": "Aangevraagd kwaliteitsprofiel",
  "requests.requestedMonitorType": "Aangevraagde monitoring",
  "requests.libraryDefaultProfile": "Bibliotheekstandaard",
  "requests.updated": "Bijgewerkt",
  "requests.status.pending": "In afwachting",
  "requests.status.approved": "Goedgekeurd",
  "requests.status.canceled": "Geannuleerd",
  "status.requestApproved": "{{name}} goedgekeurd.",
  "status.requestApprovedSearchFailed":
    "{{name}} goedgekeurd, maar het gezochte zoeken werd niet in de wachtrij gezet: {{error}}",
  "status.requestDismissed": "Aanvraag voor {{name}} afgewezen.",
  "status.requestUpdated": "Aanvraag voor {{name}} bijgewerkt.",
  "status.requestCanceled": "Aanvraag voor {{name}} geannuleerd.",
  "wanted.title": "Gezochte items",
  "wanted.refreshing": "Vernieuwen…",
  "wanted.filterTitle": "Titelfilter",
  "wanted.filterTitlePlaceholder": "Titels filteren…",
  "wanted.totalCount": "{{count}} items",
  "wanted.colTitle": "Titel",
  "wanted.colType": "Type",
  "wanted.colStatus": "Status",
  "wanted.colConvergence": "Convergentie",
  "wanted.colLastSearch": "Laatste zoekactie",
  "wanted.colIndexers": "Indexers",
  "wanted.convergence.searching": "Zoeken {{covered}}/{{routed}}",
  "wanted.convergence.converged": "RSS volgen",
  "wanted.convergence.convergedHint":
    "Alle indexers doorzocht — nieuwe releases komen via RSS. Voer een zoekactie uit om opnieuw te controleren.",
  "wanted.convergence.deferred": "Wachten op indexer quota",
  "wanted.convergence.deferredHint":
    "Alle resterende indexers zijn aan het afkoelen of zonder quota; zoeken hervat automatisch.",
  "wanted.convergence.queuedHot": "In wachtrij · recent",
  "wanted.convergence.queuedCold": "In wachtrij · long tail",
  "wanted.searchJobStarted": "Zoekactie gestart.",
  "wanted.searchJobComplete":
    "Zoekactie voltooid: {{processed}} doorzocht, {{grabbed}} opgehaald, {{failed}} mislukt.",
  "wanted.searchJobCancelled":
    "Zoekactie geannuleerd na {{processed}} item(s); {{grabbed}} opgehaald.",
  "wanted.colPhase": "Fase",
  "wanted.colLatestDecision": "Laatste beslissing",
  "wanted.colScore": "Score",
  "wanted.searchNow": "Nu zoeken",
  "wanted.pause": "Pauzeren",
  "wanted.resume": "Hervatten",
  "wanted.actionRecoverMismatch": "Mismatch herstellen",
  "wanted.status.wanted": "Gezocht",
  "wanted.status.grabbed": "Opgehaald",
  "wanted.status.completed": "Voltooid",
  "wanted.status.paused": "Gepauzeerd",
  "wanted.type.movie": "Film",
  "wanted.type.episode": "Aflevering",
  "wanted.type.seriesMovie": "Seriefilm",
  "wanted.decision.eligible": "Geschikt",
  "wanted.decision.titleMismatch": "Titel mismatch",
  "wanted.decision.episodeMismatch": "Aflevering komt niet overeen",
  "wanted.decision.categoryMismatch": "Categorie komt niet overeen",
  "wanted.decision.ambiguousIdentity": "Onduidelijke identiteit",
  "wanted.decision.qualityBlocked": "Geblokkeerd door kwaliteit",
  "wanted.decision.episodeAvailabilityBlocked": "Wacht op uitzenddatum",
  "wanted.decision.minimumSeeders": "Te weinig seeders",
  "wanted.decision.packBelowMissingThreshold":
    "Pack onder drempel voor ontbrekende items",
  "wanted.decision.upgradeRejected": "Upgrade afgewezen",
  "wanted.decision.pendingDelay": "Wacht op vertraging",
  "wanted.decision.alreadyActive": "Al actief",
  "wanted.decision.acceptInitial": "Eerste acceptatie",
  "wanted.decision.acceptUpgrade": "Upgrade accepteren",
  "wanted.decision.rejectInsufficientDelta": "Onvoldoende verschil",
  "wanted.decision.rejectCooldown": "Afkoelperiode",
  "wanted.decision.rejectNotAllowed": "Niet toegestaan",
  "wanted.loadingDecisions": "Releasebeslissingen laden…",
  "wanted.noDecisions": "Nog geen releasebeslissingen vastgelegd.",
  "wanted.standby": "Reserve · {{count}}",
  "wanted.standbyTooltip":
    "{{count}} opgeslagen kandidaten worden geprobeerd als de huidige poging om te ophalen mislukt.",
  "wanted.standbyScopeNote":
    "Telt rijen binnen dit bereik; seizoenspakketten worden geteld op de ankeraflevering van het seizoen.",
  "wanted.loadingStandby": "Opgeslagen kandidaten laden…",
  "wanted.standbyCandidates": "Standby-kandidaten · {{count}}",
  "wanted.standbyRank": "Rang {{rank}}",
  "wanted.standbyIndexer": "Indexer",
  "wanted.standbySize": "Grootte",
  "wanted.standbySeeders": "Seeders",
  "wanted.standbyScore": "Score",
  "wanted.standbyAge": "Leeftijd",
  "wanted.seasonPack": "Seizoenspakket",
  "wanted.noStandbyCandidates": "geen standby-kandidaten",
  "wanted.noItems": "Geen gewenste items gevonden.",
  "wanted.context.movie": "Gewenst filmitem",
  "wanted.context.episode": "Gewenst afleveringsitem",
  "wanted.context.seasonEpisode":
    "Gewenst afleveringsitem seizoen {{seasonNumber}}",
  "wanted.context.seriesMovie": "Gewenst seriesfilmitem",
  "wanted.prev": "Vorige",
  "wanted.next": "Volgende",
  "wanted.timeNow": "nu",
  "wanted.timeHoursMinutes": "{{hours}}u {{minutes}}m",
  "wanted.timeMinutes": "{{minutes}}m",
  "wanted.decRelease": "Release",
  "wanted.decDecision": "Beslissing",
  "wanted.decScore": "Score",
  "wanted.decDelta": "Delta",
  "wanted.decSize": "Grootte",
  "wanted.decDate": "Datum",
  "wanted.scoreBreakdown": "Score-overzicht",
  "wanted.tabWanted": "Gewenste items",
  "wanted.tabCutoff": "Cutoff niet bereikt",

  "cutoff.title": "Upgrades",
  "cutoff.searchAll": "Alles doorzoeken",
  "cutoff.searchProgress": "{{current}} van {{total}} doorzoeken…",
  "cutoff.colTitleEpisode": "Titel / aflevering",
  "cutoff.colCurrentQuality": "Huidig",
  "cutoff.colTargetQuality": "Doel",
  "cutoff.noItems":
    "Alle gemonitorde films en afleveringen halen de cutoff van hun kwaliteitsprofiel.",
  "cutoff.totalCount": "{{count}} items onder cutoff",
  "cutoff.filterFacet": "Type",
  "cutoff.allFacets": "Alle types",

  "settings.notifications": "Meldingen",
  "settings.notificationChannels": "Kanalen",
  "settings.notificationSubscriptions": "Abonnementen",
  "settings.notificationChannelCreate": "Kanaal toevoegen",
  "settings.notificationChannelCreateNew": "Nieuw kanaal aanmaken",
  "settings.notificationChannelUpdate": "Kanaal bijwerken",
  "settings.notificationSubscriptionCreate": "Abonnement toevoegen",
  "settings.notificationSubscriptionCreateNew": "Nieuw abonnement aanmaken",
  "settings.notificationSubscriptionUpdate": "Abonnement bijwerken",
  "settings.notificationChannelConfirmDiscardTitle":
    "Huidige kanaalwijzigingen negeren?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Je huidige wijzigingen aan het meldingskanaal gaan verloren.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Huidige abonnementswijzigingen negeren?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Je huidige wijzigingen aan het meldingsabonnement gaan verloren.",
  "settings.notificationNoChannels": "Geen meldingskanalen geconfigureerd.",
  "settings.notificationNoSubscriptions":
    "Geen meldingsabonnementen geconfigureerd.",
  "settings.notificationEventType": "Gebeurtenistype",
  "settings.notificationScope": "Bereik",
  "settings.notificationScope.global": "Globaal",
  "settings.notificationScope.facet": "Facet",
  "settings.notificationScope.title": "Titel",
  "settings.notificationScopeId": "Bereik-ID",
  "settings.notificationScopeIdPlaceholderTitle": "Titel-ID",
  "settings.notificationChannel": "Kanaal",
  "settings.notificationTest": "Testen",
  "settings.notificationTestSuccess": "Testmelding succesvol verzonden.",
  "settings.notificationTestFailed": "Testmelding mislukt.",
  "settings.notificationProviderType": "Providertype",
  "settings.notificationNoProviders":
    "Geen meldingsplugins geïnstalleerd. Installeer eerst een meldingsplugin via de pagina Plugins.",
  "settings.notificationJellyfinSubscriptionHint":
    "Import voltooid is de gebruikelijke Jellyfin / Silo-scantrigger na import. Alleen Jellyfin / Silo-gebeurtenissen die de bibliotheek kunnen verversen zijn hier beschikbaar.",
  "settings.notificationEvent.grab": "Release opgehaald",
  "settings.notificationEvent.download": "Download mislukt",
  "settings.notificationEvent.upgrade": "Upgrade geïmporteerd",
  "settings.notificationEvent.importComplete": "Import voltooid",
  "settings.notificationEvent.importRejected": "Import geblokkeerd",
  "settings.notificationEvent.rename": "Bestand hernoemd",
  "settings.notificationEvent.titleAdded": "Titel toegevoegd",
  "settings.notificationEvent.titleDeleted": "Titel verwijderd",
  "settings.notificationEvent.titleMoved": "Titel verplaatst",
  "settings.notificationEvent.fileDeleted": "Bestand verwijderd",
  "settings.notificationEvent.fileRestored": "Bestand hersteld",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Bestand verwijderd voor upgrade",
  "settings.notificationEvent.postProcessingCompleted":
    "Post-processing voltooid",
  "settings.notificationEvent.subtitleDownloaded": "Ondertitel gedownload",
  "settings.notificationEvent.subtitleSearchFailed":
    "Ondertitelzoekactie mislukt",
  "settings.notificationEvent.mediaRequestSubmitted": "Mediaverzoek ingediend",
  "settings.notificationEvent.mediaRequestApproved": "Mediaverzoek goedgekeurd",
  "settings.notificationEvent.mediaRequestRejected": "Mediaverzoek afgewezen",
  "settings.notificationEvent.mediaRequestCanceled": "Mediaverzoek geannuleerd",
  "settings.notificationEvent.healthIssue": "Gezondheidsprobleem",
  "settings.notificationEvent.healthRestored": "Gezondheid hersteld",
  "settings.notificationEvent.applicationUpdate": "Applicatie-update",
  "settings.notificationEvent.manualInteractionRequired":
    "Handmatige actie vereist",
  "settings.notificationEvent.test": "Testmelding",
  "settings.notificationEvent.listTitleAdded": "Titel toegevoegd door lijst",
  "settings.notificationEvent.listRequestSubmitted": "Lijstverzoek ingediend",
  "settings.notificationEvent.listItemHeld": "Lijstitem vastgehouden",
  "settings.notificationEvent.listTitleLeft": "Titel van lijst verdwenen",
  "settings.notificationEvent.listSyncFailed": "Lijstsynchronisatie mislukt",
  "settings.notificationEvent.listUnfollowed": "Lijst niet meer gevolgd",
  "status.notificationChannelCreated": "Meldingskanaal opgeslagen.",
  "status.notificationChannelUpdated": "Meldingskanaal bijgewerkt.",
  "status.notificationChannelDeleted": "Meldingskanaal {{name}} verwijderd.",
  "status.notificationSubscriptionCreated": "Meldingsabonnement opgeslagen.",
  "status.notificationSubscriptionUpdated": "Meldingsabonnement bijgewerkt.",
  "status.notificationSubscriptionDeleted": "Meldingsabonnement verwijderd.",
  "status.editingNotificationChannel": "Kanaal {{name}} bewerken",
  "status.deletingNotificationChannel": "Meldingskanaal {{name}} verwijderen?",
  "status.editingNotificationSubscription": "Abonnement bewerken",
  "status.deletingNotificationSubscription":
    "Dit meldingsabonnement verwijderen?",

  "wanted.tabPending": "In afwachting",
  "pending.title": "Releases in afwachting",
  "pending.noItems": "Geen releases in afwachting.",
  "pending.colRelease": "Release",
  "pending.colScore": "Score",
  "pending.colSize": "Grootte",
  "pending.colIndexer": "Indexer",
  "pending.colAddedAt": "Toegevoegd",
  "pending.colDelayUntil": "Beschikbaar",
  "pending.colReason": "Reden",
  "pending.colRole": "Rol",
  "pending.role.primary": "Primair",
  "pending.role.fallback": "Reserve",
  "pending.status.needsReview": "Beoordeling nodig",
  "pending.phase.needsReview": "Beoordeling",
  "pending.forceGrab": "Nu ophalen",
  "pending.dismiss": "Negeren",
  "pending.grabbed": "Release opgehaald.",
  "pending.grabRejected":
    "Ophalen afgewezen — de release is geblokkeerd of niet beschikbaar.",
  "pending.dismissed": "Release genegeerd.",

  "setup.welcomeTitle": "Welkom bij Scryer",
  "setup.welcomeDescription": "Laten we de basis instellen om te beginnen.",
  "setup.freshSetup": "Opnieuw instellen",
  "setup.freshSetupDescription":
    "Configureer mediapaden, installeer providers zoals qBittorrent, en voeg clients en indexers stap voor stap toe.",
  "setup.importSetup": "Importeren vanuit Sonarr / Radarr",
  "setup.importSetupDescription":
    "Breng je bestaande configuratie over naar Scryer.",
  "setup.restoreSetup": "Herstellen vanuit backup",
  "setup.restoreSetupDescription":
    "Upload een Scryer-backupbundle en herstel deze nieuwe instantie.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Mediapaden",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Downloadclient",
  "setup.stepIndexer": "Indexer",
  "setup.stepSummary": "Overzicht",
  "setup.stepConnect": "Verbinden",
  "setup.stepRestore": "Herstellen",
  "setup.restoreTitle": "Herstellen vanuit een backupbundle",
  "setup.restoreDropTargetTitle": "Sleep een backupbundel hierheen",
  "setup.restoreDropTargetFormats":
    "Alleen versleutelde .enc-back-ups worden ondersteund.",
  "setup.restoreSelectFile": "Bestand selecteren",
  "setup.restoreClearFile": "Selectie wissen",
  "setup.restoreNoFile": "Kies een backupbundel om door te gaan.",
  "setup.restorePasswordRequired":
    "Voer het bundelwachtwoord in voordat je doorgaat.",
  "setup.restoreInspect": "Bundel inspecteren",
  "setup.restoreApply": "Nu herstellen",
  "setup.restoreChooseAnother": "Andere bundel kiezen",
  "setup.restoreSummaryTitle": "Bundel-inhoud",
  "setup.restoreConfirmDescription":
    "Dit vervangt de nieuwe setupdatabase, schrijft herstelde instantiesecrets en start Scryer opnieuw in de herstelde instantie.",
  "setup.restoreCreatedAt": "Gemaakt",
  "setup.restoreSourceVersion": "Bronversie",
  "setup.restoreSourceEngine": "Bronengine",
  "setup.restoreMigrationKey": "Bronmigratiesleutel",
  "setup.restoreTotalRows": "Totaal rijen",

  "setup.personaTitle": "Kwaliteitsvoorkeuren",
  "setup.personaDescription":
    "Kies een kwaliteitsdoel en scorefocus voor elk contenttype.",
  "setup.facetMovies": "Films",
  "setup.facetSeries": "Series",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Kwaliteit",
  "setup.scoringFocus": "Persona",
  "setup.personaBalancedDesc":
    "Verstandige standaardinstellingen voor de meeste setups. Goede kwaliteit zonder remux-releases na te jagen.",
  "setup.personaAudiophileDesc":
    "Maximale getrouwheid. Geeft prioriteit aan BluRay, remux, lossless audio, HDR en grote bestanden.",
  "setup.personaEfficientDesc":
    "Beste kwaliteit per GB. Verkiest x265, WEB-DL en compacte encodes.",
  "setup.personaCompatibleDesc":
    "Speelt op alles. H.264 boven H.265, vermijdt Dolby Vision, brede apparaatondersteuning.",

  "setup.pluginsTitle": "Installeer de providers die je wilt gebruiken",
  "setup.pluginsDescription":
    "Sommige services, zoals qBittorrent, worden als plugins toegevoegd voordat je ze in Scryer kunt configureren.",
  "setup.pluginsBuiltInTitle": "Al inbegrepen",
  "setup.pluginsBuiltInDescription":
    "NZBGet en SABnzbd zijn klaar om te configureren zonder iets extra te installeren.",
  "setup.pluginsAvailableHint":
    "Installeer de officiële plugins die je op deze host wilt gebruiken. Je kunt ze later nog wijzigen in Instellingen.",
  "setup.pluginsNoneFound":
    "Geen plugins gevonden. Vernieuw het register of ga verder met ingebouwde providers.",

  "setup.mediaPathsTitle": "Waar staat je media?",
  "setup.mediaPathsDescription":
    "Stel de rootmappen in waar Scryer je films en series organiseert.",
  "setup.moviesPath": "Filmpad",
  "setup.seriesPath": "Seriepad",
  "setup.animePath": "Animepad",
  "setup.optional": "(optioneel)",
  "setup.browse": "Bladeren",
  "setup.mediaPathNotReachable": "Nog niet bereikbaar",
  "setup.mediaPathsNotReachableWarning":
    "Sommige mediapaden zijn nog niet bereikbaar. Ze zijn opgeslagen en kun je later wijzigen in Instellingen.",
  "setup.mediaPathsVerificationUnavailable":
    "Deze paden konden niet worden geverifieerd. Je kunt doorgaan en ze later wijzigen in Instellingen.",

  "setup.downloadClientTitle": "Downloadclient toevoegen",
  "setup.downloadClientDescription":
    "Scryer stuurt downloads naar je voorkeursclient. Plugins uit de vorige stap verschijnen hier.",

  "setup.indexerTitle": "Indexer toevoegen",
  "setup.indexerDescription":
    "Indexers leveren de releasedatabase die Scryer doorzoekt.",

  "setup.summaryTitle": "Je bent klaar",
  "setup.summaryDescription":
    "Dit heb je geconfigureerd. Je kunt alles later wijzigen in Instellingen.",
  "setup.summaryPersona": "Persona",
  "setup.summaryMediaPaths": "Mediapaden",
  "setup.summaryDownloadClient": "Downloadclient",
  "setup.summaryIndexer": "Indexer",

  "setup.next": "Volgende",
  "setup.back": "Terug",
  "setup.finish": "Setup voltooien",
  "setup.importOnly": "Alleen importeren",
  "setup.importAndScan": "Importeren en scannen",
  "setup.connectionSuccess": "Verbinding geslaagd",
  "setup.connectionFailed": "Verbinding mislukt",
  "setup.saved": "Opgeslagen",
  "setup.required": "Dit veld is verplicht",
  "setup.skip": "Overslaan",
  "setup.skipSetup": "Setup volledig overslaan",
  "setup.skipping": "Overslaan…",

  "setup.findApiKey": "Je API-sleutel vinden",
  "setup.connectAndScan": "Verbinden en scannen",
  "setup.connectError": "Verbinding mislukt",

  "setup.connected": "verbonden",
  "setup.notSupported": "Niet ondersteund",
  "setup.importing": "Importeren…",
  "setup.summaryImportedClients": "Downloadclients geïmporteerd",
  "setup.summaryImportedIndexers": "Indexers geïmporteerd",
  "setup.monitorWarmupTitle": "Import van gemonitorde status voorbereiden",
  "setup.monitorWarmupDescription":
    "Scryer haalt de gemonitorde status op de achtergrond op zodat de laatste importstap sneller gaat.",
  "setup.monitorWarmupQueued": "Wachten op voortgangsdetails…",
  "setup.monitorWarmupLoadingIndexers": "Indexers ontdekken",
  "setup.monitorWarmupLoadingMovies": "Films laden",
  "setup.monitorWarmupLoadingSeries": "Series laden",
  "setup.monitorWarmupLoadingEpisodes": "Afleveringen laden",
  "setup.monitorWarmupBuildingSnapshot": "Snapshot bouwen",
  "setup.monitorWarmupReady": "Klaar",
  "setup.monitorWarmupFailed":
    "Achtergrondvoorbereiding liep op een fout. Scryer probeert het opnieuw wanneer je de import start.",
  "setup.monitorWarmupCanceled":
    "Achtergrondvoorbereiding is geannuleerd. Scryer start het opnieuw als dat nodig is.",
  "setup.importFinalizeFailed":
    "Scryer kon de gemonitorde status voor deze import niet klaarzetten.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr verbergt deze API-sleutel. Voer ze handmatig in om door te gaan met importeren:",

  // ── Multi-instance import wizard ──────────────────────────────────────────
  "setup.stepLibraries": "Bibliotheken",
  "setup.stepQuality": "Kwaliteit",
  "setup.stepSources": "Bronnen",
  "setup.continue": "Doorgaan",
  "setup.finishImport": "Import voltooien",
  "setup.connectMultiTitle": "Verbinden met Sonarr, Radarr en Prowlarr",
  "setup.connectMultiDescription":
    "Voeg de URL en API-sleutel toe voor elke instantie waar Scryer uit moet halen. Verbind er meer dan één van elk — minstens één is vereist.",
  "setup.librariesTitle": "Bibliotheken en mapping",
  "setup.librariesDescription":
    "Maak een bibliotheek voor elke manier waarop je content wilt sorteren en map elke bronroot daarin.",
  "setup.qualityPersonaTitle": "Kwaliteit en persona",
  "setup.qualityPersonaDescription":
    "Kies het kwaliteitsprofiel en de tuningpersona voor elke bibliotheek die je hebt gemapt.",
  "setup.sourcesTitle": "Clients en indexers",
  "setup.sourcesDescription":
    "Kies welke downloadclients en indexers je wilt overnemen.",
  "setup.importReadyTitle": "Klaar om te importeren",
  "setup.importReadyDescription":
    "Controleer alles voordat Scryer het overneemt.",
  // Connect (instances)
  "setup.addInstance": "{{product}} toevoegen",
  "setup.instanceName": "Instantienaam",
  "setup.unnamedInstance": "Naamloze instantie",
  "setup.removeInstance": "Instantie verwijderen",
  "setup.testing": "Testen…",
  "setup.couldntConnect": "Kon niet verbinden",
  "setup.enterUrlAndKey": "Voer URL en API-sleutel in om te verifiëren",
  "setup.apiKeyHelpHint": "Instellingen → Algemeen",
  "setup.secretDraftOtherUserWarning":
    "Een andere gebruiker heeft een opgeslagen importconcept. Als je hier je eigen sleutels invoert, worden hun opgeslagen credentials vervangen.",
  // Libraries / mapping board
  "setup.sourceRoots": "Bronroots",
  "setup.addSourceRoot": "Bronroot toevoegen",
  "setup.chooseFolder": "Map kiezen…",
  "setup.unmappedCountOne": "1 niet gemapt",
  "setup.unmappedCountMany": "{{count}} niet gemapt",
  "setup.allRootsMapped":
    "Alle bronroots gemapt — sleep er een terug hierheen om de toewijzing ongedaan te maken",
  "setup.dragRootIntoLibrary": "Sleep elke root naar een bibliotheek",
  "setup.dropRootsHere": "Roots hier neerzetten",
  "setup.removeSourceRoot": "Bronroot verwijderen",
  "setup.manualRootPathAria": "Handmatig bronrootpad",
  "setup.renameLibraryAria": "{{name}} hernoemen",
  "setup.previewLoading": "Bronroots van je instanties laden…",
  "setup.previewError": "Bronroots konden niet worden geladen.",
  "setup.retry": "Opnieuw proberen",
  "setup.noCompatibleLibrary": "Nog geen compatibele bibliotheek.",
  "setup.createFacetLibrary": "{{facet}}-bibliotheek aanmaken",
  "setup.addLibrary": "Bibliotheek toevoegen",
  "setup.newLibraryFor": "Nieuwe bibliotheek voor…",
  "setup.cancel": "Annuleren",
  "setup.renameLibrary": "Hernoemen",
  "setup.renameInstance": "Hernoemen",
  "setup.deleteLibrary": "Bibliotheek verwijderen",
  "setup.remap": "Remappen",
  "setup.assignToLibrary": "Toewijzen aan bibliotheek",
  "setup.moveToAnotherLibrary": "Verplaatsen naar andere bibliotheek",
  // Assign sheet
  "setup.assignSheetTitle": "Toewijzen aan bibliotheek",
  "setup.moveToUnassigned": "Verplaatsen naar niet-toegewezen",
  "setup.noPathSet": "(geen pad ingesteld)",
  // Remap dialog
  "setup.remapTitle": "Pad opnieuw koppelen",
  "setup.remapExplain":
    "Scryer behoudt het pad dat {{instance}} rapporteert als provenance, zodat de gevolgde status correct opnieuw kan worden toegepast. Als die bestanden op een ander pad op de Scryer-host staan, stel dat hieronder in.",
  "setup.remapAsReported": "Zo gerapporteerd door bron",
  "setup.remapScryerHostPath": "Pad op Scryer-host",
  "setup.remapResetToSource": "Opnieuw koppelen aan bron",
  "setup.remapSave": "Nieuwe koppeling opslaan",
  "setup.mappedPathValidationChecking":
    "Controleren of Scryer elk toegewezen bronpad kan bereiken…",
  "setup.invalidMappedPathTitle":
    "Scryer kan dit gemapte bronpad niet bereiken",
  "setup.invalidMappedPathsTitle":
    "Scryer kan {{count}} toegewezen bronpaden niet bereiken",
  "setup.invalidMappedPathsHelp":
    "Deze roots zijn toegewezen, maar hun paden zijn niet zichtbaar voor Scryer. Koppel elk pad opnieuw aan de equivalente map op de Scryer-host voordat je doorgaat.",
  "setup.remapInvalidRootAria": "{{name}} remappen van {{path}}",
  // Quality & persona
  "setup.library": "Bibliotheek",
  "setup.qualityProfile": "Kwaliteitsprofiel",
  "setup.persona": "Persona",
  "setup.qualityNoLibraries":
    "Map minstens één bronroot naar een bibliotheek om de kwaliteit in te stellen.",
  "setup.persona.balanced.name": "Gebalanceerd",
  "setup.persona.balanced.desc":
    "Degelijke kwaliteit met een redelijke grootte",
  "setup.persona.audiophile.name": "Audiofiel",
  "setup.persona.audiophile.desc": "Maximale getrouwheid, grotere bestanden",
  "setup.persona.efficient.name": "Efficiënt",
  "setup.persona.efficient.desc": "Kleinere encodes, schijfruimte besparen",
  "setup.persona.compatible.name": "Compatibel",
  "setup.persona.compatible.desc":
    "Direct-play vriendelijk, brede ondersteuning",
  // Sources
  "setup.downloadClients": "Downloadclients",
  "setup.indexers": "Indexers",
  "setup.merged": "SAMENGEVOEGD",
  "setup.from": "VAN",
  "setup.passwordRequired": "Wachtwoord is verplicht.",
  "setup.indexerApiKeyHelpLink": "De API-sleutel van je indexer vinden",
  "setup.provenanceSource": "Bron",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Clients en indexers laden…",
  "setup.duplicatesMerged": "Duplicaten samengevoegd over instanties",
  // Summary
  "setup.summaryLibraries": "Bibliotheken",
  "setup.summaryLibrariesDetail": "Over films, series en anime",
  "setup.summaryInstancesConnected": "Instanties verbonden",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Bronroots gemapt",
  "setup.summaryRootsMappedDetail": "Doorgestuurd naar een Scryer-bibliotheek",
  "setup.summaryPathsRemapped": "Paden geremapt",
  "setup.summaryPathsRemappedDetail":
    "Provenance behouden voor gemonitorde status",
  "setup.summaryClientsMerged": "Samengevoegd over instanties",
  "setup.summaryIndexersEnabled": "Ondersteund en ingeschakeld",
  "setup.fetchingMonitoredStatus": "Gemonitorde status ophalen…",
  "setup.fetchingMonitoredStatusDetail":
    "De gemonitorde status van elke titel wordt op de achtergrond van je instanties opgehaald.",
  "setup.monitoredStatusSynced": "Gemonitorde status gesynchroniseerd",
  "setup.monitoredStatusSyncedDetail":
    "De gemonitorde status van elke titel is van je instanties opgehaald.",
  "setup.importGateHint":
    "Import kan niet voltooien tot de synchronisatie van de gemonitorde status klaar is.",
  "setup.importGateDoneHint": "Klaar — je kunt de import nu voltooien.",
  "setup.titlesFetched": "{{fetched}} / {{total}} titels",
  "setup.importWarmupFailedTitle":
    "Synchronisatie van gemonitorde status mislukt",
  "setup.importWarmupFailedDetail":
    "Scryer kon de gemonitorde status niet volledig ophalen van je instanties. Controleer de verbindingen en probeer het opnieuw.",
  "setup.importWarmupRetrying": "Synchronisatie opnieuw starten…",
  "setup.importWarmupSessionExpiredTitle": "Importvoorbereiding verlopen",
  "setup.importWarmupSessionExpired":
    "Je importvoorbereiding is niet meer beschikbaar — Scryer is mogelijk opnieuw gestart, of het heeft te lang stilgestaan. Verbind opnieuw met je instanties om een nieuwe import te starten.",
  "setup.importReconnect": "Opnieuw verbinden",
  "setup.importUnmappedRootsNotice":
    "Sommige gedetecteerde bronmappen hebben nog een bibliotheek nodig. Ga terug naar de stap Bibliotheken om ze te mappen voordat je voltooit.",

  "settings.runSetupWizard": "Setupwizard starten",

  "history.title": "Geschiedenis",
  "history.empty": "De geschiedenis is leeg.",
  "history.loadError": "Geschiedenis kon niet worden geladen.",
  "history.retry": "Opnieuw proberen",
  "history.event": "Gebeurtenis",
  "history.initial": "Initieel",
  "history.upgrade": "Upgrade",
  "history.prospectiveEpisodes": "Toekomstige afleveringen",
  "history.titleColumn": "Titel",
  "history.date": "Datum",
  "history.actor": "Gebruiker",
  "history.allEvents": "Alle gebeurtenissen",
  "history.grabbed": "Opgehaald",
  "history.downloadFailed": "Download mislukt",
  "history.blocklisted": "Op blocklist",
  "history.scanned": "Gescand",
  "history.imported": "Geïmporteerd",
  "history.importFailed": "Import mislukt",
  "history.importSkipped": "Import overgeslagen",
  "history.importRejectedByRule": "Afgewezen door regel",
  "history.downloadCompleted": "Gedownload",
  "history.fileUpgraded": "Bijgewerkt",
  "history.fileRecycled": "Naar de prullenbak",
  "history.fileDeleted": "Verwijderd",
  "history.fileRestored": "Hersteld",
  "history.fileRenamed": "Hernoemd",
  "history.rematched": "Opnieuw gematcht",
  "history.seedingStarted": "Seeden",
  "history.seedingCompleted": "Seeden voltooid",
  "history.subtitleDownloaded": "Ondertitel gedownload",
  "history.subtitleFailed": "Ondertitel mislukt",
  "history.subtitleDeleted": "Ondertitel verwijderd",
  "history.subtitleBlocklisted": "Ondertitel geblokkeerd",
  "history.downloadIgnored": "Genegeerd",
  "history.downloadMissing": "Niet zichtbaar in client",
  "history.actions": "Acties",
  "history.expandDetails": "Gebeurtenisdetails uitklappen",
  "history.collapseDetails": "Gebeurtenisdetails inklappen",
  "history.collectionId": "Collectie-ID",
  "history.episodeCountSingle": "1 aflevering",
  "history.episodeCountMultiple": "{{count}} afleveringen",
  "history.unknownEvent": "Onbekend",
  "history.noMore": "Geen gebeurtenissen meer",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Meer laden",

  // Indexer error diagnostics
  "indexerErrors.title": "Indexer-foutgeschiedenis",
  "indexerErrors.scopedTitle": "{{indexer}} — foutgeschiedenis",
  "indexerErrors.history": "Foutgeschiedenis",
  "indexerErrors.refresh": "Vernieuwen",
  "indexerErrors.retry": "Opnieuw proberen",
  "indexerErrors.loading": "Indexerfouten laden…",
  "indexerErrors.loadingResponse": "Vastgelegde response laden…",
  "indexerErrors.loadMore": "Meer laden",
  "indexerErrors.noMore": "Geen vastgelegde responses meer",
  "indexerErrors.loadError":
    "Indexer-foutgeschiedenis kon niet worden geladen.",
  "indexerErrors.detailLoadError":
    "De vastgelegde response kon niet worden geladen.",
  "indexerErrors.detailMissing":
    "Deze vastgelegde response is niet meer beschikbaar.",
  "indexerErrors.empty":
    "Geen indexerfouten vastgelegd in de laatste 30 dagen.",
  "indexerErrors.retentionNotice":
    "Indexerfouten worden 30 dagen bewaard. HTTP-responses bevatten vastgelegde headers en body; transportfouten bewaren alleen diagnostiek.",
  "indexerErrors.occurred": "Opgetreden",
  "indexerErrors.indexer": "Indexer",
  "indexerErrors.operation": "Operatie",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Classificatie",
  "indexerErrors.message": "Bericht",
  "indexerErrors.contentType": "Contenttype",
  "indexerErrors.providerCode": "Providercode {{code}}",
  "indexerErrors.expand": "Vastgelegde response uitklappen",
  "indexerErrors.collapse": "Vastgelegde response inklappen",
  "indexerErrors.response": "Vastgelegde HTTP-response",
  "indexerErrors.noHttpResponse":
    "Geen HTTP-response ontvangen; deze transportfout heeft alleen diagnostische details.",
  "indexerErrors.headers": "Responseheaders",
  "indexerErrors.noHeaders": "Geen responseheaders vastgelegd.",
  "indexerErrors.body": "Responsebody",
  "indexerErrors.formatted": "Opgemaakt",
  "indexerErrors.raw": "Ruw",
  "indexerErrors.redacted": "[bijgewerkt vóór opslag]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Voorbeeld beperkt tot de eerste 1 MiB van {{size}}. Download de volledige body om alle vastgelegde bytes te inspecteren.",
  "indexerErrors.emptyBody": "De responsebody is leeg.",
  "indexerErrors.binaryBody":
    "Deze {{size}} response is geen geldige UTF-8. Download het om de vastgelegde bytes te inspecteren.",
  "indexerErrors.downloadFullBody": "Volledige body downloaden",

  // ── Convenience Rules ─────────────────────────────────────────────────

  // Recycle Bin
  "settings.autoBackupsTitle": "Automatische backups",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Automatische backups zijn uitgeschakeld",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Automatische backups vereisen nu een opgeslagen backupsleutel. Open Backups om een sleutel in te stellen en ze opnieuw in te schakelen.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Backups openen",
  "settings.autoBackupsTime": "Dagelijkse backuptijd",
  "settings.autoBackupsHour": "Uur",
  "settings.autoBackupsMinute": "Minuut",
  "settings.autoBackupsNextRun": "Volgende automatische backup",
  "settings.autoBackupsKeyLabel": "Automatische backupsleutel",
  "settings.autoBackupsKeyHelpLabel": "Over de automatische backupsleutel",
  "settings.autoBackupsSetKey": "Automatische backupsleutel instellen",
  "settings.autoBackupsKeyAlreadySetHint": "(backupsleutel al ingesteld)",
  "settings.autoBackupsKeyHelp":
    "Laat het veld leeg om de bestaande opgeslagen sleutel te behouden. Voer een nieuwe waarde in van minstens {{count}} niet-witruimtetekens om ze te vervangen.",
  "settings.autoBackupsKeyRequired":
    "Automatische backups vereisen een opgeslagen backupsleutel van minstens {{count}} niet-witruimtetekens.",
  "settings.autoBackupsKeyTooShort":
    "Automatische backupsleutels moeten minstens {{count}} niet-witruimtetekens bevatten.",
  "settings.autoBackupsShowKey": "Automatische backupsleutel tonen",
  "settings.autoBackupsHideKey": "Automatische backupsleutel verbergen",
  "settings.autoBackupsSaved":
    "Instellingen voor automatische backups opgeslagen.",
  "settings.backupLocationTitle": "Backuplocatie",
  "settings.backupLocationCustomPath": "Aangepast backuppad",
  "settings.backupLocationBrowse": "Bladeren",
  "settings.backupLocationEffectivePath": "Actief pad",
  "settings.backupLocationReset": "Standaard gebruiken",
  "settings.backupLocationPickerTitle": "Backupmap selecteren",
  "settings.backupLocationSaved": "Backuplocatie opgeslagen.",
  "settings.backupsEmpty": "Nog geen backups gemaakt.",
  "settings.backupsCreate": "Backup maken",
  "settings.backupsCreateTitle": "Backupbundle maken",
  "settings.backupsCreateDescription":
    "Beveilig deze backup met een wachtwoord. Hetzelfde wachtwoord is vereist bij het herstellen.",
  "settings.backupsConfirmPassword": "Wachtwoord bevestigen",
  "settings.backupsPasswordMismatch": "Wachtwoorden komen niet overeen",
  "settings.backupsQueued": "Backup maken gestart op de achtergrond.",
  "settings.backupsDeletedCount": "{{count}} backup(s) verwijderd.",
  "settings.backupsDeleteFailedCount":
    "{{count}} backup(s) verwijderen mislukt.",
  "settings.backupsCreating": "Maken",
  "settings.backupsReady": "Klaar",
  "settings.backupsInvalid": "Ongeldig",
  "settings.backupsFailed": "Mislukt",
  "settings.backupsEncrypted": "Versleuteld",
  "settings.backupsPlaintext": "Platte tekst",
  "settings.backupsManual": "Handmatig",
  "settings.backupsAutomatic": "Automatisch",
  "settings.backupsDownload": "Downloaden",
  "settings.backupsDelete": "Verwijderen",
  "settings.backupsDeleteConfirm":
    "Deze backupbundle van de server verwijderen? Gedownloade kopieën blijven ongewijzigd.",
  "settings.backupsDeleteSelected": "Geselecteerde verwijderen",
  "settings.backupsDeleteSelectedConfirm":
    "{{count}} geselecteerde backupbundles van de server verwijderen? Gedownloade kopieën blijven ongewijzigd.",
  "settings.backupsSelect": "{{name}} selecteren",
  "settings.backupsSelectAll": "Alle backups selecteren",
  "settings.unsavedBackupChangesTitle": "Niet-opgeslagen backupinstellingen",
  "settings.unsavedBackupChangesConfirm":
    "Je hebt niet-opgeslagen wijzigingen aan backupinstellingen. Verlaten zonder op te slaan?",
  "settings.recycleBin": "Prullenbak",
  "settings.recycleBinEnabled": "Prullenbak inschakelen",
  "settings.recycleBinEnabledHelp":
    "Verwijderde en vervangen mediabestanden gaan naar de prullenbak voordat ze definitief worden verwijderd.",
  "settings.recycleBinEnabledReadonly":
    "De status van de prullenbak wordt beheerd door gebruikers die configuratie kunnen beheren.",
  "settings.recycleBinSection": "Gerecyclede mediabestanden beheren",
  "settings.recycleBinLibraryFilter": "Bibliotheken",
  "settings.recycleBinEmpty": "De prullenbak is leeg.",
  "settings.recycleBinNoManageableLibraries":
    "Geen bibliotheken beschikbaar voor het beheren van prullenbakitems.",
  "settings.recycleBinRestore": "Herstellen",
  "settings.recycleBinDelete": "Verwijderen",
  "settings.recycleBinEmptyAll": "Prullenbak legen",
  "settings.recycleBinEmptyConfirm":
    "{{count}} items in de huidige prullenbakweergave definitief verwijderen? Dit kan niet ongedaan worden gemaakt.",
  "settings.recycleBinReason": "Reden",
  "settings.recycleBinSize": "Grootte",
  "settings.recycleBinRecycled": "Gerecycled",
  "settings.recycleBinScheduledDeletion": "Geplande verwijdering",
  "settings.recycleBinFilterPlaceholder": "Filteren op bestands- of titelnaam",
  "settings.recycleBinFilterAria":
    "Prullenbakbestanden filteren op bestands- of titelnaam",
  "settings.recycleBinSelectedCount": "{{count}} geselecteerd",
  "settings.recycleBinRestoreSelected": "Geselecteerde herstellen",
  "settings.recycleBinDeleteSelected": "Geselecteerde verwijderen",
  "settings.recycleBinClearSelection": "Selectie wissen",
  "settings.recycleBinNoFilterMatches":
    "Geen prullenbakbestanden passen bij dit filter.",
  "settings.recycleBinSelectAllFiltered":
    "Alle gefilterde prullenbakbestanden selecteren",
  "settings.recycleBinSelectTitle": "{{title}} selecteren",
  "settings.recycleBinSelectFile": "{{name}} selecteren",
  "settings.recycleBinUnassociatedFiles": "Niet-gekoppelde bestanden",
  "settings.recycleBinFileCountOne": "{{count}} bestand",
  "settings.recycleBinFileCountOther": "{{count}} bestanden",
  "settings.recycleBinBatchLimit":
    "Selecteer maximaal {{count}} prullenbakbestanden per keer.",
  "settings.recycleBinRestoreQueuedOne":
    "Herstel in wachtrij gezet voor {{count}} prullenbakbestand.",
  "settings.recycleBinRestoreQueuedOther":
    "Herstel in wachtrij gezet voor {{count}} prullenbakbestanden.",
  "settings.recycleBinDeleteQueuedOne":
    "Verwijdering in wachtrij gezet voor {{count}} prullenbakbestand.",
  "settings.recycleBinDeleteQueuedOther":
    "Verwijdering in wachtrij gezet voor {{count}} prullenbakbestanden.",
  "settings.recycleBinRestoreSelectedTitle": "Prullenbakbestanden herstellen",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} bestemming is bezet. Kies of je beide bestanden wilt behouden of het huidige bestand naar de prullenbak wilt verplaatsen voordat je herstelt.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} bestemmingen zijn bezet. Kies of je beide bestanden wilt behouden of het huidige bestand naar de prullenbak wilt verplaatsen voordat je herstelt.",
  "settings.recycleBinRestoreDescriptionOne":
    "{{count}} geselecteerd bestand herstellen naar het oorspronkelijke pad.",
  "settings.recycleBinRestoreDescriptionOther":
    "{{count}} geselecteerde bestanden herstellen naar hun oorspronkelijke paden.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "{{count}} geselecteerd prullenbakbestand definitief verwijderen. Dit kan niet ongedaan worden gemaakt.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "{{count}} geselecteerde prullenbakbestanden definitief verwijderen. Dit kan niet ongedaan worden gemaakt.",
  "settings.recycleBinKeepBothAndRestore": "Beide behouden en herstellen",
  "settings.recycleBinReplaceExistingAndRestore":
    "Bestaande vervangen en herstellen",
  "settings.recycleBinKeepBoth": "Beide behouden",
  "settings.recycleBinKeepBothDescription":
    "Conflicterende bestanden herstellen met een -restored-suffix.",
  "settings.recycleBinReplaceExisting": "Bestaande vervangen",
  "settings.recycleBinReplaceExistingDescription":
    "Verplaats elk huidig bestand naar de prullenbak en herstel daarna het geselecteerde bestand op dezelfde plek.",
  "status.recycleBinSettingsSaved": "Prullenbakinstellingen opgeslagen.",
  "settings.recycleBinPathExistingItems":
    "Als je de map wijzigt, worden items die al in de prullenbak staan naar de nieuwe map verplaatst. Een item dat niet kan worden verplaatst, blijft in de vorige map en wordt hier na het opslaan vermeld.",
  "settings.recycleBinRelocatedOne":
    "{{count}} item uit de prullenbak naar de nieuwe map verplaatst.",
  "settings.recycleBinRelocatedOther":
    "{{count}} items uit de prullenbak naar de nieuwe map verplaatst.",
  "settings.recycleBinRelocationFailedOne":
    "{{count}} item uit de prullenbak kon niet worden verplaatst:",
  "settings.recycleBinRelocationFailedOther":
    "{{count}} items uit de prullenbak konden niet worden verplaatst:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Prullenbakinstellingen opgeslagen, maar sommige items konden niet worden verplaatst.",

  "appUpgrade.title": "Applicatie-upgrade",
  "appUpgrade.subtitle": "Versie- en upgradebeheer",
  "appUpgrade.upgradeNow": "Nu upgraden",
  "appUpgrade.confirmTitle": "Applicatie upgraden?",
  "appUpgrade.confirmDescription": "Upgraden naar {{version}}?",
  "appUpgrade.confirmAction": "Upgrade starten",
  "appUpgrade.restartNotice":
    "Scryer wordt opnieuw gestart tijdens deze upgrade.",
  "appUpgrade.uacNotice": "Windows toont een lokale rechtenverhogingsprompt.",
  "appUpgrade.startFailed": "Upgrade kon niet worden gestart.",
  "appUpgrade.targetChanged":
    "De beschikbare update is gewijzigd. Controleer de update en probeer het opnieuw.",
  "appUpgrade.loading": "Upgradestatus laden…",
  "appUpgrade.currentVersion": "Huidige versie",
  "appUpgrade.availableVersion": "Beschikbare versie",
  "appUpgrade.noUpdate": "Geen update beschikbaar",
  "appUpgrade.installationKind": "Installatietype",
  "appUpgrade.managementOwner": "Upgrademanager",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Operator",
  "appUpgrade.eligibility": "Upgradegeschiktheid",
  "appUpgrade.eligibility.eligible": "Deze installatie kan in de app upgraden.",
  "appUpgrade.eligibility.managed_by_docker":
    "Deze installatie wordt beheerd door Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Deze installatie wordt beheerd door Homebrew.",
  "appUpgrade.eligibility.managed_by_winget":
    "Deze installatie wordt beheerd door winget.",
  "appUpgrade.eligibility.windows_supervised":
    "Deze Windows-installatie wordt extern beheerd.",
  "appUpgrade.eligibility.disabled_by_operator":
    "In-app upgrades zijn uitgeschakeld door de operator.",
  "appUpgrade.eligibility.unsupported_layout":
    "Deze installatielayout wordt niet ondersteund.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "De installatiemap is niet beschrijfbaar.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS voert Scryer uit vanaf een tijdelijke kopie. Verplaats Scryer naar de map Programma's en open het daarvandaan.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer draait vanaf een alleen-lezen volume. Sleep Scryer naar de map Programma's en open het daarvandaan.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Deze app is niet gestart door de Scryer-app en kan daarom niet opnieuw starten na een update.",
  "appUpgrade.eligibility.unknown": "Upgradegeschiktheid is niet beschikbaar.",
  "appUpgrade.rebootRequired":
    "Start Windows opnieuw om deze upgrade te voltooien.",
  "appUpgrade.activeRun": "Upgrade bezig",
  "appUpgrade.latestRun": "Laatste upgrade",
  "appUpgrade.runStatusLabel": "Status: {{status}}",
  "appUpgrade.runStatus.queued": "In wachtrij",
  "appUpgrade.runStatus.discovering": "Voorbereiden",
  "appUpgrade.runStatus.running": "Actief",
  "appUpgrade.runStatus.completed": "Voltooid",
  "appUpgrade.runStatus.warning": "Voltooid met waarschuwingen",
  "appUpgrade.runStatus.failed": "Mislukt",
  "appUpgrade.phase.checking": "Controleren",
  "appUpgrade.phase.downloading": "Downloaden",
  "appUpgrade.phase.verifying": "Verifiëren",
  "appUpgrade.phase.staging": "Stagen",
  "appUpgrade.phase.applying": "Toepassen",
  "appUpgrade.phase.awaiting_elevation": "Wachten op rechtenverhoging",
  "appUpgrade.phase.restarting": "Opnieuw starten",
  "appUpgrade.phase.reboot_required": "Herstart vereist",
  "appUpgrade.phase.unknown": "Bezig",
  "appUpgrade.downloadProgress": "{{downloaded}} van {{total}} gedownload",
  "appUpgrade.downloadedBytes": "{{downloaded}} gedownload",
  "appUpgrade.operatorGuidance": "Door operator beheerde upgrade",
  "appUpgrade.guidance.winget":
    "Voer dit commando uit in een terminal met verhoogde rechten.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Haal de nieuwe image op en maak de container opnieuw aan met je configuratie.",
  "appUpgrade.guidance.homebrew": "Voer dit commando uit in een terminal.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "In-app upgrades zijn uitgeschakeld via een omgevingsinstelling.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Gebruik de upgrademethode die de operator van deze installatie heeft voorzien.",
  "appUpgrade.installationKind.portable": "Portable",
  "appUpgrade.installationKind.directMsi": "Direct MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS-app",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows-beheerd",
  "appUpgrade.installationKind.disabled": "Uitgeschakeld",
  "appUpgrade.installationKind.unsupported": "Niet ondersteund",
  "appUpgrade.success": "Geüpgraded naar {{version}}",
  "appUpgrade.failed": "Upgrade mislukt.",
  "settings.refLifecycleSeasonId": "ID van het seizoen waarover wordt beslist.",
  "settings.refLifecycleEpisodeId":
    "ID van de aflevering waarover wordt beslist.",
  "settings.refLifecycleStorageRootId": "ID van de ingestelde hoofdmap.",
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
    "Afgeleid van de tracknaam omdat de track geen taalveld heeft.",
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
  "nav.lists": "Lijsten",
  "lists.commandDescription":
    "Volg openbare lijsten en hitlijsten en voeg hun titels automatisch toe.",
  "lists.tab.public": "Openbare lijsten",
  "lists.tab.exclusions": "Uitsluitingen",
  "lists.exclusions.commandDescription":
    "Titels die geen enkele lijst mag toevoegen.",
  "lists.action.retry": "Opnieuw proberen",
  "lists.action.syncAll": "Alles synchroniseren",
  "lists.action.syncNow": "Nu synchroniseren",
  "lists.action.unfollow": "Ontvolgen",
  "lists.url.label": "Een lijst volgen via URL",
  "lists.url.placeholder": "Plak de URL van een lijst of hitlijst",
  "lists.url.submit": "Lijst controleren",
  "lists.url.help":
    "Plak het adres van een lijst van een ondersteunde aanbieder.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Scryer kan dit adres niet volgen. Bekijk de aanbiederscatalogus hieronder voor ondersteunde lijsten.",
  "lists.followed.heading": "Gevolgde lijsten",
  "lists.followed.empty": "Er worden nog geen openbare lijsten gevolgd.",
  "lists.followed.emptyManager":
    "Nog geen openbare lijsten. Plak hierboven een URL of kies er een uit de catalogus hieronder.",
  "lists.table.list": "Lijst",
  "lists.table.coverage": "Dekking",
  "lists.table.mode": "Modus",
  "lists.table.lastSync": "Laatste synchronisatie",
  "lists.table.neverSynced": "Nog niet gesynchroniseerd",
  "lists.catalog.heading": "Lijsten bekijken",
  "lists.catalog.providers": "Lijstaanbieders",
  "lists.catalog.empty": "Er zijn geen lijstaanbieders geïnstalleerd.",
  "lists.catalog.follow": "Volgen",
  "lists.catalog.every": "Synchroniseert elke {{interval}}",
  "lists.catalog.auth.memberAccount": "Ledenaccount",
  "lists.catalog.auth.serverKey": "API-sleutel van server",
  "lists.interval.minutes": "{{count}} min",
  "lists.interval.hours": "{{count}} u",
  "lists.interval.days": "{{count}} d",
  "lists.kind.movie": "Films",
  "lists.kind.series": "Series",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Toevoegen",
  "lists.mode.hold": "Vasthouden voor goedkeuring",
  "lists.mode.request": "Aanvragen",
  "lists.mode.discover": "Alleen tonen in Ontdekken",
  "lists.modeHelp.add":
    "Voegt nieuwe titels toe met de bewaking die per soort is gekozen. Bewaakte titels worden gezocht, onbewaakte niet.",
  "lists.modeHelp.hold":
    "Maakt voor elke nieuwe titel een openstaande aanvraag die iemand kan goedkeuren.",
  "lists.modeHelp.request": "Vraagt nieuwe titels aan voor een lid.",
  "lists.modeHelp.discover":
    "Legt de titels van de lijst vast zonder iets toe te voegen.",
  "lists.mode.discoverUnavailable":
    "Beschikbaar zodra lijsten in Ontdekken verschijnen.",
  "lists.onLeave.keep": "Titel behouden",
  "lists.onLeave.log": "Vastleggen",
  "lists.onLeave.unmonitor": "Titel niet meer bewaken",
  "lists.onLeave.tag": "Titel taggen",
  "lists.syncState.ok": "Gesynchroniseerd",
  "lists.syncState.new": "Nog niet gesynchroniseerd",
  "lists.syncState.fail": "Synchronisatie mislukt",
  "lists.syncState.off": "Gepauzeerd",
  "lists.membershipState.inLibrary": "In bibliotheek",
  "lists.membershipState.added": "Toegevoegd",
  "lists.membershipState.requested": "Aangevraagd",
  "lists.membershipState.held": "Wacht op goedkeuring",
  "lists.membershipState.rejected": "Afgewezen",
  "lists.membershipState.filtered": "Gefilterd",
  "lists.membershipState.excluded": "Uitgesloten",
  "lists.membershipState.unresolved": "Geen overeenkomst",
  "lists.membershipState.blockedPermission": "Niet toegestaan",
  "lists.membershipState.discover": "Alleen Ontdekken",
  "lists.membershipState.pending": "Wachtend",
  "lists.runOutcome.succeeded": "Geslaagd",
  "lists.runOutcome.failed": "Mislukt",
  "lists.runOutcome.skipped": "Overgeslagen",
  "lists.counts.inLibrary": "In bibliotheek",
  "lists.counts.added": "Toegevoegd",
  "lists.counts.requested": "Aangevraagd",
  "lists.counts.held": "Vastgehouden",
  "lists.counts.filtered": "Gefilterd",
  "lists.counts.excluded": "Uitgesloten",
  "lists.counts.unresolved": "Geen overeenkomst",
  "lists.counts.empty": "Nog niets gesynchroniseerd",
  "lists.follow.title": "Lijst volgen",
  "lists.follow.editTitle": "Lijst bewerken",
  "lists.follow.submit": "Lijst volgen",
  "lists.follow.sourceHeading": "Lijstgegevens",
  "lists.follow.order": "Volgorde van de lijst",
  "lists.follow.orderHint":
    "Titels worden in deze volgorde uit de lijst gelezen.",
  "lists.follow.orderUnset": "Standaardvolgorde",
  "lists.follow.order.rank": "Eigen rangschikking van de lijst",
  "lists.follow.order.added": "Datum toegevoegd",
  "lists.follow.order.released": "Releasedatum",
  "lists.follow.name": "Naam",
  "lists.follow.kinds": "Opnemen",
  "lists.follow.modeHeading": "Als er een nieuwe titel verschijnt",
  "lists.follow.routesHeading": "Waar titels terechtkomen",
  "lists.follow.filtersHeading": "Filters",
  "lists.follow.syncHeading": "Synchronisatie",
  "lists.follow.maxPerSync": "Maximaal aantal titels per synchronisatie",
  "lists.follow.maxPerSyncPlaceholder": "Geen limiet",
  "lists.follow.onLeave": "Als een titel de lijst verlaat",
  "lists.follow.problem.name": "Geef de lijst een naam.",
  "lists.follow.problem.kinds": "Neem minstens één soort titel op.",
  "lists.follow.problem.mode": "Kies wat er met nieuwe titels gebeurt.",
  "lists.follow.problem.route":
    "Kies een bibliotheek voor elke opgenomen soort.",
  "lists.follow.problem.maxPerSync": "De limiet moet minstens 1 zijn.",
  "lists.follow.problem.params": "Vul de verplichte lijstgegevens in.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary": "Je beheert geen bibliotheek voor dit soort titel.",
  "lists.filter.rating": "Minimale beoordeling",
  "lists.filter.ratingScale": "Bron van beoordeling",
  "lists.filter.ratingPlaceholder": "Alle",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Jaar van uitgave",
  "lists.filter.yearFrom": "Van",
  "lists.filter.yearTo": "Tot",
  "lists.filter.excludeGenres": "Genres overslaan",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "Oorspronkelijke talen",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Alleen uitgebrachte titels",
  "lists.filter.releasedOnlyHelp":
    "Slaat titels over die nog niet zijn uitgebracht. Ze worden bij elke synchronisatie opnieuw gecontroleerd.",
  "lists.preview.heading": "Voorbeeld",
  "lists.preview.nextSyncHeading": "De volgende synchronisatie zou toevoegen",
  "lists.preview.run": "Voorbeeld",
  "lists.preview.failed": "Kan geen voorbeeld van deze lijst tonen.",
  "lists.preview.total": "Op lijst",
  "lists.preview.inLibrary": "In bibliotheek",
  "lists.preview.wouldAdd": "Zou toevoegen",
  "lists.preview.filtered": "Gefilterd",
  "lists.preview.excluded": "Uitgesloten",
  "lists.preview.unresolved": "Geen overeenkomst",
  "lists.preview.unresolvedHelp":
    "{{count}} titels konden nog niet worden gekoppeld. Ze worden bij elke synchronisatie opnieuw geprobeerd.",
  "lists.preview.wouldAddHeading":
    "Titels die de volgende synchronisatie zou toevoegen",
  "lists.preview.nothingToAdd": "Er is nu niets nieuws om toe te voegen.",
  "lists.detail.coverage": "Dekking",
  "lists.detail.settings": "Instellingen",
  "lists.detail.interval": "Schema",
  "lists.detail.nextSync": "Volgende synchronisatie",
  "lists.detail.noCap": "Geen limiet",
  "lists.detail.openAtProvider": "Openen bij de aanbieder",
  "lists.detail.pausedUntil":
    "De aanbieder vroeg Scryer het rustiger aan te doen. Synchronisatie gaat verder na {{time}}.",
  "lists.detail.titles": "Titels ({{count}})",
  "lists.detail.title": "Titel",
  "lists.detail.state": "Status",
  "lists.detail.noTitles": "Nog geen titels vastgelegd.",
  "lists.detail.sourceRank": "Bronrang",
  "lists.detail.pageRange": "Items {{from}}–{{to}} van {{total}}",
  "lists.detail.previousPage": "Vorige",
  "lists.detail.nextPage": "Volgende",
  "lists.detail.history": "Synchronisatiegeschiedenis",
  "lists.detail.noRuns": "Nog geen synchronisaties.",
  "lists.detail.runCounts":
    "{{total}} op lijst · {{added}} toegevoegd · {{held}} vastgehouden",
  "lists.unfollow.title": "{{name}} ontvolgen?",
  "lists.unfollow.description":
    "Scryer stopt met het synchroniseren van deze lijst. Titels blijven in je bibliotheek en openstaande aanvragen blijven in Aanvragen.",
  "lists.status.followed": "Je volgt nu {{name}}.",
  "lists.status.updated": "{{name}} opgeslagen.",
  "lists.status.unfollowed": "Je volgt {{name}} niet meer.",
  "lists.status.syncQueued": "{{name}} wordt gesynchroniseerd.",
  "lists.status.syncAllQueued": "Alle lijsten worden gesynchroniseerd.",
  "lists.exclusions.addHeading": "Een titel uitsluiten",
  "lists.exclusions.titleLabel": "Titel",
  "lists.exclusions.yearLabel": "Jaar",
  "lists.exclusions.kindLabel": "Soort",
  "lists.exclusions.idsLabel": "Externe ID's",
  "lists.exclusions.idsHelp": "Scheiden met komma's, als bron:id.",
  "lists.exclusions.scopeLabel": "Geldt voor",
  "lists.exclusions.scopeAll": "Alle lijsten",
  "lists.exclusions.scopeList": "Alleen {{name}}",
  "lists.exclusions.add": "Uitsluiten",
  "lists.exclusions.added": "{{name}} is uitgesloten van lijsten.",
  "lists.exclusions.removed":
    "{{name}} kan weer door lijsten worden toegevoegd.",
  "lists.exclusions.empty": "Er zijn geen titels uitgesloten.",
  "lists.exclusions.created": "Toegevoegd",
  "lists.exclusions.remove": "Uitsluiting voor {{name}} verwijderen",
  "lists.exclusions.removeTitle": "Uitsluiting voor {{name}} verwijderen?",
  "lists.exclusions.removeDescription":
    "Lijsten kunnen deze titel bij hun volgende synchronisatie weer toevoegen.",
  "lists.exclusions.deleteCheckbox": "Ook uitsluiten van lijsten",
  "lists.exclusions.deleteNoIds":
    "{{name}} is verwijderd, maar heeft geen externe ID's om van lijsten uit te sluiten.",
  "lists.exclusions.deleteFailed":
    "{{name}} is verwijderd, maar uitsluiten van lijsten is mislukt. Voeg de uitsluiting toe op de pagina Lijsten.",
  "lists.policy.heading": "Lijstbeleid voor leden",
  "lists.policy.help":
    "Bepaalt hoe persoonlijke lijsten van leden aanvragen worden.",
  "lists.policy.empty": "Geen leden om te tonen.",
  "lists.policy.member": "Lid",
  "lists.policy.requests30d": "Lijstaanvragen (30 dagen)",
  "lists.policy.policy": "Beleid",
  "lists.policy.policyFor": "Lijstbeleid voor {{name}}",
  "lists.policy.value.auto": "Automatisch goedkeuren",
  "lists.policy.value.approval": "Goedkeuring nodig",
  "lists.policy.value.none": "Lijsten niet toegestaan",
  "settings.refLifecycleFactsListsAddedByList":
    "Of een lijst, en niet een persoon, het onderwerp aan de bibliotheek heeft toegevoegd",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Of een ingeschakelde lijst, openbaar of persoonlijk, het onderwerp nog bevat",
  "settings.refLifecycleFactsListsNames":
    "Namen van de ingeschakelde openbare lijsten die het onderwerp nog bevatten",
  "settings.refLifecycleFactsListsLeftAll":
    "Of elke lijst die het onderwerp ooit bevatte het heeft laten vallen",
  "settings.refLifecycleFactsListsLeftAt":
    "Wanneer de laatste lijst het onderwerp liet vallen",
  "settings.refLifecycleFactsListsLastListName":
    "De openbare lijst die het onderwerp het laatst verliet",
  "settings.refLifecycleFactsListsAddedByListValue":
    "Waar wanneer een lijstsynchronisatie de titel heeft aangemaakt; onbekend met reden list_store_unreadable als de lijstopslag niet leesbaar was",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "Waar zolang ten minste één ingeschakelde lijst het onderwerp bevat",
  "settings.refLifecycleFactsListsNamesValue":
    "Alleen namen van openbare lijsten, gesorteerd; de persoonlijke lijst van een lid wordt nooit genoemd",
  "settings.refLifecycleFactsListsLeftAllValue":
    "Waar zodra elke lijst die het onderwerp bevatte het heeft laten vallen; onwaar zolang een lijst het nog bevat of als het nooit op een lijst stond",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339-tijdstempel; ontbreekt met reden not_left_every_list zolang een lijst het onderwerp nog bevat",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Naam van die openbare lijst; ontbreekt met reden no_public_list_left als het onderwerp nooit een openbare lijst verliet",
  "settings.refLifecycleWatcherUserId": "ID van de Scryer-gebruiker.",
  "settings.refLifecycleWatchProgressUserId": "ID van de Scryer-gebruiker.",
  "lists.providerSettings.heading": "Providerinstellingen",
  "lists.providerSettings.copy":
    "Gedeeld door alle lijsten van deze provider op deze server.",
  "lists.providerSettings.required": "Verplicht",
  "lists.providerSettings.secretStored": "Opgeslagen",
  "lists.providerSettings.secretEmpty": "Niet ingesteld",
  "lists.providerSettings.secretPlaceholder":
    "Laat leeg om de opgeslagen waarde te behouden",
  "lists.providerSettings.clearSecret": "Wissen",
  "lists.providerSettings.keepSecret": "Behouden",
  "lists.providerSettings.save": "Instellingen opslaan",
  "lists.providerSettings.saved": "Providerinstellingen opgeslagen.",
  "title.listProvenance.added": "Toegevoegd door lijst {{name}}",
  "title.listProvenance.left": "Van de lijst {{name}} verdwenen",
  "grabDialog.error.additionalScope":
    "{{name}} omvat meer dan één aflevering en kan daarom niet als extra bestand in de wachtrij worden gezet. Dat kan alleen met een film of één aflevering.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Dat pad overlapt met de aangepaste prullenbak: het mag de prullenbak niet bevatten en er ook niet in liggen.",
  "lists.tab.personal": "Persoonlijk",
  "lists.accounts.heading": "Je accounts",
  "lists.accounts.copy":
    "Verbind een account om je privélijsten en kijklijsten te volgen. Alleen jij kunt je accounts en persoonlijke lijsten zien.",
  "lists.accounts.connect": "Verbinden",
  "lists.accounts.connected": "Verbonden",
  "lists.accounts.reconnect": "Opnieuw verbinden",
  "lists.accounts.waiting":
    "Voltooi de toestemming in het venster van de aanbieder. Goedkeuring wordt automatisch gecontroleerd.",
  "lists.accounts.linkFailed":
    "Het account kon niet worden verbonden. Start de verbinding opnieuw.",
  "lists.accounts.pollRetrying":
    "De goedkeuring kon nu niet worden gecontroleerd. Er wordt opnieuw geprobeerd tot de sessie verloopt.",
  "lists.accounts.originNotAllowed":
    "Accounts verbinden is niet beschikbaar via dit adres. Als Scryer bereikt wordt via een gepubliceerde containerpoort, een reverse proxy of een hostnaam, vraag dan een beheerder de openbare URL van Scryer in te stellen; open Scryer anders via localhost of het adres waarop het luistert.",
  "lists.accounts.linkExpired":
    "Deze sessie is verlopen. Start een nieuwe verbinding vanuit Lijsten.",
  "lists.accounts.popupBlocked":
    "Sta pop-ups toe om dit account goed te keuren en verbind opnieuw.",
  "lists.accounts.finishing": "Accountverbinding voltooien…",
  "lists.accounts.linked": "Account verbonden.",
  "lists.accounts.returnToLists": "Terug naar je persoonlijke lijsten",
  "lists.accounts.unlink": "Account ontkoppelen",
  "lists.accounts.confirmUnlink": "Ontkoppelen bevestigen",
  "lists.accounts.unlinkHelp":
    "Ontkoppelen verwijdert abonnementen van dit account. Je bibliotheekbestanden blijven behouden.",
  "lists.accounts.unlinked": "Account ontkoppeld.",
  "lists.providerApps.heading": "Aangepaste OAuth",
  "lists.providerApps.copy":
    "De projectapps werken zonder registratie. Je kunt je eigen Trakt-, AniList- of MyAnimeList-app registreren om deze instantie rechtstreeks te verbinden.",
  "lists.providerApps.simklDefault": "Simkl gebruikt de projectapp.",
  "lists.providerApps.useOwn": "Eigen app gebruiken",
  "lists.providerApps.clientId": "Client-ID",
  "lists.providerApps.clientSecret": "Clientgeheim",
  "lists.providerApps.traktSecretHint":
    "Optioneel voor Trakt. Trakt meldt leden aan met PKCE; alleen oudere Trakt-apps hebben een geheim nodig.",
  "lists.providerApps.redirectUri": "Omleidings-URI",
  "lists.providerApps.redirectHelp":
    "Registreer de URL /lists/oauth/callback van deze instantie bij de aanbieder. Laat het geheim leeg om de opgeslagen waarde te behouden.",
  "episodeAssign.action": "Opnieuw toewijzen",
  "episodeAssign.dialogTitle": "Toewijzen aan aflevering",
  "episodeAssign.dialogDescription":
    "Kies de aflevering waar {{name}} bij hoort. Scryer hernoemt het bestand voor die aflevering en verplaatst het naar zijn plek.",
  "episodeAssign.pendingDescription":
    "Scryer kon niet bepalen welke aflevering {{name}} is. Kies de aflevering en Scryer importeert het daar.",
  "episodeAssign.unnamed": "dit bestand",
  "episodeAssign.targetLabel": "Aflevering",
  "episodeAssign.loadingEpisodes": "Afleveringen laden…",
  "episodeAssign.loadFailed": "Afleveringen konden niet worden geladen.",
  "episodeAssign.unchanged":
    "Het bestand is al aan deze aflevering toegewezen.",
  "episodeAssign.apply": "Toewijzen en hernoemen",
  "episodeAssign.originalReleaseName": "Oorspronkelijke releasenaam",
  "episodeAssign.applying": "Toewijzen…",
  "episodeAssign.replaceTitle": "Deze aflevering heeft al een bestand",
  "episodeAssign.replaceDescription":
    "Door dit bestand toe te wijzen wordt het het primaire bestand van de aflevering. Het huidige bestand blijft als extra bestand op de schijf staan.",
  "episodeAssign.replaceApply": "Vervangen en toewijzen",
  "episodeAssign.success": "Bestand toegewezen en hernoemd.",
  "episodeAssign.failed": "Het bestand kon niet worden toegewezen.",
  "episodeAssign.seasonGroup": "Seizoen {{season}}",
  "episodeAssign.filterPlaceholder": "Afleveringen filteren…",
  "episodeAssign.filterLabel": "Afleveringen filteren",
  "episodeAssign.listLabel": "Afleveringen",
  "episodeAssign.noMatches": "Geen overeenkomende afleveringen.",
  "episodeAssign.selectPlaceholder": "Kies een aflevering…",
  "episodeAssign.refusal.noEpisodes": "Kies minstens één aflevering.",
  "episodeAssign.refusal.outsideTitle":
    "Die aflevering hoort bij een andere titel.",
  "episodeAssign.refusal.primaryConflict":
    "Deze aflevering heeft al een primair bestand.",
  "episodeAssign.refusal.notEpisodic":
    "Alleen serie- en animebestanden kunnen aan afleveringen worden toegewezen.",
  "episodeAssign.refusal.unsupportedFile":
    "Dit bestand kan niet tussen afleveringen worden verplaatst. Bestanden van seriefilms en schijfkopieën blijven op hun plek.",
  "episodeAssign.refusal.destinationOccupied":
    "Een ander bestand heeft al de naam die deze aflevering oplevert. Verplaats of verwijder het en probeer het opnieuw.",
  "episodeAssign.refusal.renameRefused":
    "Scryer kon het bestand voor deze aflevering geen naam geven. Controleer de bibliotheekmap en het naamgevingssjabloon van de titel.",
  "episodeAssign.refusal.renameFailed":
    "Het verplaatsen van het bestand naar de nieuwe naam is mislukt. Het bestand en de afleveringen zijn ongewijzigd gebleven.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Afleveringsnummering is dubbelzinnig",
  "settings.lifecycleExecutionReason.playbackHold":
    "Aangehouden: deze titel wordt afgespeeld op een mediaserver.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "Aangehouden: een mediaserver kon niet worden gevraagd of er iets wordt afgespeeld.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "Aangehouden: de mediaserver toont een weergave die nieuwer is dan de opgeslagen kijkgeschiedenis.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "Aangehouden: de geschiedenis van de mediaserver toont een weergave door een account dat de kijkgeschiedenis niet meetelt.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "Aangehouden: de mediaserver kon de kijkgeschiedenis niet bevestigen voordat er werd gehandeld.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "Aangehouden: een verbonden mediaserver heeft geen overeenkomend item, dus de kijkgeschiedenis kon niet worden gecontroleerd voordat er werd gehandeld.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Of iemand met een account op een verbonden mediaserver het heeft afgespeeld, gekoppeld aan Scryer of niet; noemt niemand",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Wanneer iemand met een account op een verbonden mediaserver het voor het laatst heeft afgespeeld",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True wanneer een willekeurig account op een ingeschakelde mediaserver het heeft afgespeeld, ongeacht of het account aan een Scryer-gebruiker is gekoppeld; bij seizoenen en series telt elke uitgezonden aflevering. Onbekend met reden audience_not_read totdat een synchronisatie in de afgelopen 48 uur elk account op elke ingeschakelde verbinding heeft gelezen, en met de gebruikelijke redenen wanneer kijkfeiten onbekend zijn.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "RFC3339-tijdstempel van de meest recente weergave door een willekeurig account; afwezig met reden never_watched wanneer niemand het heeft afgespeeld, en onbekend met reden play_time_missing (episode_play_time_missing bij seizoenen en series) wanneer een weergave geen vastgelegde tijd heeft, of audience_not_read wanneer niet alle accounts zijn gelezen",
  "settings.lifecyclePreviewFacts": "Feiten die de regel las",
  "uiText.mON": "Monitor",
  "setup.sourceImportProgress": "Bronnen importeren",
  "setup.sourceImportInvalidRequest":
    "Een geselecteerde bron is niet beschikbaar. Vernieuw de bronnendetectie en selecteer de bron opnieuw.",
  "setup.sourceImportSelectionChanged":
    "Verzonden bronselecties liggen vast. Probeer mislukte bronnen opnieuw vanuit Samenvatting.",
  "setup.sourceImportNotOwned":
    "Deze bronimport is niet beschikbaar voor je account.",
  "setup.sourceImportQueueFull":
    "De capaciteit voor bronimports is vol. Probeer het opnieuw zodra een andere import klaar is.",
  "setup.sourceImportActive": "Deze bronimport loopt nog.",
  "setup.sourceImportNotRetryable":
    "Alleen mislukte of onderbroken bronnen kunnen opnieuw worden geprobeerd of overgeslagen.",
  "setup.sourceImportUnresolved":
    "Probeer onopgeloste bronnen opnieuw of sla ze expliciet over voordat je de installatie voltooit.",
  "setup.sourceImportCredentialRequired":
    "Voer de inloggegevens van de bron in voordat je doorgaat.",
  "setup.sourceImportConfigConflict":
    "De gereserveerde configuratie is gewijzigd. Controleer de bron voordat je het opnieuw probeert.",
  "setup.sourceImportSourceNotReady":
    "Wacht tot de bronnendetectie klaar is voordat je doorgaat.",
  "setup.sourceImportResume": "Opnieuw verbinden met voortgang",
  "setup.sourceImportLoading": "Voortgang van bronimport laden",
  "setup.sourceImportCredential": "Gecorrigeerde inloggegevens voor {{name}}",
  "setup.sourceImportRetry": "Mislukte bronnen opnieuw proberen",
  "setup.sourceImportSkip": "Deze bron overslaan",
  "setup.sourceImportItemFailed":
    "Controleer de verbinding en inloggegevens en probeer het daarna opnieuw of sla over.",
  "setup.sourceImportState.queued": "In wachtrij",
  "setup.sourceImportState.installing": "Provider installeren",
  "setup.sourceImportState.checking": "Verbinding controleren",
  "setup.sourceImportState.saving": "Configuratie opslaan",
  "setup.sourceImportState.succeeded": "Geïmporteerd",
  "setup.sourceImportState.failed": "Mislukt",
  "setup.sourceImportState.interrupted": "Onderbroken",
  "setup.sourceImportState.skipped": "Overgeslagen",
  "qualityProfile.decisionOrder": "Beslisvolgorde",
  "qualityProfile.decisionOrderInfo":
    "Als twee releases allebei aan dit profiel voldoen, loopt Scryer deze stappen van boven af na. De eerste stap die ze onderscheidt, beslist. Score beslist altijd als laatste.",
  "qualityProfile.decisionGateQualityTier": "Kwaliteitsniveau",
  "qualityProfile.decisionGateQualityTierDescription":
    "De release in het niveau dat hoger staat in de kwaliteitsvoorkeur van dit profiel wint.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "Binnen hetzelfde niveau en dezelfde releasegroep wint een nieuwere PROPER of REPACK.",
  "qualityProfile.decisionGatePreferredLanguage": "Voorkeurstaal",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "De release waarvan de audio hoger staat in de voorkeursaudiotalen van de bibliotheek wint.",
  "qualityProfile.decisionGateOptionalLanguages": "Optionele talen",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "De release met meer optionele audiotalen van de bibliotheek wint.",
  "qualityProfile.decisionGateUnknown": "Onbekende stap ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Deze versie van de webapp kent deze stap niet. Hij blijft op zijn plaats.",
  "qualityProfile.decisionGateScore": "Score",
  "qualityProfile.decisionGateScoreDescription":
    "De hoogste score wint. Score is altijd de laatste stap.",
  "qualityProfile.decisionScoreLocked": "Altijd laatst",
  "qualityProfile.decisionStepRemove":
    "{{value}} uit de beslisvolgorde verwijderen",
  "qualityProfile.decisionStepAdd": "{{value}} aan de beslisvolgorde toevoegen",
  "qualityProfile.decisionAvailableSteps": "Ongebruikte stappen",
  "qualityProfile.decisionAllStepsInUse": "Alle stappen zijn in gebruik.",
  "qualityProfile.decisionWarningTierAbsent":
    "Zonder de stap kwaliteitsniveau kan een release van een lager niveau een bestand van een hoger niveau vervangen, en geldt het cutoff-niveau niet. Alleen de cutoff-score stopt het zoeken naar upgrades; zonder cutoff-score is het profiel tevreden zodra er een bestand is.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Een taalstap staat vóór het kwaliteitsniveau, dus een release van een lager niveau in een voorkeurstaal kan een bestand van een hoger niveau vervangen.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Zonder de stap PROPER/REPACK krijgen PROPER- en REPACK-releases geen automatische voorkeur. Scoreregels kunnen ze nog steeds belonen.",
  "qualityProfile.decisionNoteLanguageGates":
    "Taalstappen hebben alleen effect als de bibliotheek voorkeurs- of optionele audiotalen heeft ingesteld.",
  "qualityProfile.cutoffTierNotApplicable":
    "Niet van toepassing zonder de stap kwaliteitsniveau in de beslisvolgorde.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Elke stap mag maar één keer voorkomen in de beslisvolgorde van een kwaliteitsprofiel.",
  "qualityProfile.qualityPreferenceHelp":
    "Hoogste voorkeur eerst. Releases worden bij de stap kwaliteitsniveau van de beslisvolgorde op deze volgorde vergeleken. Nieuwe niveaus worden met de laagste voorkeur toegevoegd.",
  "qualityProfile.decidedBy": "Beslist door: {{step}}",
  "qualityProfile.cutoffScore": "Cutoff-score",
  "qualityProfile.cutoffScoreInfo":
    "Zodra het bestand op schijf deze score haalt, zoekt het profiel niet meer naar upgrades. Laat leeg voor geen cutoff-score.",
  "qualityProfile.cutoffScorePlaceholder": "Geen cutoff-score",
  "qualityProfile.decisionStepDrag": "Sleep om {{value}} te verplaatsen",
  "qualityProfile.decisionStepMoveUp": "{{value}} omhoog verplaatsen",
  "qualityProfile.decisionStepMoveDown": "{{value}} omlaag verplaatsen",
  "settings.proxyReachThrough": "Bereiken via",
  "settings.proxyReachThroughHelp":
    "Scryer stuurt zijn verzoeken naar deze solver via de gekozen transportproxy of tunnel. Direct bereikt de solver vanuit het eigen netwerk van Scryer.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "Een challenge-solver kan niet via een andere challenge-solver worden bereikt.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "Een challenge-solver kan niet via zichzelf worden bereikt.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "De proxy of tunnel om de solver via te bereiken is niet gevonden.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "De proxy of tunnel om de solver via te bereiken is uitgeschakeld.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Alleen een challenge-solver kan via een andere proxy worden bereikt.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Een of meer challenge-solvers worden via deze proxy bereikt. Wijzig die eerst.",
  "tours.onboarding.welcome.title": "Welkom bij Scryer",
  "tours.onboarding.welcome.body":
    "Scryer zoekt, downloadt en ordent je films, series en anime. Hier volgt een korte rondleiding; je kunt die altijd overslaan.",
  "tours.onboarding.search.title": "Alles doorzoeken",
  "tours.onboarding.search.body":
    "Vind een titel, instelling of actie vanaf elke plek. Druk op ⌘K of Ctrl+K om zoeken met het toetsenbord te openen.",
  "tours.onboarding.libraries.title": "Je bibliotheken",
  "tours.onboarding.libraries.body":
    "Films, series en anime hebben elk een bibliotheek: wat je hebt, wat ontbreekt en wat onderweg is.",
  "tours.onboarding.discover.title": "Ontdekken en aanvragen",
  "tours.onboarding.discover.body":
    "Blader door suggesties op basis van je bibliotheken, vraag een titel aan en volg elke aanvraag in Aanvragen.",
  "tours.onboarding.lists.title": "Lijsten",
  "tours.onboarding.lists.body":
    "Volg lijsten van aanbieders zoals Trakt of je Plex-watchlist. Scryer houdt ze gesynchroniseerd en voegt hun titels voor je toe of vraagt ze aan.",
  "tours.onboarding.activity.title": "Activiteit",
  "tours.onboarding.activity.body":
    "Downloads en imports terwijl ze gebeuren, en alles wat een beslissing van je nodig heeft.",
  "tours.onboarding.indexers.title": "Indexers en downloadclients",
  "tours.onboarding.indexers.body":
    "Scryer heeft minstens één indexer nodig om releases te vinden en een downloadclient om ze op te halen. De downloadclients staan er direct onder.",
  "tours.onboarding.indexers.action": "Indexer toevoegen",
  "tours.onboarding.qualityProfiles.title": "Kwaliteitsprofielen",
  "tours.onboarding.qualityProfiles.body":
    "Een kwaliteitsprofiel bepaalt welke kwaliteiten een titel mag hebben en wanneer Scryer blijft zoeken naar een betere release.",
  "tours.onboarding.rules.title": "Regels",
  "tours.onboarding.rules.body":
    "Regels geven releases een score, zodat Scryer kiest wat je wilt en overslaat wat je niet wilt.",
  "tours.onboarding.mediaServers.title": "Mediaservers",
  "tours.onboarding.mediaServers.body":
    "Koppel Jellyfin / Silo, Plex of Emby zodat Scryer weet wat je hebt gekeken. Wil je dat je server vernieuwt zodra Scryer iets importeert, installeer dan ook de plugin van die server via Plugins.",
  "tours.onboarding.notifications.title": "Meldingen",
  "tours.onboarding.notifications.body":
    "Hoor over grabs, imports en alles wat aandacht nodig heeft, waar je dat wilt. Diensten voeg je toe vanuit dit Plugins-paneel. Ook Jellyfin / Silo, Plex en Emby staan hier: je server vernieuwt na een import pas als je de plugin ervan uit dit paneel installeert, ook als hij al gekoppeld is onder Mediaservers.",
  "tours.onboarding.plugins.title": "Plugins",
  "tours.onboarding.plugins.body":
    "Plugins voegen indexers, downloadclients en meldingsdiensten toe. Installeer en werk ze hier bij.",
  "tours.stepOf": "Stap {{current}} van {{total}}",
  "tours.skip": "Rondleiding overslaan",
  "tours.back": "Terug",
  "tours.next": "Volgende",
  "tours.done": "Klaar",
  "tours.saveFailed":
    "De voortgang van de rondleiding kon niet worden opgeslagen, dus deze kan opnieuw verschijnen.",
  "deletePreview.linkedFilm.heading":
    "Dit filmbestand wordt gedeeld met {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "een andere titel",
  "deletePreview.linkedFilm.thisNameOnly": "Alleen deze naam verwijderen",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} houdt zijn naam en het bestand blijft op de schijf.",
  "deletePreview.linkedFilm.bothNames": "Beide namen verwijderen",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Verwijdert ook het filmbestand van {{names}}; {{names}} blijft in de bibliotheek. Het bestand verdwijnt van de schijf.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Verwijdert ook het filmbestand van {{names}}. Beide titels blijven.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · bestanden: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Je kunt de naam van de andere titel niet verwijderen, dus alleen de naam van deze titel kan weg.",
  "deletePreview.linkedFilm.outsideSelection":
    "Titels buiten deze selectie: {{count}}",
  "title.filmLink.linked": "Beide titels delen één bestand op de schijf.",
  "title.filmLink.broken":
    "Deze titels delen niet langer één bestand op de schijf.",
  "title.filmLink.none": "Elke titel heeft een eigen bestand op de schijf.",
  "title.filmLink.link": "Eén bestand delen",
  "title.filmLink.unlink": "Stoppen met delen",
  "title.filmLink.linkedStatus": "De twee titels delen nu één bestand.",
  "title.filmLink.unlinkedStatus":
    "De twee titels delen geen bestand meer. Beide namen blijven.",
  "title.filmLink.addRefused":
    "De film is toegevoegd, maar het bestand is niet gedeeld: {{reason}}",
  "title.filmLink.addHeading": "Een bestand delen dat al op de schijf staat",
  "title.filmLink.addNone": "Geen bestand delen",
  "title.filmLink.addShareWith": "Het bestand delen dat {{name}} al heeft",
  "title.filmLink.addShareHint": "Eén bestand op de schijf dient beide titels.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Deze film is niet de film die de seriefilm noemt.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "Een van deze titels is al gekoppeld aan een ander item voor deze film.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Beide titels hebben al een eigen bestand.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "Een titel heeft meer dan één bestand voor deze film, dus het is niet duidelijk welke gedeeld moet worden.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "De twee titels staan op verschillende volumes, waar geen bestand gedeeld kan worden.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "De schijf met deze titels kan geen bestand onder twee namen delen.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Het gedeelde bestand kon niet worden bevestigd en is weer verwijderd.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Een ander bestand heeft al de naam die het gedeelde bestand zou krijgen.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED":
    "Het bestand kon niet worden gedeeld.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "Het bestand is op de schijf gedeeld, maar de registratie kon niet worden opgeslagen. De nieuwe naam is blijven staan.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "Het kwaliteitsprofiel van de andere titel accepteerde dit bestand niet, dus die hield zijn eigen bestand.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "Het facet van de andere titel staat uit, dus het bestand is gelaten zoals het was.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Een titel is naar een ander volume verplaatst, dus ze delen geen bestand meer.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "De twee namen verwijzen niet meer naar hetzelfde bestand.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Kies of je alleen deze naam of beide namen wilt verwijderen.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Beide namen verwijderen vereist ook toestemming om de andere titel te beheren.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "De eerste naam is verwijderd, maar het bestand van de andere titel is behouden.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "De andere titel wordt nu op een andere manier gewijzigd. Probeer het opnieuw als dat klaar is.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Kon niet bepalen of beide namen hetzelfde bestand zijn, dus er is niets gewijzigd.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "Je hebt geen toestemming om de andere titel te wijzigen.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "De andere titel of het bestand ervan bestaat niet meer.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Het gedeelde filmbestand kon door een onverwachte fout niet worden verwerkt.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Hiermee zou een bestand worden vervangen dat voor de titel als slecht is gemarkeerd, dus wacht dit op controle.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE": "Deze melding komt niet in aanmerking voor de gekozen actie.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Het bestand kon niet worden verwijderd.",
  "error.reason.MEDIA_DETAILS_TOO_LONG": "De details zijn te lang. Gebruik maximaal 4096 tekens.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS": "Beschrijf het probleem als de reden Iets anders is.",
  "error.reason.MEDIA_REASON_UNKNOWN": "Die meldingsreden wordt niet herkend.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE": "Dit bestand heeft andere hardlinks, dus verwijderen zou geen ruimte vrijmaken. Markeer het in plaats daarvan als slecht.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY": "Dit bestand is gehardlinkt aan de downloadkopie. Verwijder beide namen of annuleer.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM": "Een gemeld bestand verwijderen wordt op dit platform niet ondersteund. Markeer het in plaats daarvan als slecht.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE": "Dit item is een bestand dat als slecht is gemarkeerd voor de titel. Bevestig om het te herstellen en de markering op te heffen.",
};

export default nl;

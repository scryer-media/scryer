import type { LocaleDictionary } from "../types";

const nl: LocaleDictionary = {
  "settings.defaultMonitorType": "Standaard monitoring voor nieuwe titels",
  "settings.defaultMonitorTypeHelp":
    "Beginselectie bij het toevoegen of aanvragen van een titel. Bestaande titels en lijstabonnementen blijven ongewijzigd.",
  "settings.libraryDefaultTitleTags": "Tags voor nieuwe titels",
  "settings.libraryDefaultTitleTagsHelp":
    "Toegevoegd aan elke titel die aan deze bibliotheek wordt toegevoegd, handmatig, vanuit een lijst of door een aanvraag goed te keuren. Titels die een bibliotheekscan vindt en titels die er al staan, blijven ongewijzigd.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Deze Prowlarr-versie wordt niet ondersteund. Werk Prowlarr bij naar 2.0 of nieuwer.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "De proxyconfiguratie is niet gevonden.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "Aan de downloadclient is een proxy toegewezen, maar de proxyopslag is niet gekoppeld.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "De herstelzoektaak is niet gevonden.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "De download-URL van de release is ongeldig.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Niet-ondersteunde releasemarkering.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Releasenaam en bron zijn vereist en moeten begrensd zijn.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Een gekozen client vereist een releaseprotocol.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "De releasegrootte mag niet negatief zijn.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "De release-URL of de lijst met markeringen overschrijdt de invoerlimiet.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "De release-URL moet HTTP, HTTPS of een geldige magnet gebruiken.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Een vervangend wachtwoord is vereist.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "De opgehaalde NZB-bytes zijn ongeldig.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "De gerouteerde downloadclient is niet gevonden.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd vereist een API-sleutel of gebruikersnaam en wachtwoord.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Dit gezochte item is niet gevonden. Vernieuw de pagina.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "De zoekende gebruiker is uitgeschakeld.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "De zoekende gebruiker bestaat niet meer.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "De zoekende gebruiker is niet beschikbaar.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Ongeldig opgeslagen zoekfacet.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "Een zoekfacet is vereist.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Niet-ondersteund zoekfacet.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "Er loopt al een verwervingszoekopdracht.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Niet-ondersteunde versie van de opgeslagen zoekopdracht.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Seizoen en aflevering moeten numerieke waarden bevatten.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Seizoen en aflevering zijn vereist.",
  "error.reason.ACQUISITION_SEASON_INVALID":
    "Het seizoen moet een geheel getal zijn.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "Het onderwerp van de zoekopdracht naar een seizoenspakket heeft geen doorzoekbare titel of externe ID's.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Ongeldige seizoenswaarde.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Er bestaat al een seedingprofiel met deze naam.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Het seedingprofiel is niet gevonden.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "De gekozen bibliotheek is niet beschikbaar of niet compatibel met dit endpoint.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "Het gekozen seizoen past niet meer bij deze titel. Vernieuw de titel en probeer het opnieuw.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "Het onderwerp van de zoekopdracht naar een seriefilm heeft geen doorzoekbare titel.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "De inhoud overschrijdt de groottelimiet voor klaarzetten.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Deze titel wordt verplaatst. Zoeken is beschikbaar zodra de verplaatsing klaar is.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "De titel is niet gevonden.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "De gekozen titel is niet gevonden.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "De titel heeft geen naam of externe ID's.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "De configuratie van de toegewezen transportproxy is ongeldig.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "Het gezochte item is niet gevonden.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Ongeldig opgeslagen soort gezocht item.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Ongeldige identiteit van de Weaver-taak.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Ongeldige Weaver-taak-id.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Deze Weaver is te oud voor torrents. Werk Weaver bij om hem voor torrents te gebruiken.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API-sleutels zijn beperkt tot gebruikers die systeeminstellingen beheren.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Declaraties van ontwikkel-API-sleutels moeten unieke opzoek-ID's hebben.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Ongeldige declaratie van een ontwikkel-API-sleutel.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "De opzoek-ID van de ontwikkel-API-sleutel botst met een door een gebruiker beheerde sleutel.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "De opzoek-ID van de ontwikkel-API-sleutel heeft een ander geheim.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "De eigenaar van de ontwikkel-API-sleutel bestaat niet.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "API-sleutels uit de omgeving worden beheerd door SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "De API-sleutel is verlopen of ingetrokken.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "Het label van de API-sleutel mag geen besturingstekens bevatten.",
  "error.reason.API_KEY_LABEL_REQUIRED":
    "Een label voor de API-sleutel is vereist.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "Het label van de API-sleutel mag niet langer zijn dan 120 tekens.",
  "error.reason.API_KEY_OWNER_DISABLED":
    "De eigenaar van de API-sleutel is uitgeschakeld.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "De eigenaar van de API-sleutel bestaat niet meer.",
  "error.reason.API_KEY_VALUE_INVALID": "Ongeldige API-sleutel.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "De updatemelding van de applicatie is niet beschikbaar.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Een bestaande applicatieback-up wordt niet overschreven.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag komt niet overeen met de huidige updatemelding van de applicatie.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag mag niet leeg zijn.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion komt niet overeen met de huidige updatemelding van de applicatie.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion moet nieuwer zijn dan de draaiende versie.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion mag niet leeg zijn.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Deze installatie komt niet in aanmerking voor een applicatie-upgrade.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Ongeldige digest van het installatieprogramma.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "Er is niet genoeg vrije ruimte voor de applicatie-upgrade.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Er loopt al een upgradetaak voor de applicatie.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "Het upgradejournaal van de applicatie vermeldt een niet-ondersteunde fase.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "Het upgradejournaal van de applicatie gebruikt een niet-ondersteund schema.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Er is geen updatemelding voor de applicatie beschikbaar.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "Het draaiende uitvoerbare bestand heeft geen bovenliggende map.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "De upgraderun van de applicatie is niet gevonden.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "De tag in het upgrademanifest komt niet overeen met expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "De versie in het upgrademanifest komt niet overeen met expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "Je hebt geen toestemming om deze actie uit te voeren.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "Je hebt geen toegang tot deze bibliotheek.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Extra bestanden in de wachtrij zetten kan bestaande media niet vervangen.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Extra bestanden in de wachtrij zetten ondersteunt nog geen collectiebereiken.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Extra bestanden in de wachtrij zetten vereist een titel- of afleveringsbereik.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Extra bestanden in de wachtrij zetten ondersteunt alleen titelbereiken en bereiken van één aflevering.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Extra bestanden voor een titel in de wachtrij zetten ondersteunt alleen filmtitels.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "Zoeken naar de beste release wordt niet ondersteund voor collectiebereiken.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "Het item op de blokkeerlijst is niet gevonden.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Het facet van een titel wijzigen wordt niet ondersteund, omdat titels niet tussen bibliotheken kunnen verhuizen.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Geef minstens één collectieveld op.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "Een collectie-index is vereist.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "De collectie is niet gevonden.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED":
    "Een collectietype is vereist.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Onbekend collectietype.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Een ingesteld kwaliteitsprofiel ontbreekt in de catalogus.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "Bevestiging van het verwijdervoorbeeld is vereist voordat bestanden op schijf worden verwijderd.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Er staat al een download in de wachtrij voor deze titel.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "De gekozen downloadclient is uitgeschakeld.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "De gekozen downloadclient bestaat niet.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "De gekozen downloadclient komt niet in aanmerking.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Geef minstens één afleveringsveld op.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "Bij de aflevering ontbreekt het afleveringsnummer.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "Bij de aflevering ontbreekt het seizoensnummer.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "De aflevering is niet gevonden.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Zoeken naar afleveringen vereist een seizoen.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED":
    "Een afleveringstype is vereist.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Onbekend afleveringstype.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "De bestaande download kan niet meer veilig worden vervangen.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Deze externe id is al aan een andere titel toegewezen.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "Een van de gekozen indexers is onbekend.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "De interactieve releasezoekopdracht is niet gevonden.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "De bibliotheek is niet gevonden.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Een tag staat zowel bij toevoegen als bij verwijderen; kies er één.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Deze release is een magnetlink en heeft geen bestand om te downloaden.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "Er loopt al een verwijdering voor dit mediabestand.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND":
    "Het mediabestand is niet gevonden.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "De metadatataal moet eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces of rus zijn.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "De minimale beschikbaarheid moet announced, in_cinemas of released zijn.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "Minimale beschikbaarheid geldt alleen voor filmtitels.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Er kunnen maximaal 50 releases tegelijk worden gedownload.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND":
    "De filmentiteit is niet gevonden.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG heeft geen metadata voor deze film teruggegeven.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Zoeken naar films kan geen seizoen of aflevering bevatten.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "De filmtitel heeft geen canoniek mappad.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Dit is geen gedefinieerde tag; een beheerder moet hem eerst in Instellingen toevoegen voordat hij kan worden toegepast.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Er is geen kwaliteitsprofiel ingesteld; kies een globaal profiel, of een profiel voor een categorie, bibliotheek of titel.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Deze release heeft geen bruikbare downloadbron.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Een openstaande hernoeming verwijst naar een titeltag die niet meer bestaat.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Een primair filmbestand kan alleen worden ingesteld voor filmtitels, seriefilmbestanden of afleveringsbestanden.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Geef precies één van titel-id of zoekopdracht op.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Selecteer minstens één release om te downloaden.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Deze release staat niet meer in de zoekresultaten. Zoek opnieuw.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "De release heeft geen protocol.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "De release heeft geen bruikbare downloadbron.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "De releasegrootte komt niet overeen met de ondertekende kandidaat.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId moet verwijzen naar een hoofdmap van de bibliotheek van de titel.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "De bibliotheek van de titel moet minstens één hoofdmap hebben.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "Een zoekopdracht is vereist.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Het gekozen bestand staat buiten de canonieke filmmap van de titel.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "De gekozen releasebestanden overschrijden de downloadbundellimiet van 64 MiB.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "De seriefilm hoort niet bij de titel.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "De koppeling met de seriefilm is niet gevonden.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "De seriefilm is niet gevonden.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Geef minstens één seriefilm op.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Zoeken naar seriefilms kan geen seizoen of aflevering bevatten.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "De SMG-ID moet een positief getal zijn.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG heeft geen serie voor deze titel.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "Ongeldige snapshot-JSON.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "De snapshottitel ontbreekt of is dubbelzinnig.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "De snapshottitel bestaat niet meer.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Geef minstens één tag op om toe te voegen of te verwijderen.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Titels van dit type hebben geen seriemetadata.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "Een titel kan maximaal 50 tags hebben; na deze wijziging zouden het er meer zijn.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Niet-ondersteund titelfacet.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Geef minstens één titelveld op.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "Een titelidentiteit is vereist.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Een titelnaam is vereist.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Geef minstens één titel op.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Een titeltag is gewijzigd terwijl de hernoeming ervan nog openstond.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Te veel gelijktijdige interactieve zoekopdrachten.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "De TVDB-ID moet een getal zijn.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "Een kandidaatovergang moet de verwachte statussen noemen.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "Het afronden van een actiestap in de levenscyclus moet een pogingsresultaat bevatten.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "De levenscyclusregel heeft al een actieve kandidaat voor de titel.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "De voortgang van een levenscyclusreeks accepteert maximaal 100 kandidaten per pagina.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "Een algemene levenscyclustaak moet in de status 'dispatching' beginnen.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Bij de markering van een mislukte levenscyclusreeks ontbreekt de id van de mislukte stap.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Geaccepteerde ontvangstbewijzen van levenscyclustaken vereisen een echte run-id van de taak.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "Het lidmaatschap van de levenscyclusreeks is definitief tot een bevestigde niet-match.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "Een overgang van een ontvangstbewijs van een levenscyclustaak moet de verwachte statussen noemen.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "De ontvangstbewijsprojectie van een levenscyclusreeks accepteert maximaal 700 stappen.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Een opnieuw geprobeerde actiestap in de levenscyclus moet zijn poging ophogen.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Deze levenscyclusregel heeft actieve kandidaten of actiegeschiedenis; schakel hem in plaats daarvan uit.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "De actiestap in de levenscyclus komt niet overeen met de opgeslagen reeksidentiteit.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "Het claimen van een actiestap in de levenscyclus moet een niet-negatieve lopende poging starten.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "De markering van een mislukte levenscyclusreeks behoudt het stapvoorvoegsel niet.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "Het claimen van een actiestap in de levenscyclus heeft een ongeldige doelidentiteit.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Bij de markering van een geslaagde levenscyclusreeks ontbreekt volledig stapbewijs.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "De eindmarkering van de levenscyclus komt niet overeen met het opgeslagen stapbewijs.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "De eindmarkering van de levenscyclusreeks en de eindstatus van de kandidaat spreken elkaar tegen.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "De eindmarkering van de levenscyclusreeks heeft ongeldige verwachte stap-id's.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "De plugin is niet meer geïnstalleerd.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Plugininstellingen vereisen een geïnstalleerde plugin.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "Een bereik is vereist om kwaliteitsprofielen te vervangen.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "Een bereik is vereist om kwaliteitsprofielen op te sommen.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Gekopieerde regelsets moeten gewone gebruikersregels zijn.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "De regelset hoort niet bij het gevraagde pakket.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Een bereik en sleutel van de instelling zijn nodig om een instellingsoverschrijving te verwijderen.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Deze instellingssleutel bestaat in meer dan één categorie.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Een bereik en sleutel van de instelling zijn nodig om een instelling te lezen.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Een bereik en sleutel van de instelling zijn nodig om een instelling bij te werken.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "De waarde van de instelling mag niet leeg zijn.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "De configuratie van de ondertitelaanbieder is niet gevonden.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Geef minstens één configuratieveld van de ondertitelaanbieder op.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY":
    "Onbekende instellingssleutel.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "De blobinhoud van de back-up is geen geldige base64.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "Bij de blobinhoud van de back-up ontbreken de base64-bytes.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "Een back-uprij bevat een niet-ondersteunde PostgreSQL-bytea-waarde.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "De herstelde database is niet door de controle van vreemde sleutels gekomen.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "Een back-uprij bevat een geheel getal buiten het i64-bereik van SQLite.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "Een back-uprij bevat een niet-ondersteunde numerieke waarde.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "Bij de back-uprij ontbreekt een verplichte kolom.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "De back-uprij bevat null in een verplichte kolom.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Een back-uprij kon niet worden geïmporteerd.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Ongeldige back-uprij.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "De back-uprij moet een object zijn.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "Een back-uprij kon niet worden gelezen.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "De tabelinhoud ontbreekt in de back-up.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "De tabellen in de back-up komen niet overeen met de huidige herstelcatalogus.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "De back-uprij bevat een lege verplichte tijdstempel.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "De controle van de databasemigraties is mislukt; er staan migraties open.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "Herstellen vanuit een voorbereide back-upmap wordt alleen ondersteund voor PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE bevatte geen wachtwoord.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "SCRYER_DB_PASSWORD_FILE kon niet worden gelezen.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "De datastore-URL voor PostgreSQL moet een databasenaam bevatten.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "De datastore-URL voor PostgreSQL moet een host bevatten.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Het PostgreSQL-wachtwoord kon niet in de datastore-URL worden gezet.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "De PostgreSQL-datastore vereist SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE of een wachtwoord in de URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "De datastore-URL voor PostgreSQL moet een expliciete sslmode bevatten.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "De SSL-modus van PostgreSQL wordt niet ondersteund.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "De PostgreSQL-gebruikersnaam kon niet in de datastore-URL worden gezet.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "De PostgreSQL-datastore vereist SCRYER_DB_USER of een gebruikersnaam in de URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "De inhoud van een herstelde domeingebeurtenis kon niet worden gecodeerd.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Een herstelde releaseverklaring kon niet worden gecomprimeerd.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Een herstelde releaseverklaring kon niet worden gecodeerd.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "Een aanwezige herstelde releaseverklaring is als null gecodeerd.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "De herstelde waarde bevat ongeldige JSON.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Een verplichte herstelde waarde is null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "Het aantal rijen van de herstelde tabel komt niet overeen met de back-up.",
  "error.reason.DATASTORE_URL_INVALID": "Ongeldige SCRYER_DB_URL.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "De datastore-URL moet SQLite of PostgreSQL gebruiken.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Een type contextwijziging voor Ontdekken wordt niet ondersteund.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "De uitgelichte titel op de startpagina van Ontdekken is niet gevonden.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "Het incrementeel herladen van Ontdekken levert meer dan 250 gewijzigde onderwerpen op, boven de SMG-limiet.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Een openstaande wijziging in Ontdekken heeft ongeldige JSON voor het vorige onderwerp.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Een openstaande wijziging in Ontdekken heeft ongeldige ruwe onderwerp-JSON.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "Bij een openstaande wijziging in Ontdekken ontbreekt de ruwe onderwerp-JSON.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "Bij een openstaande wijziging in Ontdekken ontbreekt de onderwerpsleutel.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "Bij een openstaande hermatch in Ontdekken ontbreekt de vorige onderwerpsleutel.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "Bij een openstaande verwijdering in Ontdekken ontbreekt de onderwerpsleutel.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Ongeldige configuratie-JSON van de downloadclient.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Ongeldige configuratie-JSON van de downloadclient.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "De opgeslagen externe koppelingen van mappen zijn ongeldig.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Een regel voor externe padkoppeling herhaalt een extern pad dat al gekoppeld is.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Elke regel voor externe padkoppeling moet de notatie EXTERN => LOKAAL gebruiken.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "Het lokale pad van een externe padkoppeling moet absoluut zijn.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "Het externe pad van een externe padkoppeling mag niet op witruimte eindigen.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "Het externe pad van een externe padkoppeling mag niet met witruimte beginnen.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "Bij een regel voor externe padkoppeling ontbreekt het lokale pad.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "Bij een regel voor externe padkoppeling ontbreekt het externe pad.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Er loopt geen installatie van deze plugin.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "De aflevering is niet gevonden.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "Je hebt geen toegang tot deze bibliotheek.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "Het externe account is al gekoppeld aan een andere identiteit bij de aanbieder.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Dit account is al aan een andere gebruiker gekoppeld.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "De API-versie van de externe applicatie wordt niet ondersteund.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Kon de versie van de externe applicatie niet bepalen.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "De externe applicatie heeft geen API-versie gemeld.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "De bron-URL heeft een ongeldige host.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "De importsessie bestaat niet meer. Maak opnieuw verbinding.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "De bron-URL hoort bij een andere applicatie.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID": "De bron-URL is ongeldig.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "De bron-URL mag geen querystring of fragment bevatten.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Kon de bronapplicatie niet bereiken. Controleer de URL en of de applicatie draait.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "De bronapplicatie heeft de API-sleutel geweigerd.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Te veel verzoeken naar de bronapplicatie. Probeer het zo meteen opnieuw.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "De bronapplicatie biedt de verwachte API niet aan. Controleer de URL en het basispad.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "De bronapplicatie gaf een antwoord dat Scryer niet kon lezen.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "De bronapplicatie gaf meer gegevens terug dan Scryer accepteert.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Dit verzoek om regels te importeren is ongeldig.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Deze import is al gestart met een andere bron. Start een nieuwe import.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Deze regelimport bestaat niet of hoort bij een andere gebruiker.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Er lopen te veel regelimports. Wacht tot er een klaar is.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "Voor deze bron is een API-sleutel vereist.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer kan regels uit deze bron nog niet omzetten.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Kon de regels niet uit de bronapplicatie lezen.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "De bron heeft meer regels dan één import accepteert.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "De regelimport is onderbroken voordat hij klaar was.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Er bestaat al een regel met deze naam, dus hij is overgeslagen.",
  "error.reason.RULE_IMPORT_ITEM_FAILED":
    "Deze regel kon niet worden geïmporteerd.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Sommige kwaliteitsprofielen konden niet uit de bron worden gelezen.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "De bron verwijst naar meer gekoppelde applicaties dan één import leest.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Dit custom format gebruikt voorwaarden die Scryer niet kan omzetten, dus er is geen regel opgeslagen.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Dit custom format kon niet worden gelezen, dus er is geen regel opgeslagen.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Kwaliteitsprofielen geven dit format verschillende scores en Scryer kan sommige ervan niet aan één Scryer-kwaliteitsprofiel koppelen. De regel scoort 0 tot je hem controleert.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer kon de import niet voorbereiden vanuit de eigen instellingen. Er zijn geen regels opgeslagen.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "De score volgt het Scryer-kwaliteitsprofiel met dezelfde naam.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Elk kwaliteitsprofiel geeft dit format score 0, dus de regel scoort 0.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Deze regelgroep kon niet worden omgezet en is daarom opgeslagen als beginregel om handmatig af te maken.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr gaf meer gegevens terug dan één import leest.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "De regelgroepen van Maintainerr konden niet worden gelezen.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "De regelcatalogus van Maintainerr kon niet worden gelezen.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr bevat meer regelgroepen dan één import accepteert.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "De Sonarr- of Radarr-kwaliteitsprofielen die Maintainerr teruggaf, konden niet worden gelezen.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Deze versie van de externe applicatie wordt niet ondersteund; een nieuwere hoofdversie is vereist.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Een hoofdmap van de bibliotheek kan niet als titelmap worden geclaimd.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Kan de map niet vergelijken met een map van een andere titel.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Kan een map van een andere titel niet inspecteren.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Kan de titelmap niet inspecteren.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Kan de titelmap niet bepalen.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "De map is al van een andere titel.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "De vastgelegde map van de titel is een hoofdmap van de bibliotheek, geen titelmap; corrigeer eerst de map van de titel.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "De map overlapt met een map van een andere titel.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Een titelmap buiten de hoofdmappen van de bibliotheek kan niet worden geclaimd.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "De herstelbestemming uit de prullenbak overlapt met de map van een andere titel; de bestanden in de prullenbak zijn bewaard.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Het herstelpad uit de prullenbak ligt buiten de huidige map van de titel; los de mapwijziging op voordat je herstelt.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Deze titel is al eigenaar van een andere map.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "De map van de titel is gewijzigd tijdens het opslaan. Laad opnieuw en probeer het nogmaals.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "De titelmap moet een absoluut pad zijn zonder verwijzing naar een bovenliggende map.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Het station of volume van de titelmap ontbreekt.",
  "error.missingDriveNamed":
    "Titelmap {{titleFolder}} is niet bereikbaar: station of volume {{missingDrive}} ontbreekt.",
  "error.weaverVersionUnsupportedNamed":
    "Torrents vereisen Weaver {{requiredVersion}} of nieuwer; deze Weaver meldt versie {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "Van een koppeling op de bestemming kon niet worden aangetoond dat het de bron is, en ze kon niet worden verwijderd, dus ze staat nog op {{leftBehindPath}}. De bron is bewaard; controleer dat pad voordat je het opnieuw probeert.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Een pad voor de titelmap is vereist.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Een ingestelde mediahoofdmap is leeg.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Een ingestelde mediahoofdmap is geen map.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Een ingestelde mediahoofdmap is een symlink.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Een ingestelde mediahoofdmap is niet beschikbaar.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "Een ingestelde mediahoofdmap is niet leesbaar.",
  "error.reason.HTTP_API_EXPLORER_DISABLED":
    "De API-verkenner is uitgeschakeld.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Dubbele toegangsmodus voor de API-verkenner.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Ongeldige toegangsmodus voor de API-verkenner.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "De sessie van de API-verkenner is gewijzigd.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "De API-verkenner vereist een websessie.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Ongeldige autorisatieheader.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "De back-upbundel is niet gevonden.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "De autorisatie voor het downloaden van de back-up is ongeldig.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Autorisatie voor het downloaden van de back-up is vereist.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "Ongeldige bestandsnaam van de back-up.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "De metadata van de back-up zijn niet gevonden.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Een downloadticket voor de back-up in de query wordt niet geaccepteerd.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Ongeldig downloadverzoek voor een release.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "De standaardbeheerdersgegevens zijn tijdens het opstarten gewijzigd.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "Een API-sleutel met deze opzoek-ID wordt niet via de omgeving beheerd.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "De authenticatiesessie is ongeldig gemaakt.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED":
    "Het Emby-account is uitgeschakeld.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "De Emby-beheerder kan geen API-sleutels opvragen.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID": "Ongeldige Emby-avatar-ID.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "De basis-URL van Emby is ongeldig.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "De basis-URL van Emby mag geen padsegmenten bevatten.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "De basis-URL van Emby moet een absolute HTTP(S)-URL zijn zonder inloggegevens, query of fragment.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Ongeldige Emby Connect-inloggegevens.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Het Emby Connect-account heeft geen toegang tot de ingestelde server.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Aanmelden bij Emby Connect is mislukt.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Ongeldige Emby-inloggegevens.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Het Emby-inloggegeven is ongeldig.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "De endpoint-URL van Emby is ongeldig.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Het Emby-account moet een lokale beheerder zijn.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "De identiteit van de Emby-server komt niet overeen met de opgeslagen verbinding.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "De opgegeven URL is geen Emby-server.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "De Emby-API-sleutel is ongeldig of kan geen gebruikers opvragen.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Verificatie van de Emby-gebruiker is mislukt.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "De identiteit van het externe account moet aanwezig zijn bij het claimen.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Het externe account is niet gevonden.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Het Jellyfin-account moet beheerder zijn om een Scryer-API-sleutel te maken.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Ongeldige inloggegevens van de Jellyfin-beheerder.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Het beheerderstoken van Jellyfin kan geen API-sleutels opvragen.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "De Jellyfin-API-sleutel is niet beschikbaar.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "De URL voor de Jellyfin-API-sleutel is ongeldig.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "De Jellyfin-API-sleutel is ongeldig of mag de gebruikerslijst niet opvragen.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "De authenticatie-URL van Jellyfin is ongeldig.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "De basis-URL van Jellyfin is ongeldig.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "De basis-URL voor de Jellyfin-verbinding mag geen query of fragment bevatten.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Ongeldige Jellyfin-inloggegevens.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "De opgegeven URL identificeerde zich niet als Jellyfin-server.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "De URL voor systeeminformatie van Jellyfin is ongeldig.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "De gebruikers-URL van Jellyfin is ongeldig.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "De Jellyfin-gebruikers-ID is ongeldig.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "De Jellyfin-API-sleutel is ongeldig of kan geen gebruikers opvragen.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "De gebruikers-URL van Jellyfin is ongeldig.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Verificatie van de Jellyfin-gebruiker is mislukt.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "De laatste beschikbare aanmeldmethode kan niet worden verwijderd.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "De verificatievraag voor het aanmelden is niet gevonden.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "De basis-URL van de mediaserver is ongeldig.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "Vernieuwen van de mediaserver vereist een API-sleutel.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "Een catalogusscan van de mediaserver vereist een API-sleutel.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "Het lezen van mediaserversignalen vereist een gebruikers-id bij de aanbieder.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "De OAuth-client is uitgeschakeld of niet beschikbaar.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "De OAuth-toekenning is niet gevonden.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "De sessie voor het verwijderen van de passkey is niet meer actueel.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "De sessie voor het registreren van de passkey is niet meer actueel.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Een wachtwoordwijziging is niet meer vereist.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Ongeldig Plex-authenticatietoken.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Een Plex-authenticatietoken is vereist.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Vernieuwen via Plex vereist een gekozen server.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Een catalogusscan van Plex vereist een gekozen server.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Het Plex-account heeft geen toegang tot de ingestelde server.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Het Plex-token is ongeldig of kan geen gebruikers opvragen.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "De sessie voor het vervangen van herstelcodes is niet meer actueel.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "De TOTP-verificatievraag is niet gevonden.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "Het TOTP-inloggegeven is niet gevonden.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "De sessie voor het uitschakelen van TOTP is niet meer actueel.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "De sessie voor het registreren van TOTP is niet meer actueel.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "De gebruiker is niet gevonden.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "De UI-instellingen van de gebruiker zijn niet gevonden.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "De WebAuthn-controle is niet gevonden.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "De WebAuthn-referentie is niet gevonden.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "De actieve importstroom is niet gevonden.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "De limiet voor mappen of diepte bij het zoeken naar archieven is overschreden.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "De limiet voor items bij het zoeken naar archieven is overschreden.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Een archiefitem valt buiten de uitpakmap.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "De archieven van de download worden uitgepakt; de import wacht daarop.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "De uitpakmap van de download bevat iets dat Scryer er niet voor heeft gemaakt; het blijft staan. Maak de map leeg en probeer de import opnieuw.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "Een eerdere poging om de archieven van de download uit te pakken is mislukt; de volgende poging is nog niet aan de beurt.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "Het uitpakken van de archieven van de download is mislukt; de import probeert het later opnieuw.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Het uitpakken van de archieven van de download duurde te lang; de import probeert het later opnieuw.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "Het uitpakken van de archieven van de download is bij elke poging mislukt; probeer de import opnieuw om het nog eens te proberen.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "Het uitpakken van de archieven van de download is eerder geblokkeerd; probeer de import opnieuw om het nog eens te proberen.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Gedownload, maar het bestand was niet beter dan het bestand dat al in de bibliotheek staat. Op elke indexer geblokkeerd zodat het niet opnieuw wordt gedownload.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "Uitpakken van archieven vereist een bepaalde importbestemming voordat de uitvoer wordt klaargezet.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "Het archief bevat archieven die meer dan 2 niveaus diep genest zijn.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "Het archief bevat meer dan 16 geneste archieven.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "Het archief is aan een titel gematcht, maar de uitgepakte bestanden konden niet zonder kopiëren naar de bestemming van de titel worden verplaatst.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "De uitvoermap van het archief staat niet in de werkmap voor klaarzetten.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "De archiefplugin ondersteunt het uitpakken van dit archiefformaat niet.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "Uitvoer in het manifest van de archiefplugin is geen gewoon bestand.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "Het manifest van de archiefplugin vermeldt een andere grootte voor een uitgepakt bestand.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "De uitvoer van de archiefplugin bevat een symlink.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "De uitvoer van de archiefplugin bevat te veel mappen.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "De uitvoer van de archiefplugin bevat te veel items.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "De uitvoer van de archiefplugin bevat te veel bestanden.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "De uitvoer van de archiefplugin overschrijdt de limiet van 2 TiB.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "De uitvoer van de archiefplugin is geen gewoon bestand.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "De uitvoer van de archiefplugin is te groot.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "Het archief is aan een titel gematcht, maar kon niet opnieuw worden uitgepakt onder de bestemming van de titel.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "De archiefbron ligt in zijn eigen uitpakuitvoer.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "De metadata van de archiefbron vallen buiten de bronmap.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "De metadata van de archiefbron overschrijden de itemlimiet.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "De metadata van de archiefbron moeten een gewoon bestand aanduiden.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "De archiefbron is geen gewone map.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "De archiefbron mag geen symlink zijn.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "De uitvoermap voor het klaarzetten van het archief is niet leeg.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "De resultaten van de Sonarr- of Radarr-importcontrole zijn niet meer beschikbaar. Start de controle opnieuw.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "De import is gewijzigd terwijl een nieuwe poging werd aangevraagd; vernieuw de geschiedenis.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "De vastgelegde opruiming heeft geen geldige routeringstoewijzing.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "De opruimlocator is hergebruikt of de identiteit is dubbelzinnig.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "De vastgelegde opruimstatus is ongeldig.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "De uitvoerhoofdmap van de downloadclient wordt niet verwijderd.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "De inhoud van de downloadclient wordt niet verwijderd, omdat die overlapt met een ingestelde hoofdmap van de bibliotheek.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "De client meldt geen voltooide download; een nieuwe importpoging kan een mislukte of actieve download niet herstarten.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "De taak-ID in de client hoort nu bij een andere download; gebruik handmatige import voor de bewaarde bestanden.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "Een door de client gemelde ondertitel is geen gewoon bestand.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "Een door de client gemelde ondertitel is een reparsepunt.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "De client gaf een andere downloadidentiteit terug; vernieuw en probeer het opnieuw.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "De voltooide download is nog niet waargenomen; geef hem opnieuw vrij zodra dat wel zo is.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "De voltooide bron heeft geen betrouwbare downloadidentiteit; gebruik handmatige import.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "De kopie is op de bestemming bewaard, omdat de bron het bestand niet meer bevat.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Kon niet bepalen of de bestaande bestemming het bronbestand zelf is. Er is niets verwijderd. Als een bewaard pad wordt getoond, staat de bron daar in plaats van onder zijn eigen naam.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "De bestaande bestemming is het bronbestand zelf, dus de bron verwijderen zou de enige kopie verwijderen. Er is niets verwijderd.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "Op de bestemming staat al een bestand dat deze import niet heeft geplaatst. Daar is niets vervangen.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "De doelen van een disc-import moeten precies overeenkomen met de expliciete afleveringskoppelingen.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "Een discselectie kan geen afzonderlijk doel voor een aflevering of seriefilm bevatten.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Ongeldige discselectie of koppelingslimiet overschreden.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Disctitels vereisen afzonderlijke, expliciete koppelingen naar één aflevering.",
  "error.reason.IMPORT_DISK_FULL":
    "Er is niet genoeg schijfruimte om het bestand te importeren.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Deze download wordt al geïmporteerd.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "De download is al afgehandeld; vernieuw de geschiedenis.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Deze download wacht op afstemming van een nieuwe importpoging.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "De download is bezig of de import is gewijzigd; vernieuw en probeer het opnieuw.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "De voltooide download van de downloadclient is niet beschikbaar voor het opruimen van de inhoud.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "De configuratie van de downloadclient past niet meer bij deze bron; gebruik handmatige import.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "De downloadclient is niet gevonden.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "De padkoppeling van de downloadclient heeft een onbruikbare lokale hoofdmap.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "Het controlepunt voor het opruimen van de inhoud van de downloadclient is geen map.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "Het opruimen van de inhoud van de downloadclient vereist een ingestelde client-id.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "Het inhoudspad van de downloadclient moet absoluut zijn.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "Het inhoudspad van de downloadclient is geen bestand, map of symlink.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "Het inhoudspad van de downloadclient ligt buiten de uitvoerhoofdmap van de client.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "Het inhoudspad van de downloadclient loopt via een symlink.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "De download is mislukt; probeer de download opnieuw voordat je importeert.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "De download bevat meer dan 256 archiefsets.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Deze download heeft nog geen stabiele identiteit; de bronnen blijven vastgehouden.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "Een import van deze download heeft geen titel waartegen de vrijgave kan worden geautoriseerd.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "De inhoudsmap van de download is geen echte map meer.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "De inhoudsmap van de download heeft te veel items om veilig te inventariseren.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Een item in de inventaris van de downloadinhoud is geen veilig relatief pad.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "De huidige downloadstatus van de client kon niet worden vastgesteld; probeer het opnieuw zodra de geschiedenis beschikbaar is.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Deze download wordt nog geïmporteerd; geef de bronnen vrij zodra dat klaar is.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "Je hebt geen toegang tot bibliotheken.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED":
    "De aflevering kon niet worden geladen.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "De aflevering is niet gevonden.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Discs met afleveringen vereisen koppelingen naar afspeeltitels; filmdiscs kunnen geen afleveringen koppelen.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "De instellingen voor externe import bevatten hetzelfde item meer dan eens.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "Dubbele instanceId in de instellingen voor externe import.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "Een conceptgeheim in de instellingen voor externe import mag niet leeg zijn; wis in plaats daarvan het concept.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Een geheim in de instellingen voor externe import is te lang.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Een geheim in de instellingen voor externe import mag niet leeg zijn.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "De instellingen voor externe import ondersteunen maximaal 500 overschrijvingen van elk soort.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "De instellingen voor externe import ondersteunen maximaal 25 API-sleutels van instanties.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "De werkmap met uitgepakte archieven is niet toegankelijk.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "Het bronbestand is niet gevonden.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "De bestandsinhoud is sinds de import gewijzigd; de bron en het item in de client blijven bewaard.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "Het opruimen van bestandsinhoud vereist duurzaam eigendom van de taak.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "Het eigendom van de bestandsinhoud is niet geverifieerd; de bron en het item in de client blijven bewaard.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "De ophaalactie waar deze download vandaan kwam, kon niet worden bepaald; geef hem opnieuw vrij zodra dat wel kan.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "De geïmporteerde video heeft geen bestandsnaam zonder extensie.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "De geïmporteerde video heeft geen bovenliggende map.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Onvoldoende schijfruimte toegestaan voor scene-ondertitels; de werkmap is bewaard.",
  "error.reason.IMPORT_IO_FAILED": "De bestandssysteembewerking is mislukt.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "Je hebt geen toegang tot deze bibliotheek.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "De id's van kandidaten voor handmatige import moeten uniek zijn.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "Een kandidaat-id voor handmatige import is vereist.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "Minstens één kandidaat voor handmatige import is vereist.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Een afleveringsdoel van de handmatige import hoort niet bij deze titel.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "Het afleveringsdoel van de handmatige import is niet beschikbaar.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "Een bestand voor handmatige import moet een bestandsnaam hebben.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Het bestand voor handmatige import staat buiten de vertrouwde bronhoofdmap.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Het bestandspad voor handmatige import ligt buiten de vertrouwde bronhoofdmap.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Het bestand voor handmatige import is niet toegankelijk.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Een handmatige importkoppeling kan naar een aflevering of naar een gekoppelde film wijzen, niet naar beide.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Een handmatige importkoppeling moet naar een aflevering of een gekoppelde film wijzen.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Het pad voor handmatige import is niet toegankelijk.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "De gebruiker van het verzoek om handmatige import bestaat niet meer.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "Bij het verzoek om handmatige import ontbreekt een gebruiker.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Een seriefilmdoel van de handmatige import hoort niet bij deze titel.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "Het seriefilmdoel van de handmatige import is niet beschikbaar.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "De bron van de handmatige import heeft een tegenstrijdige canonieke downloadidentiteit.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "De bron van de handmatige import is geen bestand.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "De bronhoofdmap van de handmatige import is geen bestand of map.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "Een bronhoofdmap voor handmatige import is vereist.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "De bronhoofdmap van de handmatige import is niet toegankelijk.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "De titel van de handmatige import komt niet overeen met de Scryer-inzending die deze download heeft opgehaald.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "De handmatig gekozen titel is niet de titel waarvoor deze download is ingezonden.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Een gekoppelde discaflevering hoort niet meer bij de importtitel.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Het mediabestand is gewijzigd voordat de importmetadata werden gepubliceerd.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND":
    "Het mediabestand is niet gevonden.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Dit bestand kan niet veilig worden geüpgraded, omdat geen ingestelde mediahoofdmap kon worden bepaald.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Meerdere scene-ondertitels verwijzen naar dezelfde bestemming; de bronnen zijn bewaard.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Een nieuwere importpoging is eigenaar van deze download; vernieuw de geschiedenis.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Deze import houdt zijn bronnen niet vast.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Er is geen voltooide importpoging om opnieuw te proberen; gebruik handmatige import.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "De opruimidentiteit van NZBGet is gewijzigd.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "Verwijderen uit de NZBGet-geschiedenis zou bewaarde of niet-geverifieerde gegevens wissen.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "De bovenliggende map voor de eigen verwijdering van NZBGet is niet beschikbaar.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "Het pad voor de eigen verwijdering van NZBGet is niet geverifieerd.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "De NZBGet-opruimgegevens voor deze download zijn niet meer beschikbaar.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Upgraden wordt geweigerd, omdat het oude bestand buiten de huidige mediahoofdmappen staat; houd de oude hoofdmap ingesteld tot bestaande bestanden zijn verplaatst, vervangen of verwijderd.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "Het eigendom van de inhoudsmap is niet geverifieerd; verwijderen van een gedeelde map wordt geweigerd.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "De inhoud overlapt met een prullenbakmap.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "Het inhoudspad van de downloadclient mag geen hoofdmap van het bestandssysteem zijn en geen verwijzing naar bovenliggende mappen bevatten.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "Het bestandssysteem heeft de import de toegang geweigerd.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "De resultaten van de Prowlarr-importcontrole zijn niet meer beschikbaar. Start de controle opnieuw.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "Het importrecord botst met de identiteit van de voltooide bron; gebruik handmatige import.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Upgraden wordt geweigerd, omdat geen prullenbakinstellingen konden worden bepaald voor de hoofdmap van het oude bestand.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Het oude bestand wordt tijdens de upgrade niet vervangen, omdat het geen gewoon bestand is.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Het vrijgeven van deze bronnen geeft ook een import vrij voor een titel waarvoor je geen imports mag afhandelen.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "De import is niet gevonden.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Deze nieuwe importpoging loopt al of wacht op afstemming.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "Het importrecord voor de nieuwe poging is niet gevonden.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Automatische nieuwe importpogingen zijn gestopt: herhaalde pogingen boekten geen vooruitgang. Probeer de import opnieuw zodra de oorzaak is verholpen.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "De opgeslagen discselectie is gewijzigd voordat de importmetadata werden gepubliceerd.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "De limiet voor de totale grootte van scene-ondertitels is overschreden; de werkmap is bewaard.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "De leveringscontext voor scene-ondertitels is niet beschikbaar.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "De bestemming van de scene-ondertitel bestaat al met andere inhoud; de bron is bewaard.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "De itemlimiet voor de map met scene-ondertitels is overschreden.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "De nestlimiet voor de map met scene-ondertitels is overschreden.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "De limiet voor het aantal scene-ondertitelbestanden is overschreden; de werkmap is bewaard.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "De handle van de scene-ondertitel ligt buiten de eigen werkmap of is een reparsepunt.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Het handlepad van de scene-ondertitel is geen geldige UTF-16.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "De scene-ondertitel ligt buiten de eigen werkmap.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "De scene-ondertitel is geen begrensd gewoon bestand.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "De scene-ondertitel is geen gewoon bestand.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Ongeldig onderdeel in het pad van de scene-ondertitel.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Het pad van de scene-ondertitel bevat een symlink.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Ongeldig pad van de scene-ondertitel.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Het pad van de scene-ondertitel heeft geen bestandsnaam.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "De groottelimiet voor scene-ondertitels is overschreden.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "Het klaarzetten van scene-ondertitels vereist een eigen archiefwerkmap.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "De werkmap voor het klaarzetten van scene-ondertitels is niet beschikbaar.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "De identiteit van de werkmap voor scene-ondertitels is gewijzigd.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Geplande scripts vereisen een schema.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Het script is niet gevonden.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "De trigger van een script kan niet worden gewijzigd nadat het is gemaakt.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "De brondownload is mislukt.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "De bron voor handmatige import is niet beschikbaar.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Alleen mislukte of overgeslagen imports kunnen opnieuw worden geprobeerd.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Het oude bestand wordt tijdens de upgrade niet vervangen, omdat het een symlink is.",
  "error.reason.IMPORT_UNAVAILABLE":
    "De import kan niet meer worden geannuleerd.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Onveilig pad van een archiefitem.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Het bestaande bestand is behouden, omdat het voorbereiden van de vervanging is mislukt.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Upgraden wordt geweigerd, omdat het pad van de prullenbak onveilig is.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "Je hebt geen toestemming om deze actie uit te voeren.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "De API-sleutel lijkt een gemaskeerde plaatsaanduiding — voer de echte sleutel in.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Wijs een indexer toe om HTTP/3 CONNECT via de bestemming ervan te testen.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "De basis-URL mag geen ingesloten inloggegevens bevatten.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "De basis-URL moet een host bevatten.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "De basis-URL moet http of https gebruiken.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Proxy's voor challenge-oplossers accepteren geen gebruikersnaam of wachtwoord.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "Client-id is vereist.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "De clientnaam mag niet leeg zijn.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED": "Het clienttype is vereist.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Deze download wordt al verwerkt.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "De download is al afgehandeld; er is niets te negeren.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "De configuratie van de downloadclient is ongeldig.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "De configuratie van de downloadclient is niet gevonden.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "De downloadclient ondersteunt niet elke protocolfamilie die de indexer vereist.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Deze downloadclient ondersteunt geen nieuwe pogingen met een wachtwoord.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Geef minstens één veld van de downloadclient op.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "De item-id in de downloadclient is vereist.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "De naam van de downloadclient is vereist.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Dit type downloadclient wordt niet ondersteund.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Deze download is op dit moment niet in een staat waarin hij handmatig kan worden geïmporteerd.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "De downloadinzending is niet gevonden.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "De download is niet meer beschikbaar voor handmatige import.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Schakel deze proxy in voordat je de uitgaande route test.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Een verplicht veld is leeg.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Vastgehouden bronnen konden niet worden afgehandeld.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "Het HTTP/3 CONNECT-endpoint moet https://host[:port] zijn, zonder pad, query of fragment.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT vereist een https-endpoint.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "De basis-URL van de HTTP-proxy moet http of https gebruiken.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "De id van de indexerconfiguratie is vereist.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "De indexerconfiguratie is ongeldig.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "De indexerinstellingen moeten een JSON-object zijn.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "De indexerconfiguratie is niet gevonden.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "De verbindingstest van de indexer gaf geen geldig Newznab-capsdocument terug.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "De verbindingstest van de indexer is mislukt.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "De verbindingstest van de downloadclient is mislukt.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "De indexer kon niet worden bereikt.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "De verbindings-URL van de indexer is vereist.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Deze indexer ondersteunt geen torrents, dus er kan geen seedingprofiel aan worden toegewezen.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Geef minstens één indexerveld op.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED": "De indexer-id is vereist.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "De indexernaam mag niet leeg zijn.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "De indexerplugin declareert meer dan één veld voor de verbindings-URL.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "De indexeraanbieder declareert geen ondersteunde protocolfamilie.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Dit type indexeraanbieder wordt niet ondersteund.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "De indexeraanbieder is niet beschikbaar.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "De indexer heeft het verzoek geweigerd.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "De indexerinstellingen zijn tijdens de validatie gewijzigd; laad opnieuw en test nogmaals.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "Je hebt geen toegang tot deze bibliotheek.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Beheerde onderliggende indexers kunnen niet rechtstreeks worden gesynchroniseerd.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Beheerde onderliggende indexers worden gestuurd door de synchronisatie van hun bovenliggende indexer.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Beheerde onderliggende indexers worden gestuurd door de synchronisatie van hun bovenliggende indexer en kunnen niet rechtstreeks worden bewerkt.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "Een beheerde onderliggende indexer heeft een onderliggende sleutel nodig.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "Een beheerde onderliggende indexer heeft een bovenliggende indexer nodig.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "Het plan voor beheerde onderliggende indexers bevat dezelfde onderliggende sleutel meer dan eens.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Elke beheerde onderliggende indexervermelding heeft een onderliggende sleutel nodig.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Een beheerde onderliggende indexer heeft een naam nodig.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Een beheerde onderliggende indexer heeft een aanbiedertype nodig.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "De routering van een beheerde onderliggende indexer bevat hetzelfde bereik meer dan eens.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Een routeringsbereik van een beheerde onderliggende indexer wordt niet ondersteund.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Beheerde indexers kunnen geen proxy gebruiken; de beherende applicatie lost challenges op.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "De kandidaat voor handmatige import is niet beschikbaar.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "De bestanden voor handmatige import zijn niet meer beschikbaar.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "De selectie voor handmatige import is gewijzigd; open het importvenster opnieuw.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "De titel van de selectie voor handmatige import is niet beschikbaar.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "De selectie voor handmatige import is niet beschikbaar; open het importvenster opnieuw.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "De titel van de handmatige import komt niet overeen met de Scryer-inzending die deze download heeft opgehaald.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Een gekoppelde downloadclient bestaat niet meer.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Het maximum aantal zoekopdrachten per minuut moet minstens 1 zijn, of leeg voor geen limiet.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Het maximum aantal zoekopdrachten per minuut stel je in op elke beheerde indexer, niet op de indexer die ze synchroniseert.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "De lokaal ingestelde maandelijkse verzoeklimiet van deze indexer is bereikt.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "De lokaal ingestelde maandelijkse ophaallimiet van deze indexer is bereikt.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Het maandelijkse indexergebruik kon niet betrouwbaar worden gecontroleerd; het verzoek is geweigerd.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Maandelijkse verzoek- en ophaallimieten moeten positieve gehele getallen zijn, of leeg voor geen limiet.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "Het minimum aantal seeders mag niet negatief zijn.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "Een DNS-item is geen adres van een DNS-server; de regel `DNS` neemt IP-adressen.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "Er is geen client voor indexerbeheer beschikbaar voor dit aanbiedertype.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "Er is geen indexeraanbieder beschikbaar voor dit aanbiedertype.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Alleen SSH-tunnels gebruiken een wachtwoordzin voor de privésleutel.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Alleen SSH-tunnelproxy's leggen een hostsleutel vast.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Alleen tunnels gebruiken een privésleutel.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Een nieuwe poging met wachtwoord vereist een exacte downloadclient.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "De plugin gaf ongeldige configuratievelden terug.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "De privésleutel moet een PEM-blok zijn dat begint met -----BEGIN en eindigt met -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Dit aanbiedertype ondersteunt geen synchronisatie van beheerde onderliggende indexers.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Het aanbiedertype mag niet leeg zijn.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr-indexers kunnen geen challenge-oplossers gebruiken; Prowlarr handelt challenges zelf af.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Aan bovenliggende Prowlarr-beheerverbindingen kan geen seedingprofiel worden toegewezen.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Bovenliggende Prowlarr-beheerverbindingen kunnen niet aan een downloadclient worden gekoppeld.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Proxy's van dit type gebruiken geen protocol voor challenge-oplossers.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "De basis-URL van de proxy moet een host bevatten.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "De basis-URL van de proxy is ongeldig. Voer een volledige URL in met een ondersteund schema, een host en een poort.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "De basis-URL van de proxy is vereist.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "De proxyconfiguratie is niet gevonden.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "De proxy is toegewezen aan ingeschakelde downloadclients.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "De proxy is toegewezen aan ingeschakelde indexers.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "De proxyconfiguratie is toegewezen aan een of meer downloadclients.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "De proxyconfiguratie is toegewezen aan een of meer indexers.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "De id van de proxyconfiguratie is vereist.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "De proxyconfiguratie is niet gevonden.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "De inloggegevens van de proxy zijn ongeldig.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "De proxy is uitgeschakeld voor deze downloadclient.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "De proxy is uitgeschakeld voor deze indexer.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Geef minstens één proxyveld op.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "De proxynaam is vereist.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Een proxywachtwoord vereist een gebruikersnaam.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "De time-out van de proxy moet tussen 1 en 120 seconden liggen.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "De basis-URL van de proxy mag geen inloggegevens bevatten; gebruik de velden voor gebruikersnaam en wachtwoord.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Externe DNS geldt alleen voor SOCKS-proxy's.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Geef minstens één veld van het seedingprofiel op.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "De id van het seedingprofiel is vereist.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Het seedingprofiel is niet gevonden.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "Het seedingprofiel is nog toegewezen aan een indexer of downloadclient.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4-proxy's dragen geen inloggegevens; gebruik SOCKS5 voor een proxy met authenticatie.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "De basis-URL van een SOCKS4-proxy moet socks4 of socks4a gebruiken.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "De schema's socks5h:// en socks4a:// zetten namen om bij de proxy. Gebruik socks5:// of socks4:// om ze lokaal om te zetten.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "De basis-URL van een SOCKS5-proxy moet socks5 of socks5h gebruiken.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "De SSH-privésleutel kon niet worden gelezen.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH-tunnels accepteren geen wachtwoorden; gebruik een Ed25519- of ML-DSA-privésleutel.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH-tunnels vereisen een Ed25519- of ML-DSA-privésleutel.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH-tunnels vereisen een gebruikersnaam.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "De basis-URL van een SSH-tunnel moet ssh gebruiken.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Het opgeslagen proxyprotocol past niet bij de aanbieder.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "De test-URL moet HTTP of HTTPS gebruiken en mag geen inloggegevens bevatten.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Deze gevolgde download wordt nog verwerkt.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "De gevolgde download is niet gevonden.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Alleen een download waarvan de import geblokkeerd of mislukt is, kan worden genegeerd.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "De MTU van de tunnel valt buiten het toegestane bereik.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "Het adres van de WireGuard-interface is ongeldig.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard-tunnels vereisen minstens één interfaceadres; kopieer de regel `Address` uit de WireGuard-configuratie (bijvoorbeeld `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "De basis-URL van WireGuard moet wireguard gebruiken.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Alleen WireGuard-tunnels gebruiken een openbare sleutel van de peer, een preshared key, tunneladressen, DNS-servers, MTU of keepalive.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "De WireGuard-sleutels zijn ongeldig.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard-tunnels authenticeren met sleutels, niet met een gebruikersnaam of wachtwoord.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard-tunnels hebben geen hostsleutel om te resetten.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard-tunnels vereisen de openbare sleutel van de peer uit de sectie `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard-tunnels vereisen een privésleutel; WireGuard-sleutels zijn 32 bytes in base64, precies zoals `wg genkey` ze toont (44 tekens die eindigen op `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Ophaaltaken voor releases moeten worden gestart via de ophaalmutatie.",
  "error.reason.JOB_TASK_FAILED": "De gevraagde achtergrondtaak is mislukt.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Verwervingszoektaken moeten worden gestart via de mutatie voor verwervingszoekopdrachten.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "Je hebt geen toestemming om deze actie uit te voeren.",
  "error.reason.JOB_ALREADY_RUNNING": "Deze taak loopt al.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Upgradetaken voor de applicatie moeten worden gestart via de mutatie voor applicatie-upgrades.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "Het coderen van artwork wordt afgesloten.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "Het vernieuwen van de bibliotheek op de achtergrond is tijdelijk uitgeschakeld.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "De aangepaste taakrun noemt geen script.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "Een aangepaste taakrun heeft de id nodig van het geplande script dat moet draaien.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "Incrementeel bijwerken van Ontdekken vereist een actieve generatie.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "Incrementeel bijwerken van Ontdekken vereist een vorige vingerafdruk.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "De prullenbak wordt al geleegd.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Het aanvullen van volledige hashes wordt afgesloten.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "Je hebt geen toegang tot deze bibliotheek.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Verwijdertaken voor bibliotheken moeten worden gestart door de bibliotheek te verwijderen.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Locatiebewerkingen moeten worden gestart via de mutatie voor locatiebewerkingen.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "Imports starten wanneer een download klaar is of een handmatige import in de wachtrij wordt gezet.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "Deze ronde start wanneer de bijbehorende achtergronddienst hem uitvoert.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "Deze taak start vanuit een eigen scherm, niet vanuit de takenlijst.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Verwijdertaken voor mediabestanden moeten worden gestart via de mutatie voor het verwijderen van mediabestanden.",
  "error.reason.JOB_NO_LIBRARIES":
    "Deze taak heeft geen bibliotheken om op te draaien.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Deze taak kan alleen volgens het ingestelde schema draaien.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Dit prullenbakitem wordt niet hersteld, omdat het oorspronkelijke pad buiten de hoofdmappen van de bibliotheek ligt.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Prullenbakbatches mogen hetzelfde item niet meer dan eens bevatten.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Prullenbakbatches zijn beperkt tot 250 items.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Selecteer minstens één prullenbakitem.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND":
    "Het prullenbakitem is niet gevonden.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "Er loopt al een bewerking voor dit prullenbakitem.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Taken om de prullenbak te legen moeten worden gestart via de prullenbakmutatie.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "Er loopt al een herstel voor dit prullenbakitem.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Er loopt al een herstel uit de prullenbak voor een van de gekozen bestemmingen.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Hersteltaken uit de prullenbak moeten worden gestart via de mutatie voor herstel uit de prullenbak.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "Het voorbeeld van het herstel uit de prullenbak is verouderd; bekijk de conflictkeuze opnieuw.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "De herstelbestemming wordt niet vervangen, omdat het geen gewoon bestand is.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Het bestand wordt niet vervangen, omdat de prullenbak niet beschikbaar is.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "De herstelbestemming is na de bevestiging gewijzigd; bekijk het voorbeeld en probeer dit item opnieuw.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Dit geplande script draait al.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Dit geplande script is uitgeschakeld.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Dit geplande script bestaat niet meer.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Het script is niet gevonden.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Dit script is geen gepland script.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Gekozen prullenbakitems kunnen niet dezelfde herstelbestemming delen.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Selecteer bestanden, seizoenen of titels om scores te vernieuwen.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "De herstelbestemming wordt niet vervangen, omdat het een symlink is.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Verwijdertaken voor titels moeten worden gestart via de mutatie voor het verwijderen van titels.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Hernoemtaken voor titels moeten worden gestart via de hernoemmutatie.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "Je hebt geen toestemming om de prullenbak te bekijken.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "De dieptelimiet voor het automatisch vinden van titels is bereikt.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "De batchgrootte moet positief zijn.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "De collectie hoort niet bij deze titel.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Een ingestelde hoofdmap is ongeldig.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Standaardbibliotheken kunnen niet worden verwijderd.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Dit mediatype heeft geen standaardbibliotheek.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Kies een standaardmonitoring die deze bibliotheek ondersteunt.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Een map wordt niet verwijderd bij het verwijderen van één bestand.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Dit pad wordt niet verwijderd, omdat het buiten de ingestelde hoofdmappen ligt.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Dit pad wordt niet verwijderd, omdat het geen bovenliggende map heeft.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Deze bibliotheek wordt al verwijderd.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "De bestemmingsmap bevat een onafhankelijke of onopgeloste titelgrens.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Dit bestand uit de prullenbak wordt niet hersteld, omdat de bestemming bezet is.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Ongeldige optionele groep in de afleveringsmap.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Ongeldig patroon voor de afleveringsmap.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "Minstens één afleverings-id is vereist.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Selecteer minstens één aflevering.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "De externe ondertitel is niet gevonden.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Het openstaande importbestand kon niet aan de gekozen film worden gekoppeld.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Het openstaande importbestand kon niet aan de gekozen afleveringen worden gekoppeld.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "De bestemmingsmap bevat al andere titelmappen; het is een ordeningsmap, geen titelmap.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Conflicten over mapeigendom kunnen niet worden gekoppeld of overgenomen.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "Een gekoppelde map vereist een expliciete eigendomsbeslissing voordat er wordt gescand.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Het bestand voor verwijdering door de levenscyclus is gewijzigd; opnieuw beoordelen is nodig.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "De vingerafdruk voor verwijdering door de levenscyclus is gewijzigd.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "De doelen voor verwijdering door de levenscyclus zijn gewijzigd; opnieuw beoordelen is nodig.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND":
    "Het mediabestand is niet gevonden.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "De media-identiteit botst met de voorgestelde titelmap.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Dit bestand wordt niet verwijderd of hersteld, omdat er geen ingestelde mediahoofdmappen beschikbaar zijn.",
  "error.reason.LIBRARY_NAME_REQUIRED": "Een bibliotheeknaam is vereist.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Er zijn geen ingestelde hoofdmappen beschikbaar voor veilig verwijderen.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Deze titel heeft bestanden, dus de bibliotheeknummering wijzigt alleen samen met de hernoeming die ze verplaatst.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Deze openstaande import wacht niet op een keuze voor de bibliotheeknummering.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Sommige bestanden kunnen niet naar de nieuwe nummering worden verplaatst, dus die is niet gewijzigd.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "De afleveringsindeling voor deze nummering kon niet worden opgeslagen, dus de nummering en de bestanden zijn gelaten zoals ze waren.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "De nummering is gewijzigd, maar de afleveringsindeling kon niet worden opgeslagen en de vorige nummering kon niet worden teruggezet. Er zijn geen bestanden verplaatst.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Een of meer gekozen afleveringen horen niet bij de doeltitel.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Alleen gedownloade ondertitels van een aanbieder kunnen op de blokkeerlijst worden gezet.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "De eigen map is niet beschikbaar.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "Het pad mag niet buiten de hoofdmap vallen.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "Het pad of de naamgevingssjabloon bevat een ongeldig padonderdeel; gebruik alleen relatieve, niet-lege onderdelen anders dan . en ..",
  "error.reason.LIBRARY_PATH_INVALID": "Het pad moet absoluut zijn.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY": "Het bibliotheekpad is geen map.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Dit pad wordt niet verwijderd of hersteld, omdat het buiten de ingestelde mediahoofdmappen ligt.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Deze openstaande import wordt al afgehandeld.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "De map van de openstaande import bevat geen bestanden om te koppelen.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "De openstaande import heeft geen bekende titel.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Het bestand van de openstaande import is niet beschikbaar.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "De id van de openstaande import is vereist.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Te veel openstaande imports om in één keer te negeren.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "De openstaande import is niet gevonden.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Het pad van de openstaande import is een map, geen bestand, dus het kan niet aan afleveringen worden gekoppeld; de verouderde titelkoppeling is gewist, dus laad de openstaande imports opnieuw en koppel de map opnieuw aan een titel.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Het pad van de openstaande import ontbreekt of is ongeldig.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Het pad van de openstaande import is geen bestand.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Het pad van de openstaande import is geen bestand of map.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "Het pad van de openstaande import heeft geen bovenliggende map.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Het pad van de openstaande import is niet beschikbaar.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "De openstaande import vereist een expliciete koppeling aan afleveringen.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "Het vastgelegde mediapad heeft geen map.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Het vastgelegde mediapad ligt buiten de map van de titel.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Het vastgelegde ondertitelpad ligt buiten de map van de titel.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Dit bestand wordt niet naar de prullenbak verplaatst, omdat het pad van de prullenbak onveilig is.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "De id van het prullenbakitem is geen geldige ondoorzichtige id.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Dit bestand wordt niet verwijderd of hersteld, omdat het geen gewoon bestand is.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Hernoemen staat uit voor dit mediatype.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Er loopt al een hernoeming voor deze titel.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "De gekozen titelmappen overlappen elkaar.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "Het voorgestelde hernoemingspad ligt buiten de hoofdmap van de bibliotheek.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "De bestanden zijn gewijzigd na het voorbeeld van de hernoeming. Bekijk het voorbeeld opnieuw.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "Het gevraagde facet komt niet overeen met het facet van de titel.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "De bibliotheek is niet gevonden.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "Er zijn geen hoofdmappen ingesteld voor dit mediatype.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Deze hoofdmap wordt al door een andere bibliotheek gebruikt.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Deze hoofdmap kan niet worden gebruikt.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Hoofdmappen moeten uniek zijn binnen een bibliotheek.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "Dezelfde hoofdmap staat er twee keer in. Houd één item per hoofdmap.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "De hoofdmappen die voor verwijdering zijn bevestigd, komen niet meer overeen met wat wordt opgeslagen. Laad de bibliotheek opnieuw en probeer het nogmaals.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Deze opslag zou hoofdmappen verwijderen die niet zijn bevestigd. Laad de bibliotheek opnieuw en controleer de hoofdmappen voordat je opslaat.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Die map is al een hoofdmap van deze bibliotheek. Behoud de bestaande hoofdmap in plaats van hem opnieuw toe te voegen.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Bibliotheken hebben minstens één hoofdmap nodig.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Een titel in een hoofdmap die wordt verwijderd, is bezig met een verplaatsing of verwijdering. Probeer het opnieuw zodra die klaar is.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "Er loopt al een bibliotheekscan.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "De sessie van de bibliotheekscan kan niet worden geannuleerd.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "De map is geen geldige titelgrens om te scannen.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "De sessie van de bibliotheekscan is niet gevonden.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "Een bibliotheekscan wordt niet ondersteund voor dit facet.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "Verwijderen volgens een afgebakend beleid kan geen mappen verwijderen.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "De gekozen map is een ordeningsmap of heeft een gemengde titelindeling; kies de titelmap met de media.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Dit bestand wordt niet verwijderd of hersteld, omdat het een symlink is.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "De naamgevingssjabloon bevat een accolade zonder tegenhanger.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "De naamgevingssjabloon moet een identiteitstoken bevatten.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "De optionele groep in de sjabloon is ongeldig.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED": "Een hernoemsjabloon is vereist.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "De naamgevingssjabloon gebruikt een niet-ondersteund token.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "De titel bestaat al in deze bibliotheek.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "De titelmap is geen map.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "De titelmap overlapt met een andere titel; media worden niet verwijderd.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "Een titelidentiteit is vereist.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "Dubbele titel-id in het hernoemverzoek.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "Een bibliotheekscan per titel wordt alleen ondersteund voor titels met afleveringen.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "De titel heeft geen eigen map.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "De titel heeft geen vastgelegde media.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "Minstens één titel is vereist om te hernoemen.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Niet-gesloten token in de afleveringsmap.",
  "error.reason.LIST_ACCOUNT_DISABLED": "Het account is uitgeschakeld.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "De koppeling met het lijstaccount is niet gevonden.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "Het lijstaccount is niet gevonden.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Toevoegen en zoeken vereisen toestemming om titels te beheren.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Kon het koppelen van het account niet starten.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Wijzigingen bij vertrek vereisen toestemming om titels te beheren.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND":
    "De lijstuitsluiting is niet gevonden.",
  "error.reason.LIST_OWNER_DISABLED":
    "De eigenaar van de lijst is uitgeschakeld.",
  "error.reason.LIST_OWNER_NOT_FOUND":
    "De eigenaar van de lijst is niet gevonden.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Persoonlijke lijsten zijn niet toegestaan voor dit lid.",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "De lijstaanbieder is niet gevonden.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Het account van deze lijst is tijdens het verzoek gewijzigd. Vernieuw de pagina en probeer het opnieuw.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "Het lijstabonnement is niet gevonden.",
  "error.reason.LIST_TITLE_NOT_FOUND": "De titel is niet gevonden.",
  "error.reason.LIST_USER_NOT_FOUND": "De gebruiker is niet gevonden.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "De catalogus kan geen bestand buiten de vastgelegde map van de titel koppelen. Corrigeer eerst de mapkoppeling.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "Het cataloguspad voor deze titel is dubbelzinnig. Corrigeer de mapkoppeling voordat je hem verplaatst.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "Het bevestigde plan bevat geen instructies voor deze titel.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Kon de bestanden niet vergelijken. Controleer of ze leesbaar zijn en probeer het opnieuw; de bron is bewaard.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "De bestemming is tijdens het vergelijken gewijzigd. De bron is bewaard; probeer het opnieuw zodra de bestanden niet meer veranderen.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "De kopie op de bestemming bevat niet meer de inhoud die volgens deze verplaatsing identiek was aan de bron. De bron is bewaard; probeer opnieuw om de bestanden nogmaals te vergelijken.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "De bestemming heeft niet genoeg vrije ruimte voor dit bestand. De bron is bewaard; maak daar ruimte vrij en probeer het opnieuw.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "Het tijdelijke pad op de bestemming wordt bezet door een bestand dat deze verplaatsing niet heeft geschreven. Beide bestanden zijn bewaard; verplaats of verwijder dat bestand en probeer het opnieuw.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer mag dit bestand niet op de bestemming schrijven. De bron is bewaard; controleer de rechten van de map en probeer het opnieuw.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Kies een bestemmingsbibliotheek of -hoofdmap.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "De bestemmingstitel is niet gevonden.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Een bestaand pad is geen gewoon bestand. Los het conflicterende pad op en probeer het opnieuw; de bron is bewaard.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Een bestand is gewijzigd voordat de bron werd opgeruimd. De bron is bewaard; probeer opnieuw om het nogmaals te vergelijken.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Een bestand is gewijzigd terwijl het werd vergeleken. De bron is bewaard; probeer het opnieuw zodra de bestanden niet meer veranderen.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "Het bestand is tijdens het hashen gewijzigd.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "De map is al van een andere titel; kies wisselen of overnemen.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "De map staat niet in een hoofdmap van deze bibliotheek.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "De map is niet van een andere titel, dus deze oplossing is niet van toepassing.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "De map is een hoofdmap van de bibliotheek, geen titelmap.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "Een mappad is vereist.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Het aanvullen van volledige hashes loopt al.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Het aanvullen van volledige hashes is geannuleerd.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "De bibliotheek is niet gevonden.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "De hoofdmap van de bibliotheek is niet gevonden.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "Het samenvoegen van deze titels is geblokkeerd.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "De samenvoeging heeft geen geldige identiteitskoppeling.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Meer dan één catalogusrecord zou naar hetzelfde pad wijzen. Los dat catalogusconflict op voordat je de handmatige verplaatsing bevestigt.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "De locatiebewerking is niet gevonden.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "De bronbibliotheken van de locatiebewerking zijn niet beschikbaar.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Deze locatiebewerking loopt nog; annuleer hem of wacht eerst tot hij stopt.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Een locatiebewerking heeft deze items momenteel in gebruik.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "De map mag geen onderdelen . of .. bevatten.",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Het pad is niet gevonden.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "De gekozen map verwijst naar een plek buiten de hoofdmap van de bibliotheek.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "De vastgelegde map van de titel is een hoofdmap van de bibliotheek, geen map om te wisselen; neem de map in plaats daarvan over.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING": "Er loopt al een herstel.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "Het herstel is al vastgelegd; een ontbrekend ontvangstbewijs kan geen nieuwe kopie toestaan.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "De limiet voor het zoeken naar inhoud is bereikt.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Geen van de bovenliggende mappen van de herstelbestemming bestaat.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "De herstelbestemming is geen geldige titelmap.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "De bestemming is gewijzigd tijdens het zoeken naar inhoud.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "De bestemming kon niet worden geclaimd; de originele en klaargezette bestanden zijn bewaard.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "De inhoud van de bestemming komt niet overeen; beide bestanden zijn bewaard.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Meerdere bestemmingsbestanden komen overeen met de hash van de ontbrekende bron.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Geen enkel bestemmingsbestand komt overeen met de hash van de volledige inhoud van de ontbrekende bron.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Meer dan één bestemmingsbestand heeft de naam en grootte van de ontbrekende bron.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Geen enkel bestemmingsbestand heeft de naam en grootte van de ontbrekende bron.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "De limiet voor de inventaris van de gegenereerde bestemming is overschreden.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Het herstelplan heeft geen bestemming.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "De bestemming ligt buiten de bibliotheek van de titel.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Een andere titel is eigenaar van een overlappende bestemmingsmap.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "De bovenliggende map van de herstelbestemming is geen map.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "De bestemming heeft geen bovenliggende map.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Bestemmingen van herstelbestanden botsen of vallen buiten de titelmap.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Een bestemming is al gekoppeld aan een ander mediarecord.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Geen bewezen bestemmingshoofdmap.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "Geen bewezen bestemming.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "De gegenereerde bestemming bevat niet-gerelateerde inhoud; het eigendom blijft onopgelost.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "Herstel volgt geen paden met puntsegmenten.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "De bestandssysteemidentiteit is niet beschikbaar.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "De bestandssysteemidentiteit wordt niet ondersteund.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Het herstelbestand staat niet in het opgeslagen plan.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Een andere titel volgt een bron- of bestemmingsbestand.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "De limiet voor het zoeken naar mappen is bereikt; geen automatisch herstel.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Meerdere mappen identificeren deze titel.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "De exacte mapidentiteit is gewijzigd; het eigendom blijft onopgelost.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Geen enkele map met media of exacte ID bewijst het eigendom.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "De identiteit van de gevolgde map spreekt de titel tegen.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED":
    "Volledige hash ontbreekt.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "De gegenereerde bestemming is niet de vastgelegde map van dit herstel.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "De gegenereerde bestemming is geen map.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "De gegenereerde bestemming bestaat al zonder bewijs van eigendom.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Het bewijs voor de mapidentiteit is tegenstrijdig.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Het sidecarbestand met de identiteit wordt niet ondersteund of is te groot.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "Herstel vereist een onafhankelijke kopie op de bestemming, geen hardlink.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "De media staan niet los in de beschadigde bovenliggende map.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "De media hebben geen bovenliggende map.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "Herstel vereist een absoluut pad van het eigen bestandssysteem.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "Het eigendom van de titel is gewijzigd; de originelen zijn bewaard.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Het herstelpad is niet beschikbaar.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "Het herstelplan is niet gevonden.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Niet-ondersteund herstelplan.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "De herstelbestemming overlapt met de ingestelde prullenbakopslag.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "Herstel vereist een gewoon bestand.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "Herstel volgt geen reparsepunten.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "De hoofdmappen van de bibliotheek zijn gewijzigd; het herstel heeft een nieuw plan nodig.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "De bibliotheek van de titel heeft geen ingestelde hoofdmappen.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "Het eigendom van de titel is geen geval van een beschadigde hoofdmap.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "De bibliotheekmap voor dit herstel is niet meer ingesteld.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "De gekozen hoofdmap is niet gevonden.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "De gekozen hoofdmap ligt niet onder de beschadigde bovenliggende map.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Zowel de bron als de bestemming ontbreken.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "De bron is tijdens het verifiëren gewijzigd.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "De ontbrekende bron heeft geen bewijs van de volledige inhoud.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "De bestandsnaam van de bron is niet beschikbaar.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "De ontbrekende bron heeft geen bevestigde volledige hash.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "De gevolgde bron staat niet in de bewezen map en ook niet los in de beschadigde bovenliggende map.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "De bovenliggende map van de bron is niet beschikbaar.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "Herstel volgt geen symbolische koppelingen.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "De titel is tijdens het herstel gewijzigd; de oorspronkelijke koppelingen zijn bewaard.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND":
    "De titel is niet gevonden.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "De gevolgde media zijn gewijzigd; de originelen zijn bewaard.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "Het gerelateerde mediabestand kon niet worden overgezet. De bijbehorende bestanden zijn bewaard.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "Het overzetten van gerelateerde media is onderbroken. De bron is bewaard.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "Een verplaatsing van een hoofdmap beslaat één bibliotheek; kies een bestemmingsbibliotheek voor een selectie die er meerdere beslaat.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Kies een nieuw pad voor deze hoofdmap.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Deze hoofdmap is geen ingestelde hoofdmap van de bibliotheek.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "De gekozen map overlapt met de map van een andere titel; er is geen eigendom gewijzigd.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "Deze selectie heeft niets om te verplaatsen.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "Een opruiming heeft de bron opzijgezet om hem van zijn kopie te onderscheiden, en hij kon niet onder zijn eigen naam worden teruggezet. Hij staat nog waar hij opzij is gezet, en er is niets verwijderd.",
  "error.setAsideSourceKeptNamed":
    "Een opruiming heeft de bron opzijgezet om hem van zijn kopie te onderscheiden, en hij kon niet onder zijn eigen naam worden teruggezet. Hij staat op {{leftBehindPath}}, en er is niets verwijderd.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "De bron is gewijzigd vóór het opruimen; hij is bewaard.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "De bron is gewijzigd tijdens het plaatsen van het bestand.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "De bron is tijdens het overzetten gewijzigd. Hij is bewaard; probeer het opnieuw zodra het bestand niet meer verandert.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "De bron of bestemming is gewijzigd vóór het opruimen.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "Bron en bestemming zijn hetzelfde pad.",
  "error.reason.LOCATION_STALE_PLAN":
    "Het plan is gewijzigd. Bekijk het voorbeeld opnieuw.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Deze titel heeft geen map om te wisselen; neem de map in plaats daarvan over.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Selecteer minstens één titel om te verplaatsen.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "Het overgezette bestand moet opnieuw worden geverifieerd voordat het catalogusitem kan worden bijgewerkt.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "De verificatie van het overgezette bestand is nog niet klaar. Het catalogusitem is ongewijzigd gelaten.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "Van een koppeling op de bestemming kon niet worden bewezen dat het de bron is, en ze kon niet worden verwijderd, dus ze staat er nog. De bron is bewaard; controleer dat pad voordat je het opnieuw probeert.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "De verificatie van het overgezette bestand is mislukt.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "De bestemming heeft de verificatie niet doorstaan.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Deze regel heeft al acties op je bibliotheek uitgevoerd, en als je hem verwijdert, wordt het overzicht van wat hij deed gewist. Zet hem in plaats daarvan op Uitgeschakeld: de regel stopt meteen en zijn geschiedenis blijft bewaard.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Dubbelzinnige bestandsdekking van de levenscyclus.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "Het aantal kandidaten is gewijzigd. Bekijk het huidige aantal voordat je inschakelt.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "Verwijderen van onderliggende items vereist een aflevering of seizoen.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Deze regel volgt momenteel titels, en als je hem verwijdert, verdwijnen die spoorloos. Zet hem in plaats daarvan op Uitgeschakeld, of wis eerst de kandidaten.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles heeft een incompatibele Unmonitor-voorwaarde.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles vereist een eerdere Unmonitor-stap.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "De levenscyclusuitsluiting is niet gevonden.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Een verplicht veld is leeg.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "Het bestandseigendom voor de levenscyclus is gewijzigd.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "De bestandsdoelen van de levenscyclus zijn gewijzigd; een nieuwe beoordeling is nodig.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "De wachttijd moet nul of meer dagen zijn.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "De wachttijd mag hoogstens 3650 dagen (tien jaar) zijn.",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Films hebben geen afleveringsoverzicht.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Deze regel leest gegevens over specifieke personen, dus opslaan vereist toestemming om rechten te beheren. Vraag een beheerder om hem op te slaan, of herschrijf de regel zonder die gegevens.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "Een voorbeeld accepteert hoogstens 50 titels.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "Een voorbeeld vereist tussen één en vijftig onderwerpen.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Het onderwerp van het voorbeeld ontbreekt, ligt buiten de bibliotheken van de regel of hoort niet bij de gekozen titels en het bereik.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "De regel is tijdens het bevestigen gewijzigd; bekijk hem opnieuw voordat je verwijderen inschakelt.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "De regelconfiguratie moet opnieuw worden bekeken voordat je verwijderen inschakelt; open de bevestiging opnieuw.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "Het beoordelen van de regel is mislukt.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "De levenscyclusregel kon niet worden gecompileerd.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "De set levenscyclusregels is niet gevonden.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Deze regel wordt met Scryer meegeleverd en kan niet worden bewerkt. Je kunt hem bekijken en zijn status wijzigen.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Deze regel wordt met Scryer meegeleverd en kan niet worden verwijderd. Zet hem in plaats daarvan op Uitgeschakeld.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Deze regel wordt met Scryer meegeleverd en kan niet worden hernoemd.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "De bron van de levenscyclusregel is ongeldig.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "De actie van deze regel verandert nooit iets, dus hij kan alleen als proefrun draaien.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "De validatie van de regel is mislukt.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "De parameters van een stap in de levenscyclusreeks zijn ongeldig.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "De id van het levenscyclusonderwerp is vereist.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Ongeldig soort levenscyclusonderwerp.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "Het levenscyclusonderwerp is niet gevonden of hoort niet meer bij deze titel.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "De identiteit van de kandidaat voor het stoppen met monitoren komt niet overeen met zijn titel.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "Het resultaat van de media-analyse is ongeldig.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Het aantal artwork-workers moet twee of vier zijn.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "De JPEG-encoder voor de cache gaf ongeldige AVIF terug.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "De gecachte afbeelding is geen JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Kon de gecachte JPEG niet decoderen.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Ongeldige grootte of doelbreedte van de gecachte JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Niet-ondersteund soort gecachte JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "De gecachte JPEG overschrijdt de limiet voor de brongrootte.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "De verlenging van de claim moet in de toekomst liggen.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "De verlenging van de claim moet een lopende eindige lease verlengen.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND":
    "De collectie kon niet worden gevonden.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Minstens één collectieveld moet worden opgegeven.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "De bestemmingsbibliotheek kon niet worden gevonden.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "De schijfanalyse moet worden beoordeeld voordat afleveringen beschikbaar kunnen worden gemaakt.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Afleveringskoppelingen voor een schijf vereisen een ISO-image.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Dubbele afleveringskoppeling voor de schijf.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Ongeldige of onvolledige afleveringskoppeling voor de schijf.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "De limiet voor afleveringskoppelingen voor de schijf is overschreden.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "De aflevering van de schijf hoort bij een andere titel of bestaat niet meer.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "Een schijfselectie vereist een ISO-image.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "De speelduur van een schijftitel is onwaarschijnlijk voor de aflevering waaraan hij is gekoppeld.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Elke aflevering en elke afzonderlijke afspeeltitel mag maar in één koppeling voorkomen.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Afleveringskoppelingen vereisen een serietitel.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND":
    "De aflevering kon niet worden gevonden.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Minstens één afleveringsveld moet worden opgegeven.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Externe id's zijn al aan meerdere titels gekoppeld.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "De facetbibliotheek kon niet worden gevonden.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "Het mediabestand is niet gevonden.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "Het eigendom van het mediabestand is gewijzigd.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "Kon de afbeelding niet decoderen.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "De afmetingen van de afbeelding mogen niet nul zijn.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Deze afbeelding heeft meer pixels dan artwork mag hebben.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Kon het afbeeldingsformaat niet bepalen.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Niet-ondersteund afbeeldingsformaat.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "De image bevat geen herkende schijftitels.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "De bytes van het antwoord van de afbeeldingsproxy komen niet overeen met het inhoudstype van de afbeelding.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Niet-ondersteund inhoudstype van de afbeeldingsproxy.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "Het antwoord van de afbeeldingsproxy is te groot.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Niet-goedgekeurde bron voor de afbeeldingsproxy.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "De afbeeldingsbron heeft de validatie als openbare HTTP-URL niet doorstaan.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND":
    "De bibliotheek kon niet worden gevonden.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Het bibliotheekpad moet een map zijn.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "Fout in het bibliotheekpad.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Deze hoofdmap van de bibliotheek is al ingesteld.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "De hoofdmap van de bibliotheek kon niet worden gevonden.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Die map is al een hoofdmap van deze bibliotheek. Behoud de bestaande hoofdmap in plaats van hem opnieuw toe te voegen.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "Het pad van een hoofdmap van de bibliotheek mag niet leeg zijn.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "De hoofdmap van de bibliotheek kan niet worden verwijderd zolang titels ernaar verwijzen.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "De levenscyclusclaim is niet meer actief.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND":
    "Het lijstaccount kon niet worden gevonden.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "De lijstuitsluiting kon niet worden gevonden.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "De filmselectie van de lijst ontbreekt.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "Het lijstabonnement kon niet worden gevonden.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "De locatiebewerking kon niet worden gevonden.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Een gekoppelde schijftitel heeft een onvolledige of niet-ondersteunde analyse.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Een gekoppelde schijftitel heeft geen vastgestelde speelduur.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Een gekoppelde schijftitel bestaat niet meer; controleer de koppeling.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "De gekoppelde aflevering hoort niet bij deze titel.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Koppel elke volledige schijftitel aan één aflevering; gecombineerde afleveringen vereisen afzonderlijk samengestelde afspeeltitels.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "Er zijn hoogstens 16 zoektalen toegestaan.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "De gekozen film heeft geen ondersteunde identiteit.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Native diagnostiek is niet in dit doel meegecompileerd.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Ongeldige numerieke identiteit van de schijftitel.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "De openstaande import kon niet voor de titel worden opgelost.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "De verbindings-id van de afspeelkoppeling komt niet overeen met het opslagdoel.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Het herstel is geannuleerd voordat de catalogus werd vastgelegd; de oorspronkelijke koppelingen zijn bewaard.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "De limiet voor catalogusbewijs bij herstel is overschreden; er is niets gewijzigd.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "De identiteit van het herstel is gewijzigd.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "De media zijn tijdens het herstel gewijzigd.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "Het herstel kan in de huidige status niet opnieuw worden gepland.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Ongeldige herstelbewerking.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "De herstelbewerking kon niet worden gevonden.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "Het herstelplan is gewijzigd of blijft onopgelost.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING":
    "De hoofdmap voor het herstel ontbreekt.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "De limiet voor klaarzetbewijs bij herstel is overschreden.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "De hersteltitel kon niet worden gevonden.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "Herstel vereist overeenkomende volledige verificatiebewijzen.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "Het herstelbestand heeft geen blijvend verificatiebewijs.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Het geregistreerde mediapad is vóór de inspectie gewijzigd.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Een doelpad voor het hernoemen is vereist voor verplaatsacties.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "De gevraagde schijftitel kon niet worden vastgesteld; controleer de inspectiestatus.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "De gevraagde schijftitel bestaat niet.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "Geavanceerde monitoring geldt alleen voor series en anime.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "De titel van de aanvraag is tijdens de goedkeuring gewijzigd; probeer het opnieuw.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "De naam van het goedgekeurde kwaliteitsprofiel is vereist.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Een goedgekeurd kwaliteitsprofiel is vereist.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "De verlenging van de claim moet een eindige lease tot in de toekomst verlengen.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Deze media-aanvraag is niet van jou.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Externe id's zijn aan meerdere titels gekoppeld.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED":
    "De id van de media-aanvraag is vereist.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Het facet van de bibliotheek komt niet overeen met het facet van de gevraagde media.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND":
    "De bibliotheek is niet gevonden.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "De levenscyclusclaim is niet gevonden.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "Een goedkeuring voor een lijstfilm moet de gekozen film behouden.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "Een aanvraag voor een lijstfilm moet de gekozen film behouden.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Mediaaanvragen moeten een doorzoekbare SMG-identificatie bevatten.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "Geavanceerde monitoring vereist minstens één seizoen of seriefilm.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG heeft geen metadata voor deze film teruggegeven.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Alleen een afgewezen media-aanvraag kan worden heropend.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND":
    "De aanvraag kon niet worden gevonden.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING": "De aanvraag staat niet meer open.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "De media-aanvraag staat niet meer open.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Alleen een afgewezen media-aanvraag kan worden heropend.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "De id van het kwaliteitsprofiel is vereist.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Het gekozen kwaliteitsprofiel is onbekend.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "Een reden voor het vrijgeven is vereist.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "Het gevraagde kwaliteitsprofiel is niet toegestaan voor deze bibliotheek.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "Het monitortype van de aanvraag wordt niet ondersteund.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "De titel van de aanvraag is vereist.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "De media-aanvraag is niet gevonden.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "De media-aanvraag staat niet meer open.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "De titel bestaat al in de doelbibliotheek.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "De titel wordt gewijzigd; probeer de goedkeuring opnieuw.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "De titel is tijdens de goedkeuring gewijzigd; probeer het opnieuw.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "De titel is niet gevonden.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "De batchgrootte moet groter dan 0 zijn.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Een zoektaal is onbekend; kies een taal uit de zoektaalkiezer.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED":
    "De gekozen hoofdmap is gewijzigd.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "De koppeling tussen serie en film kon niet worden gevonden.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Accounts kunnen alleen worden gekozen van een Jellyfin- of Emby-server; Plex-accounts worden gekoppeld door met Plex in te loggen.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "De basis-URL van de mediaserver moet een HTTP- of HTTPS-URL zijn.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "De basis-URL van de mediaserver mag geen query of fragment bevatten.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "De basis-URL van de mediaserver is vereist.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Zowel de gebruikersnaam als het wachtwoord van de Emby-beheerder is vereist.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Zowel de gebruikersnaam als het wachtwoord van de Jellyfin-beheerder is vereist.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "De aanbieder van een verbinding met gekoppelde accounts kan niet worden gewijzigd.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Het wijzigen van een Emby-server-URL vereist een opgeslagen API-sleutel.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Kies een Emby-API-sleutel of lokale beheerdersinloggegevens, niet allebei.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Kies een Jellyfin-API-sleutel of Jellyfin-beheerdersinloggegevens, niet allebei.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "De id van de mediaserververbinding is vereist.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "De serververbinding kon niet worden gevonden.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "Gekoppelde accounts verwijzen naar de mediaserververbinding; schakel haar in plaats daarvan uit.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "Meldingskanalen verwijzen naar de mediaserververbinding; schakel haar in plaats daarvan uit.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Zoek en selecteer een Plex-server voordat je inloggen, koppelen of automatisch toevoegen inschakelt.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Een Emby-API-sleutel is vereist.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "De Emby-avatar is niet gevonden.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "De Emby-verbinding heeft geen geverifieerde serveridentiteit.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "De Emby-verbinding vereist een geverifieerde API-sleutel voor de integratie.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "De Emby-verbindingstest vereist een opgeslagen API-sleutel voor de integratie.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "De installatie van Emby Connect accepteert geen geplakte API-sleutel of lokale beheerdersinloggegevens.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Inloggen met Emby Connect vereist een geverifieerde serveridentiteit.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Het Emby Connect-wachtwoord is vereist.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Inloggen met Emby Connect is uitgeschakeld voor deze verbinding.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "De Emby Connect-test vereist een Emby-verbinding.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "De gebruikersnaam of het e-mailadres voor Emby Connect is vereist.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "De identiteit van de Emby-server komt niet overeen met de opgeslagen verbinding.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Het ophalen van Emby-gebruikers vereist een Emby-verbinding.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Het ophalen van Emby-gebruikers vereist een opgeslagen API-sleutel voor de integratie.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Een ingeschakelde Emby-verbinding moet een geverifieerde API-sleutel behouden.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND":
    "De aflevering is niet gevonden.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "De externe URL van de mediaserver mag geen inloggegevens bevatten.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "De externe URL van de mediaserver moet een HTTP- of HTTPS-URL zijn.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "De externe URL van de mediaserver mag geen query of fragment bevatten.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Het ophalen van Jellyfin-gebruikers vereist een Jellyfin-verbinding.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Het ophalen van Jellyfin-gebruikers vereist een opgeslagen API-sleutel; sla een API-sleutel op om Jellyfin-gebruikers te laden.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "De lokale Emby-installatie accepteert geen Emby Connect-inloggegevens.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Padkoppelingen van de mediaserver moeten unieke bronpaden hebben.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Het Plex-account heeft geen toegang tot de gekozen server.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex gaf geen toegankelijke servers terug voor dat account.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "De identiteit van de gekozen Emby Connect-server komt niet overeen met de bereikbare server.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "De gekozen Plex-server is niet teruggegeven door de Plex-zoekfunctie.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Selecteer een Emby Connect-server.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Selecteer een Plex-server voordat je deze verbinding opslaat.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Log in met Plex voordat je een Plex-server selecteert.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Log in met Plex om deze verbinding te testen.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "De mediabron is tijdens de inspectie gewijzigd.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "De mediabron of selectie is tijdens de inspectie gewijzigd; vernieuw en probeer het opnieuw.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "De mediabron of selectie is tijdens het koppelen gewijzigd; vernieuw en probeer het opnieuw.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Het facet van een titel wijzigen wordt niet ondersteund, omdat titels niet tussen bibliotheken kunnen verhuizen.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Niet-ondersteund inhoudstype van de titelafbeelding.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "De host van de titelafbeelding is geen goedgekeurde artworkaanbieder.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Doorverwijzingen voor titelafbeeldingen zijn niet toegestaan.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "De titelafbeelding is groter dan de toegestane maximale grootte.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "De URL van de titelafbeelding mag geen inloggegevens bevatten.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "De URL van de titelafbeelding mag niet leeg zijn.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "De URL van de titelafbeelding moet een host bevatten.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID":
    "Ongeldige URL van de titelafbeelding.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "De URL van de titelafbeelding moet http of https gebruiken.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "De gekozen titels kunnen niet worden samengevoegd.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "De titelnaam mag niet leeg zijn.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "De titelslug verwijst naar meerdere titels.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "De titel heeft zijn tag-limiet bereikt.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND":
    "De titeltag kon niet worden gevonden.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Minstens één titelveld moet worden opgegeven.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Een overdracht heeft zowel een bestemmingsbibliotheek als een bestemmingshoofdmap nodig.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "Er is geen videostream gevonden in de gekozen media.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Meldingskanalen kunnen niet naar mediaserververbindingen verwijzen.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "Het meldingskanaal is uitgeschakeld.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "De aanbieder van de mediaserververbinding van het meldingskanaal komt niet overeen met het kanaaltype.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "De kanaalnaam mag niet leeg zijn.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND":
    "Het kanaal kon niet worden gevonden.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Ongeldig kanaaltype.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "De meldingsconfiguratie moet een JSON-object zijn.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "Op dit type meldingsgebeurtenis kun je je niet abonneren.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Onbekend type meldingsgebeurtenis.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "De mediaserververbinding is uitgeschakeld.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "De mediaserververbinding is niet gevonden.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Meldingsaanbieders voor mediaservers moeten via mediaserververbindingen worden aangesproken.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Meldingsdoelen voor mediaservers moeten in Mediaservers worden beheerd.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "De mediaserveraanbieder is ongeldig.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "De basis-URL van de Plex-mediaserver is ongeldig.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Geen enkele geïnstalleerde meldingsplugin ondersteunt dit kanaaltype.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Deze meldingsaanbieder ondersteunt een van de gekozen gebeurtenissen niet.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Deze meldingsaanbieder ondersteunt geen testmeldingen.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "Bij deze meldingsaanbieder ontbreekt een verplichte instelling.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Deze meldingsaanbieder is niet beschikbaar.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "Het abonnement kon niet worden gevonden.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "Het doel van het meldingsabonnement is vereist.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Voor dit soort doel is een id van het meldingsdoel vereist.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Ongeldig soort meldingsdoel.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Het soort meldingsdoel is vereist wanneer een doel-id is opgegeven.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Een autorisatiecode zonder authenticatie is niet meer toegestaan.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "Een refresh-grant zonder authenticatie is niet meer toegestaan.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "De binding van de autorisatiecode komt niet overeen.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "De autorisatiecode is verlopen of al gebruikt.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "De autorisatiecode is ongeldig.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "De sessie van de autorisatiecode is niet meer geldig.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "De autorisatiecode is niet meer geldig.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "De OAuth-client is uitgeschakeld of niet beschikbaar.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "De weergavenaam van de OAuth-client is vereist.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "De weergavenaam van de OAuth-client mag niet langer zijn dan 120 tekens.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "De OAuth-client is niet gevonden.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Onbekende OAuth-client.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "De parameter code_challenge moet een geldige S256-waarde in base64url zijn.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "De parameter code_challenge_method moet S256 zijn.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "De parameter code_verifier moet uit 43 tot 128 niet-gereserveerde tekens volgens RFC 7636 bestaan.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Aangepaste OAuth-redirect-URI's moeten absolute HTTPS-URL's zonder inloggegevens zijn.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "De OAuth-grant is ingetrokken of niet beschikbaar.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "Het gevraagde autorisatiebereik wordt niet ondersteund.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Meer dan één Jellyfin-verbinding komt overeen. Kies een verbinding.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED":
    "De PKCE-verificatie is mislukt.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "OAuth-redirect-URI's moeten uniek zijn.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "De parameter redirect_uri mag geen fragment bevatten.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID": "Ongeldige OAuth-redirect-URI.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Deze redirect_uri is niet toegestaan voor deze OAuth-client.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "Minstens één OAuth-redirect-URI is vereist.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "De client van het refreshtoken komt niet overeen.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "Het refreshtoken is ongeldig.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED": "Het refreshtoken is hergebruikt.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED":
    "Het refreshtoken is ingetrokken.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "De sessie van het refreshtoken is niet meer geldig.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "Het OAuth-token is misvormd.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS":
    "De OAuth-gebruiker bestaat niet meer.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "Deze plugin is al geïnstalleerd.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "De plugin heeft al de versie van de gekozen release.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Meerdere ingeschakelde plugins voor het uitpakken van archieven ondersteunen dit formaat. Schakel er een uit in Instellingen → Plugins.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "Het pad van de archiefplugin ligt buiten de toegestane hoofdmap.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "Het pad van de archiefplugin is geen veilig relatief pad.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "Het pluginartefact moet minstens één digest bevatten.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Doorverwijzingen zijn niet toegestaan voor dit pluginartefact.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Een doorverwijzing voor een pluginartefact bevatte geen Location-header.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Een doorverwijzing voor een pluginartefact bevatte een ongeldige Location-header.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Een doorverwijzing voor een pluginartefact bevatte een ongeldige Location-URL.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "De download van het pluginartefact is te vaak doorverwezen.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "Het pluginartefact kon niet worden vertrouwd.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Deze plugin is geblokkeerd op deze versie van Scryer en kan dus niet worden getest.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Brotli-decompressie voor plugins is niet in dit doel meegecompileerd.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Dit is een meegeleverde plugin; verwijder een eventuele gedownloade vervanging voordat je een lokale build uploadt.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Kan deze ingebouwde plugin niet terugzetten, omdat er geen meegeleverde definitie beschikbaar is.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Ingebouwde plugins kunnen niet worden verwijderd; schakel ze in plaats daarvan uit.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "De doorverwijzing van de plugincatalogus bevatte geen artefacten.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "De catalog_version van een doorverwijzing in de plugincatalogus moet groter dan nul zijn.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "De doorverwijzing van de plugincatalogus leverde geen bruikbare catalogus op.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "Ongeldige JSON in de doorverwijzing van de plugincatalogus.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "De doorverwijzing van de plugincatalogus moet minstens één artefact bevatten.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "De doorverwijzing van de plugincatalogus gebruikt een niet-ondersteund schema.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "De plugincatalogus gebruikt een niet-ondersteund schema.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "Ongeldige JSON in plugincatalogus v3.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "De catalogusversie is ongeldig.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "De versie van de plugincatalogus moet groter dan nul zijn.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "De plugin is gewijzigd terwijl de runtime werd voorbereid.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "De instellingen van de downloadclient zijn ongeldig.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "Het goedgekeurde niveau van een communitycatalogusbron moet verified_community zijn.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Een communitycatalogusbron moet precies één plugin publiceren.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "De communitycatalogusbron heeft een andere plugin gepubliceerd dan die waarvoor ze is goedgekeurd.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "De ondertekeningsrepository van de communitycatalogusbron komt niet overeen met de goedgekeurde repository.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "De bronrepository van de communitycatalogusbron komt niet overeen met de goedgekeurde repository.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "Het ondersteuningsniveau van de communitycatalogusbron komt niet overeen met het goedgekeurde niveau.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Een communitycatalogusbron mag geen regelpakketten publiceren.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "De plugincatalogus vermeldt dezelfde id van een communitybron meer dan eens.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Een communitycatalogusbron mag geen geneste communitybronnen publiceren.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "Het ondersteuningsniveau van een communitybron moet verified_community zijn.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "De componentdescriptor wijkt af van de opgeslagen metadata.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "De geïnitialiseerde componentdescriptor wijkt af van de ingebedde metadata.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "Het vervangen van de component heeft de identiteit van de plugin gewijzigd.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "De upgrade van de plugin wordt geblokkeerd door geïnstalleerde componenten.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "De gedecomprimeerde inhoud overschrijdt de maximale grootte.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "De limiet voor de gedecomprimeerde grootte overschrijdt de maximale buffergrootte van dit platform.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "De descriptor-id van de gedownloade plugin komt niet overeen met de registry-id.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "Het digestalgoritme ontbreekt.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "De blake3-digest van het pluginartefact komt niet overeen.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "De digeststring is ongeldig.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "De digestwaarde moet hexadecimaal zijn.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "De digestwaarde ontbreekt.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "Het pluginartefact bevat geen blake3-digest.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "Het plugintype van de gedownloade plugin komt niet overeen met wat de registry verwacht.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "Het providertype van de gedownloade plugin komt niet overeen met wat de registry verwacht.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "De SDK-versie van de gedownloade plugin komt niet overeen met de gekozen release.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "De versie van de gedownloade plugin komt niet overeen met de gekozen release.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Een verplicht veld is leeg.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "De GitHub-eigenaar ontbreekt.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "De GitHub-repository moet een eigenaar en een repo bevatten.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "Ongeldige URL van de GitHub-repository.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "De naam van de GitHub-repo ontbreekt.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "De plugincatalogus vermeldt dezelfde plugin-id meer dan eens.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "De indexerhost is niet toegestaan voor deze instantie.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Ongeldige versie van het geïnstalleerde pakket.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "De instellingendescriptor van de geïnstalleerde plugin is niet beschikbaar.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "De geïnstalleerde versie is ongeldig.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "De opgeslagen descriptor van de plugin is ongeldig.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "De lijstaanbieder leest alleen de eigen lijsten van een lid en heeft het gekoppelde account van dat lid nodig.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "De handmatige plugincatalogus is geen UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "Bij de bron van de handmatige plugincatalogus ontbreekt de GitHub-repository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "Bij de handmatige plugin ontbreekt de bronrepository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Repository's van handmatige plugins moeten op github.com staan.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Een repository van een handmatige plugin moet precies één pluginitem publiceren.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "De repository van de handmatige plugin heeft geen SDK-compatibele release.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "De repository van de handmatige plugin heeft een plugin uit een andere bronrepository gepubliceerd.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "De bestandsnaam voor het uploaden van een handmatige plugin is vereist.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Een handmatige pluginupload moet een .wasm- of .wasm.zst-bestand zijn.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "De inhoud van de handmatige pluginupload is geen geldige base64.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "Een handmatige pluginupload vereist dat je het risico uitdrukkelijk erkent.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "Bij de plugin ontbreekt de opgeslagen descriptor.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "Bij de plugin ontbreekt het opgeslagen WASM-digestalgoritme.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "Bij de plugin ontbreekt de opgeslagen WASM-digestwaarde.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "Bij de plugin ontbreekt de opgeslagen WASM-inhoud.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "Bij het pluginartefact ontbreekt een bruikbare blake3-digest.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Een digest moet een ondersteund formaat <algorithm>:<hex> gebruiken.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "De ingestelde endpoints van de indexer konden niet worden opgezocht.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "Het gekozen Newznab-providerprofiel is ongeldig.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Deze plugin is niet beschikbaar in de plugincatalogus.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "De plugin heeft geen release meer die compatibel is met deze Scryer-versie.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Deze plugin is niet meer geïnstalleerd.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "De officiële NZBgeek-plugin is niet beschikbaar voor de migratie van de ingebouwde indexer.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "De inhoud overschrijdt de maximale grootte.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "De inhoud is te groot om de gedecomprimeerde grootte te valideren.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Dit providertype is gereserveerd voor eigen code.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "De proxyconfiguratie is niet gevonden.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "De proxy is uitgeschakeld voor deze downloadclient.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "De grootte van een artefact van een pluginrelease moet groter dan nul zijn.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Een artefact van een pluginrelease moet wasm_digests bevatten.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "Een pluginrelease heeft dubbele rijen voor artefactvariant en codering.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "Een pluginrelease heeft een ongeldige max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "Een pluginrelease heeft een ongeldige min_scryer_version.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "Een pluginrelease heeft een min_scryer_version die groter is dan de max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Een release moet minstens één artefact bevatten.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "De versie van de pluginrelease is ongeldig.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Een plugin vermeldt dezelfde releaseversie meer dan eens.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "De plugin vraagt de mogelijkheid voor hostprocessen, die is voorbehouden aan officiële plugins.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Een verplichte plugininstelling ontbreekt.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND":
    "Deze plugin is niet geïnstalleerd.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "De catalogus van regelpakketten is tijdens het downloaden gewijzigd.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "Het regelpakket bevat een dubbele regel-id.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "Het regelpakket bevat geen regels.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "Het regelpakket bevat een regel waarin verplichte velden ontbreken.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "Het regelpakket komt niet overeen met de id en versie in de catalogus.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "Het regelpakket heeft een leeg verplicht veld.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "De plugincatalogus vermeldt dezelfde regelpakket-id meer dan eens.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "Een regelpakket heeft een ongeldige min_scryer_version.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND":
    "Het regelpakket is niet gevonden.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "Het regelpakket heeft geen compatibel artefact.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Een release van een regelpakket moet rule_pack_digests bevatten.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "Een regelpakket vermeldt dezelfde releaseversie meer dan eens.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Het gekozen artefact van het regelpakket heeft een niet-ondersteunde codering.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "Het regelpakket gebruikt een niet-ondersteunde schemaversie.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Een plugin heeft een ongeldige sdk_constraint.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "Het gekozen artefact van de plugin heeft niet de grootte die de catalogus vermeldt.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "Het gekozen artefact van de plugin is te groot om te valideren.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "Het gekozen artefact van de plugin heeft een niet-ondersteunde codering.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Onbekende plugininstelling.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Ongeldige waarde voor een plugininstelling.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "Verificatie van pluginhandtekeningen is niet in dit doel meegecompileerd.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "De ondertekeningsrepository van de plugin komt niet overeen met de bronrepository.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "De instellingen van de ondertitelaanbieder moeten een JSON-object zijn.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Bij de ondertitelaanbieder ontbreekt een verplichte hostbinding.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "Het invoerpad voor de ondertitel moet een bestand aanduiden.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "De ondertitelinvoer overschrijdt de groottelimiet.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "De ondertitelinvoer overschrijdt de duurlimiet.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "Het pad voor ondertitelsynchronisatie moet een bestand aanduiden.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "De uitvoer van de plugin voor ondertitelsynchronisatie is geen gewoon bestand.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "De uitvoer van de plugin voor ondertitelsynchronisatie valt buiten de uitvoermap.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "De plugin voor ondertitelsynchronisatie gaf een onverwacht uitvoerpad terug.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "De uitvoer van de ondertitelsynchronisatie overschrijdt de groottelimiet.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Verbinding testen wordt niet ondersteund voor dit clienttype.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Dit plugintype wordt niet ondersteund voor ingebouwde voorbereiding.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Dit plugintype wordt niet ondersteund voor ingebouwd herstel.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Dit plugintype wordt niet ondersteund voor verwijderen tijdens runtime.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Dit plugintype wordt niet ondersteund voor installeren of bijwerken tijdens runtime.",
  "error.reason.PLUGIN_URL_INVALID":
    "De URL is ongeldig; hij moet http of https gebruiken.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "De digest gebruikt een niet-ondersteund algoritme.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "Het WASM-artefact van de plugin is groter dan de limiet van 128 MiB.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Zstd-compressie voor plugins is niet in dit doel meegecompileerd.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Zstd-decompressie voor plugins is niet in dit doel meegecompileerd.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Deze client ondersteunt het downloaden van artefacten niet.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "JPEG-codering voor de cache is niet beschikbaar.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "De categorie mag hoogstens 255 bytes zijn, zonder stuurtekens.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "Het opzoeken van clientroutering wordt niet ondersteund.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Deze analyse ondersteunt geen selectie van schijftitels.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "De indexerconfiguratie is niet gevonden.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "De indexerinstellingen zijn tijdens de validatie gewijzigd; laad opnieuw en probeer het nogmaals.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Meerdere titels gevonden bij het opzoeken op slug.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT": "Selecteer een downloadclient.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Deze analyse ondersteunt geen structurele diagnostiek.",
  "error.reason.QUALITY_FILE_NOT_FOUND":
    "Het gekozen bestand is niet gevonden.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "Het beoordelen van de bestandsscore is mislukt; de vorige beoordeling is behouden.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "De invoer voor de bestandsscore is gewijzigd; vernieuw opnieuw.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND":
    "Het mediabestand is niet gevonden.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND":
    "De mediatitel is niet gevonden.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "Deze scorevernieuwing is van een andere gebruiker.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "De wachtrij voor scorevernieuwing is vol.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "De gebruiker van de scorevernieuwing bestaat niet meer.",
  "error.reason.QUALITY_SEASON_NOT_FOUND":
    "Het gekozen seizoen is niet gevonden.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Selecteer tussen 1 en 1000 bestanden, seizoenen of titels.",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "De gekozen titel is niet gevonden.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "De zoekresultaten zijn verlopen. Zoek opnieuw.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "De releaseselectie kon niet worden geverifieerd. Zoek opnieuw.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Kon de engine voor aanvraagregels niet opbouwen.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "Een verplicht veld is leeg.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Een lease moet 1 tot 3650 dagen (tien jaar) duren, of voor altijd.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Het facet van de bibliotheek komt niet overeen met het facet van de gevraagde media.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND":
    "De bibliotheek is niet gevonden.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "Je mag de beslissing over deze aanvraag niet lezen.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Media-aanvragen moeten externe SMG-identificaties bevatten.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "De id van de media-aanvraag is vereist.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "De media-aanvraag is niet gevonden.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Deze regel leest gegevens over specifieke personen, dus opslaan vereist toestemming om rechten te beheren. Vraag een beheerder om hem op te slaan, of herschrijf de regel zonder die gegevens.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Een aanvraag mag hoogstens 16 tags hebben.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "Het beoordelen van de regel is mislukt.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED":
    "De regel kon niet worden gecompileerd.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "De validatie van de regel is mislukt.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "De voorbeeldbibliotheek is niet gevonden.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "De voorbeeldaanvrager is niet gevonden.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "De set aanvraagregels is niet gevonden.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Een tag mag hoogstens 64 tekens lang zijn.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Een tag bevat een niet-ondersteund teken; gebruik letters, cijfers, '.', '_', '-' of spaties.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "Een tag mag niet leeg zijn.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Een tag mag niet beginnen met het gereserveerde voorvoegsel 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Automatische updates van regelpakketten vereisen een stabiele patch op de geïnstalleerde major/minor-versie.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "De installatie van het meegeleverde regelpakket botste met een andere wijziging.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Het meegeleverde TRaSH-pakket bevat geen sjablonen.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Ongeldig meegeleverd TRaSH-pakket.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Het meegeleverde TRaSH-pakket heeft een niet-ondersteunde identiteit of een niet-ondersteund schema.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Dubbele verouderde taalregels voor dit sjabloon kunnen niet worden overgenomen.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Een gevolgde regel kopiëren vereist dat de bron wordt uitgeschakeld.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Voor het uitschakelen van de oorspronkelijke regel is een regel nodig om van te kopiëren.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Ingeschakelde sjablonen moeten unieke onderdelen van het gekozen pakket zijn.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "Bij het testen van een filmregel kan geen aflevering worden gekozen.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "De aflevering hoort niet bij deze titel.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "De aflevering is niet gevonden.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "Bij het testen van een serie- of animeregel is een aflevering vereist.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Kon de regelengine niet opbouwen.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "De indexertalen zijn te groot voor een scorevoorbeeld.",
  "error.reason.RULE_INPUT_RETIRED":
    "De regel gebruikt een buiten gebruik gesteld invoerveld.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Deze regel wordt beheerd door een gemaksinstelling. Wijzig de instelling in plaats van de regel rechtstreeks te bewerken.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Beheerde taalpakketten van TRaSH Guides gebruiken hun vooraf bepaalde taalbeleid en kunnen niet worden gefilterd.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Beheerde of gevolgde regels moeten worden gekopieerd voordat je ze bewerkt.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "Het mediabestand dekt deze aflevering niet.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Dit mediabestand is niet gevonden bij de titel.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Slechts één ingeschakelde regel mag een exclusieve groep gebruiken.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Dit regelpakket is al geïnstalleerd.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "Het facet van het regelpakket is ongeldig.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "De installatie van het regelpakket botste met een andere wijziging.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "Dubbele sjabloon-id in de prioriteit van het regelpakket.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "De instellingen van het regelpakket verwijzen naar een onbekend of verwijderd sjabloon.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "Dubbele sjabloon-id in het regelpakket.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "Een update van een regelpakket moet een nieuwere versie zijn.",
  "error.reason.RULE_PACK_UP_TO_DATE": "Het regelpakket is al up-to-date.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "De versie of digest van het regelpakket kwam niet overeen met de geverifieerde catalogusrelease.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "Een voorbeeld kan een regel niet tegelijk bewerken en kopiëren.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Een voorbeeld vereist een concept of een opgeslagen regelset.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "Gepubliceerd op moet een tijdstempel in RFC 2822 of RFC 3339 zijn.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "De releasenaam is te groot voor een scorevoorbeeld.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Regels uit dit pakket kunnen niet worden gekopieerd.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Minstens één veld van de regelset moet worden opgegeven.",
  "error.reason.RULE_SET_NOT_FOUND": "De regelset is niet gevonden.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "De regelset wordt niet door een regelpakket gevolgd.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "De grootte in bytes mag niet negatief zijn.",
  "error.reason.RULE_SOURCE_INVALID": "De regelbron is ongeldig.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "De regelbron gebruikt buiten gebruik gestelde velden.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Een opgeslagen mediabestand wordt beoordeeld op zijn eigen grootte en vermeldingsgegevens; invoer voor grootte en vermelding geldt alleen voor een releasenaam.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Een tagfilter geldt alleen voor beheerde regelsets.",
  "error.reason.RULE_TARGETS_PERSON":
    "Aanvraagregels kunnen niet op een persoon zijn gericht.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Het testen van een opgeslagen regel kan geen concept-, bewerk- of kopieercontext bevatten.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Test een releasenaam of een opgeslagen mediabestand, niet allebei.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Een titel en een releasenaam of opgeslagen mediabestand zijn vereist.",
  "error.reason.RULE_TITLE_REQUIRED": "Een titel is vereist.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Deze regel wordt gevolgd door een communitypakket. Wijzig de instellingen via het gevolgde pakket zodat lidmaatschapsrevisies atomisch blijven, of kopieer de regel om de inhoud aan te passen.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Automatische updates van het gevolgde regelpakket zijn uitgeschakeld.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "Het gevolgde regelpakket is gewijzigd; laad opnieuw en probeer het nogmaals.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "Het gevolgde regelpakket is niet gevonden.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "Een gevolgde regel ontbreekt.",
  "error.reason.RULE_VALIDATION_ERROR": "Fout bij het valideren van de regel.",
  "error.reason.RULE_VALIDATION_FAILED":
    "De validatie van de regel is mislukt.",
  "error.reason.RULE_VERSION_INVALID":
    "De versie is geen geldige semantische versie.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE":
    "Stemmen kunnen niet negatief zijn.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID":
    "Het schema van het script is ongeldig.",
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
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "Voor het account is geen wachtwoord ingesteld.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Onbekende claim voor een gebruikersmogelijkheid.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "Admin is uitgeschakeld door SCRYER_DISABLE_DEFAULT_ADMIN; verwijder die instelling en herstart voordat je de standaardbeheerder gebruikt.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "Het beheerderswachtwoord is vereist.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET vereist SCRYER_ADMIN_PASSWORD of SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "De gebruikersnaam van de beheerder is vereist.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN vereist een andere ingeschakelde lokale volledige beheerder met een bruikbaar wachtwoord.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous is gereserveerd voor auditvermelding zonder authenticatie.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "De authenticatiesessie is ongeldig gemaakt.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Deze back-upbundel is versleuteld en vereist een wachtwoord.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Deze back-up bevat iets anders dan bestanden en mappen, dus hij kan niet worden teruggezet.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "De back-upbundel is ongeldig.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "De back-upbundel is niet gevonden.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "Er is niet genoeg vrije schijfruimte om deze back-up uit te pakken voor het terugzetten.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "De back-upbundel wordt nog gemaakt.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "De tabellen van de back-up komen niet overeen met wat deze versie van Scryer kan terugzetten.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Deze back-up bevat meer items dan een Scryer-back-up heeft, dus hij kan niet worden teruggezet.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "Het checksummanifest van de back-up is onvolledig.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Een checksum van de back-up komt niet overeen.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "De back-up kon niet worden gemaakt.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Onbekend onderwerp van de back-updownload.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "De bestandsnaam in het downloadtoken van de back-up komt niet overeen met het verzoek.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Ongeldig downloadtoken voor de back-up.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Ongeldig soort downloadtoken voor de back-up.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Het onderwerp van het downloadtoken van de back-up komt niet overeen met de gebruiker.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Het onderwerp van het downloadtoken van de back-up is leeg.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "De versleutelingsmetadata van de back-up zijn ongeldig.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "Een back-upexport vereist een ingestelde hoofdsleutel voor versleuteling.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "Een back-upexport vereist een niet-leeg wachtwoord.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Ongeldige bestandsnaam van de back-up.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Deze versie van het back-upformaat wordt niet ondersteund.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "Het back-upmanifest is ongeldig.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "Het back-upmanifest ontbreekt.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "De back-upmetadata zijn niet gevonden.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Het pad van een back-updeel valt buiten de hoofdmap van de bundel.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Het pad van een back-updeel moet een gewoon bestand zijn.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Het pad van een back-updeel is onleesbaar.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Een back-upwachtwoord is vereist voor volledige back-ups.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "De geheimen in de back-up zijn ongeldig.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "De geheimen in de back-up ontbreken.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "De opstartbeheerder heeft geen bruikbare inloggegevens.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Een nieuwe opstartbeheerder vereist SCRYER_ADMIN_PASSWORD of SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Kan de inlogstatus van de huidige gebruiker niet wijzigen.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Kan admin niet aanmaken zolang SCRYER_DISABLE_DEFAULT_ADMIN true is.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Kan de huidige gebruiker niet verwijderen.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Kan de standaardbeheerder niet verwijderen; schakel in plaats daarvan het inloggen uit.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Kan de laatste volledige beheerder niet verwijderen.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Kan de laatste volledige beheerder niet degraderen.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Kan admin niet uitschakelen zonder een andere bruikbare beheerder.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Kan de laatste bruikbare volledige beheerder niet uitschakelen.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Kan admin niet inrichten of selecteren zolang SCRYER_DISABLE_DEFAULT_ADMIN true is.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Je kunt je eigen toegang tot gebruikersbeheer of rechtenbeheer niet verwijderen.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Je kunt je eigen authenticatiefactoren niet resetten.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Kan de ondertekeningssleutel voor back-updownloads van deze gebruiker niet bepalen.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Kan de ondertekeningssleutel voor releasekandidaten van deze gebruiker niet bepalen.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Deze inlogverbinding is uitgeschakeld.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Deze inlogverbinding is niet ingesteld voor extern inloggen.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Kon geen Scryer-gebruikersnaam toewijzen aan het externe account.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Ongeldige inloggegevens.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE":
    "Inloggegevens niet beschikbaar.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "Het huidige wachtwoord is onjuist.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "Ongeldig huidig wachtwoord.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "Het huidige wachtwoord is vereist.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Het huidige wachtwoord is vereist om je opnieuw te verifiëren.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "De vindbare passkey is tijdens de authenticatie gewijzigd.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "De vindbare passkey hoort niet bij de gevonden gebruiker.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "De vindbare passkey is niet gevonden.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Het Emby-account is al gekoppeld of uitgenodigd.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "De Emby-verbinding heeft geen geverifieerde serveridentiteit.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Inloggen met Emby Connect is uitgeschakeld voor deze verbinding.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby-uitnodigingen vereisen een opgeslagen API-sleutel voor de integratie.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Voor Emby-uitnodigingen moet je een Emby-gebruiker uit de kiezer selecteren.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Inloggen met Emby is mislukt.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "De header van de versleutelde back-up is afgekapt.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "De metadataheader van de versleutelde back-up is afgekapt.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "De metadata van de versleutelde back-up zijn afgekapt.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "De lengte van de inhoud van de versleutelde back-up is ongeldig.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "De lengte van de inhoud van de versleutelde back-up is afgekapt.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "De inhoud van de versleutelde back-up is afgekapt of ongeldig.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Deze versie van de versleutelde back-up wordt niet ondersteund.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Extern beheerde gebruikers kunnen geen Scryer-wachtwoord instellen.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "Het externe account is uitgeschakeld.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "Het externe account is uitgeschakeld en moet door een beheerder worden hersteld.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Het externe account is niet gevonden.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "Het externe account is niet uitgenodigd.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Kon de volgende back-updag niet berekenen.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Kon de back-upbundel niet ontsleutelen: verkeerd wachtwoord of beschadigde gegevens.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Kon de versleutelingssleutel van de back-up niet uit het wachtwoord afleiden.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Kon de authenticatie met een vindbare passkey niet voltooien.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Kon de passkey-authenticatie niet voltooien.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Kon de registratie van de passkey niet voltooien.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Kon de authenticatie met een vindbare passkey niet identificeren.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Kon de ingestelde lokale back-uptijd niet bepalen.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Kon de authenticatie met een vindbare passkey niet starten.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Kon de passkey-authenticatie niet starten.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Kon de registratie van de passkey niet starten.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Het Jellyfin-account is al gekoppeld of uitgenodigd.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "De autorisatie van de Jellyfin-verbinding is gewijzigd.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "De Jellyfin-verbinding is niet beschikbaar.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Ongeldige Jellyfin-inloggegevens.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Voor Jellyfin-uitnodigingen moet je een Jellyfin-gebruiker uit de kiezer selecteren.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Jellyfin-uitnodigingen vereisen een opgeslagen Jellyfin-API-sleutel zodat Scryer de onveranderlijke gebruikers-id kan bepalen.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "De autorisatie van de Jellyfin-koppeling is gewijzigd.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "De Jellyfin-gebruikers-id is ongeldig.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "De verificatie van de Jellyfin-gebruiker is mislukt.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Je kunt de laatste externe login niet ontkoppelen zonder lokaal wachtwoord of passkey.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "De challenge voor de inlogverificatie is al gebruikt.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "De challenge voor de inlogverificatie is verlopen.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "De challenge voor de inlogverificatie is ongeldig gemaakt.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "De challenge voor de inlogverificatie is niet beschikbaar.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "De gebruiker voor de inlogverificatie is niet beschikbaar.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Misvormd downloadtoken voor de back-up.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Misvormd token.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Er loopt al een handmatige back-up.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "Het nieuwe wachtwoord moet verschillen van het tijdelijke wachtwoord.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Deze inlogaanbieder is niet ingeschakeld voor dit gebruik.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "De OAuth-client is niet beschikbaar.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "De OAuth-grant komt niet in aanmerking voor koppeling met Jellyfin.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth-tokens kunnen geen gebruikersmogelijkheden bevatten.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth-tokens kunnen geen apprechten bevatten.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Ongeldige claims in het OAuth-token.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "Passkey-authenticatie is niet ingesteld.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Ongeldige inhoud van het antwoord op de passkey-authenticatie.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "Passkey-authenticatie is niet beschikbaar zolang formulierlogin is uitgeschakeld.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "De passkey-challenge hoort niet bij de huidige gebruiker.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "De passkey-challenge hoort niet bij deze inlogverificatie.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "De passkey-challenge is verlopen.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "De passkey-challenge is niet aan een gebruiker gebonden.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "De passkey-challenge is geen authenticatieceremonie.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "De passkey-challenge is niet gevonden.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "De passkey-challenge is geen registratieceremonie.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "De sessie van de passkey-challenge is ongeldig gemaakt.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "De passkey-challenge heeft een authenticatieceremonie opgeslagen.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "De passkey-challenge heeft een registratieceremonie opgeslagen.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "De passkey-challenge heeft een onverwacht authenticatiedoel.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "De passkey-challenge heeft een onverwacht registratiedoel.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "De passkey is tijdens de authenticatie gewijzigd.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "De passkey hoort niet bij de gebruiker van de challenge.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "De passkey hoort niet bij deze inlogverificatie.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Er is al een passkey met deze id geregistreerd.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "De passkey is niet gevonden.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "De passkey-factor is niet meer beschikbaar.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "De challenge voor opnieuw verifiëren met een passkey is van een andere gebruiker.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Opnieuw verifiëren met een passkey is niet beschikbaar voor dit account.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Ongeldige inhoud van het antwoord op de passkey-registratie.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Ongeldige claims in het token voor het wijzigen van het wachtwoord.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Niet-ondersteunde versie van de wachtwoordhash.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "Het wachtwoord moet minstens {{minLength}} tekens lang zijn.",
  "error.passwordLengthRequirement":
    "Het wachtwoord voldoet niet aan de ingestelde lengte-eis.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Opnieuw verifiëren met een wachtwoord is niet beschikbaar voor dit account.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Een wachtwoord is vereist.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Het Plex-account is al gekoppeld of uitgenodigd.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Voor Plex-uitnodigingen moet je een Plex-gebruiker uit de kiezer selecteren.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Plex-uitnodigingen vereisen een opgeslagen Plex-token zodat Scryer de onveranderlijke gebruikers-id kan bepalen.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Je moet een Plex-server zoeken voordat je Plex voor authenticatie gebruikt.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "De voorbereide back-upmap bevat een niet-ondersteund item.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "Het inloggen van recovery-admin wordt door de omgeving beheerd.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "De herstelbeheerder wordt extern beheerd en kan niet worden hersteld voor lokaal inloggen.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "De releasekandidaat is verlopen; zoek opnieuw.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Het token van de releasekandidaat heeft een leeg bereik voor de afleveringsset.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Ongeldig soort token voor de releasekandidaat.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Bij het token van de releasekandidaat ontbreekt de bereik-id van de collectie.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Bij het token van de releasekandidaat ontbreekt de bereik-id van de aflevering.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Bij het token van de releasekandidaat ontbreekt de bereik-id van de afleveringsset.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Bij het token van de releasekandidaat ontbreekt de bereik-id van de seriefilm.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Het token van de releasekandidaat vereist een bronhint.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Het token van de releasekandidaat vereist een brontitel.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "Het bereik van het token van de releasekandidaat komt niet overeen met het verzoek.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Het onderwerp van het token van de releasekandidaat komt niet overeen met de gebruiker.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "De titel in het token van de releasekandidaat komt niet overeen met het verzoek.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Het token van de releasekandidaat heeft een onbekend bereik.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "De release meldt minder seeders dan het minimum voor deze indexer.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "De gevraagde factor voor inlogverificatie is niet beschikbaar.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "De gebruikersnaam recovery-admin is gereserveerd voor het herstellen van de instantie.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Beperkte authenticatietokens kunnen geen gebruikersmogelijkheden bevatten.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME botst met een bestaande gebruikersnaam; gebruik exact de opgeslagen schrijfwijze.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME moet een niet-gereserveerde lokale beheerder aanduiden.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "Het gekozen opstartaccount moet al een ingeschakelde lokale volledige beheerder zijn; gebruik herstel als je bent buitengesloten.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "De gekozen Emby-gebruiker is niet gevonden op de ingestelde server.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "De gekozen Jellyfin-gebruiker is niet gevonden op de ingestelde server.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "De gekozen Plex-gebruiker is niet gevonden in het ingestelde account.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "De sessieduur moet tussen 1 en 365 dagen liggen.",
  "error.reason.SECURITY_TOKEN_INVALID": "Ongeldig token.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Het onderwerp van het token bestaat niet meer.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN":
    "Onbekend onderwerp van het token.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP is al ingeschakeld.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "De TOTP-controle is verlopen of bestaat niet. Meld je opnieuw aan.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "De challenge voor het instellen van TOTP is verlopen.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "Een gebruikersnaam is vereist.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "Deze gebruiker bestaat al.",
  "error.reason.SECURITY_USER_NOT_FOUND": "De gebruiker is niet gevonden.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Wijzig je eigen wachtwoord in je profiel, niet in het gebruikersbeheer.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "Ongeldige v2-wachtwoordhash.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "De verbinding van de geverifieerde externe identiteit kwam niet overeen met de gevraagde verbinding.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "De aanbieder van de geverifieerde externe identiteit kwam niet overeen met de gevraagde aanbieder.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "Je hebt geen toestemming om deze actie uit te voeren.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "De voltooide download is niet gevonden.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "Aan de downloadclient is een proxy toegewezen die is uitgeschakeld.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "De item-id van de downloadclient is vereist.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Deze downloadclient gebruikt een proxy die niet meer bestaat. Kies een andere proxy.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "Je hebt geen toegang tot deze bibliotheek.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Er loopt een onderhoudsbewerking.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG heeft geen metadata voor deze film teruggegeven.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "Een titelidentiteit is vereist.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "Titel-id's moeten positief zijn.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "Het pollinterval voor verwerving moet minstens 1 seconde zijn.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Drempels voor verwerving kunnen niet negatief zijn.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "Het doorloopinterval voor verwerving moet minstens 1 seconde zijn.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Anime-specifieke instellingen vereisen een animebibliotheek.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Anime-specifieke instellingen vereisen het bereik anime.",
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
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Deze maphernoeming zou een extra filmbestand buiten de titelmap achterlaten. Behoud de mapnaam of verplaats de titel met zijn extra bestanden voordat je hernoemt.",
  "pendingImports.conflict.taskMissing":
    "Deze oplostaak is niet meer beschikbaar. Bekijk Activiteit voor de locatiebewerkingen of sluit dit voortgangspaneel.",
  "pendingImports.conflict.hideProgress": "Voortgang verbergen",
  "pendingImports.conflict.showFiles": "Bestanden tonen",
  "pendingImports.conflict.sampledFiles":
    "Er wordt alleen een steekproef van paden getoond; de aantallen omvatten alle bestanden.",
  "pendingImports.conflict.ownershipHelp":
    "Deze titel is al eigenaar van {{folder}}. Bekijk een voorbeeld van Alles overnemen of Eén behouden om de mappen te regelen, of gebruik Match herstellen als deze map bij een andere titel hoort.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Selecteer openstaande mapconflicten om op te lossen.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Een geselecteerd conflict bestaat niet meer. Vernieuw de pagina.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Dit conflict kan niet met deze werkwijze worden opgelost.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Een bestand of map van het conflict bestaat niet meer. Herstel de toegang of scan de bibliotheek opnieuw.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "Een mappad van het conflict wijst naar een bestand in plaats van een map.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer heeft geen toestemming om een bestand of map van het conflict te lezen.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "Een bestand of map van het conflict kon niet worden gelezen. Controleer de toegang tot de opslag en vernieuw het voorbeeld.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "Het voorbeeld van het conflict kon niet worden voorbereid. Vernieuw het voorbeeld en controleer de serverlogs als het blijft mislukken.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} kunnen niet worden opgelost en worden overgeslagen.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Een map staat buiten de toegestane hoofdmappen of is niet veilig toegankelijk.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "Het eigendom van de map is gewijzigd. Vernieuw het voorbeeld.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "De media die nodig zijn om dit conflict op te lossen, ontbreken.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Bestanden of het eigendom van mappen zijn gewijzigd. Vernieuw het voorbeeld voordat je het toepast.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Bevestig de vermelde definitieve verwijderingen voordat je doorgaat.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Een bestand is gewijzigd sinds het voorbeeld. Vernieuw het voorbeeld.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "De prullenbakbestemming is niet beschikbaar. Herstel de toegang en probeer het opnieuw.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "Een conflictmap bevat een film die een andere titel noemt. Verplaats elke film naar een eigen map en vernieuw daarna het voorbeeld.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Deze titel is in delen gesplitst, dus één bestand behouden zou de andere verwijderen. Gebruik in plaats daarvan Alles overnemen.",
  "pendingImports.conflict.select": "Conflict selecteren",
  "pendingImports.conflict.adoptAll": "Alles overnemen",
  "pendingImports.conflict.keepOne": "Eén behouden",
  "pendingImports.conflict.title": "Mapconflicten oplossen",
  "pendingImports.conflict.policy": "Mediabeleid",
  "pendingImports.conflict.leftovers": "Resterende bestanden",
  "pendingImports.conflict.preserveAll": "Alle bestanden behouden",
  "pendingImports.conflict.mediaOnly": "Alleen mediabestanden behouden",
  "pendingImports.conflict.preview": "Voorbeeld vernieuwen",
  "pendingImports.conflict.sampled":
    "Dit is een steekproef. De aantallen omvatten de hele selectie.",
  "pendingImports.conflict.titleColumn": "Titel",
  "pendingImports.conflict.primary": "Primair bestand",
  "pendingImports.conflict.moveBytes": "Te verplaatsen",
  "pendingImports.conflict.recycleBytes": "Naar prullenbak",
  "pendingImports.conflict.leftoverFiles": "Resterende bestanden",
  "pendingImports.conflict.renamedFiles": "{{count}} hernoemd",
  "pendingImports.conflict.filesBytes": "{{count}} bestanden · {{bytes}}",
  "pendingImports.conflict.apply": "Oplossing toepassen",
  "pendingImports.conflict.permanentTitle": "Bestanden definitief verwijderen?",
  "pendingImports.conflict.permanentDescription":
    "Er is geen prullenbak ingesteld. De {{count}} bestanden uit het voorbeeld ({{bytes}}) worden definitief verwijderd. Dit kan niet ongedaan worden gemaakt.",
  "pendingImports.conflict.permanentConfirm": "Definitief verwijderen",
  "pendingImports.conflict.previewFailed":
    "Kon geen voorbeeld van deze conflicten maken. Probeer het opnieuw.",
  "pendingImports.conflict.applyFailed":
    "Kon het oplossen van conflicten niet starten. Vernieuw het voorbeeld en probeer het opnieuw.",
  "pendingImports.conflict.progress":
    "{{settled}} van {{total}} conflicten geregeld; {{failed}} mislukt.",
  "pendingImports.conflict.completed":
    "Oplossen voltooid: {{settled}} van {{total}} geregeld; {{failed}} mislukt.",
  "pendingImports.conflict.progressUnavailable":
    "De voortgang is tijdelijk niet beschikbaar. De achtergrondtaak kan doorgaan; bekijk Activiteit.",
  "pendingImports.conflict.operation": "Bewerking {{id}} bekijken",
  "pendingImports.conflict.selectPage": "Conflicten op deze pagina selecteren",
  "pendingImports.conflict.selected": "{{count}} geselecteerd",
  "pendingImports.conflict.selectedConflicts": "{{count}} zijn mapconflicten",
  "pendingImports.conflict.resolveSelected": "Selectie oplossen",
  "move.operationType.FOLDER_CONSOLIDATION": "Mappen samenvoegen",
  "move.operationType.FOLDER_KEEP_ONE": "Eén map behouden",
  "settings.copyVerificationTitle": "Kopieercontrole",
  "settings.copyVerificationScope":
    "Geldt voor imports uit de downloadclient en voor verplaatsingen van bibliotheken en hoofdmappen. Snel is de standaard. Kies Volledig als je verhuist van een schijf die je wilt wissen.",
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
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Dit bestand is als slecht gemarkeerd voor de titel en is daarom niet geïmporteerd.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "De slechte bestanden van de titel konden niet worden gecontroleerd, dus de import wacht op controle.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer kan geen verbinding maken met de metadatagateway omdat uw systeemklok meer dan 5 minuten afwijkt. Synchroniseer uw systeemklok en start Scryer opnieuw.",
  "initialAuth.title": "Toegang tot Scryer instellen",
  "initialAuth.description":
    "Kies voordat je verdergaat of deze instantie aanmelden vereist.",
  "initialAuth.choose": "Hoe krijgen mensen toegang tot Scryer?",
  "initialAuth.passwordMode": "Een beheerderswachtwoord vereisen",
  "initialAuth.noAuthMode": "Doorgaan zonder authenticatie",
  "initialAuth.environment":
    "Je opstartomgeving beperkt de beschikbare authenticatiemodus.",
  "initialAuth.admin":
    "Stel het wachtwoord voor admin in. Gebruik minstens {{minLength}} tekens.",
  "initialAuth.password": "Nieuw wachtwoord",
  "initialAuth.confirm": "Wachtwoord bevestigen",
  "initialAuth.mismatch": "De wachtwoorden komen niet overeen.",
  "initialAuth.acknowledge":
    "Ik begrijp dat iedereen die deze instantie zonder authenticatie kan bereiken, als beheerder kan handelen. Bestaande netwerkbeperkingen blijven gelden.",
  "initialAuth.networkHeading": "Wie kan Scryer bereiken?",
  "initialAuth.networkLocal": "Alleen deze computer",
  "initialAuth.networkLocalBody": "Bereikbaar via localhost.",
  "initialAuth.networkOther": "Andere computers kunnen met Scryer communiceren",
  "initialAuth.networkOtherBody":
    "Andere apparaten in je netwerk kunnen Scryer bereiken. Wordt van kracht na een herstart.",
  "initialAuth.networkContainer":
    "Netwerktoegang wordt bepaald door de poorten die je container publiceert.",
  "initialAuth.networkEnvironment":
    "Deze installatie legt het adres van Scryer vast met SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Zonder authenticatie krijgt iedereen in je netwerk die Scryer kan bereiken volledige beheerderstoegang, en toegang zonder authenticatie vanaf andere computers is verouderd. Als andere computers Scryer moeten gebruiken, kies dan in plaats daarvan “Een beheerderswachtwoord vereisen”.",
  "initialAuth.restartTitle": "Scryer herstarten",
  "initialAuth.restartBody":
    "De installatie is opgeslagen. Andere computers kunnen Scryer bereiken nadat het is herstart.",
  "initialAuth.restartNow": "Nu herstarten",
  "initialAuth.restartLater": "Later herstarten",
  "initialAuth.restarting": "Scryer wordt herstart…",
  "initialAuth.restartUnreachable":
    "Scryer heeft 45 seconden niet geantwoord. Controleer de serveruitvoer en laad deze pagina daarna opnieuw.",
  "initialAuth.code": "Installatiecode",
  "initialAuth.codeHelp":
    "Je vindt de eenmalige code in de serverconsole of de uitvoer van de container of service. Open op desktop logs/console.log in de datamap van Scryer. Door Scryer te herstarten wordt de code vervangen.",
  "initialAuth.continue": "Wachtwoord opslaan en doorgaan",
  "initialAuth.continueWithout": "Geen authenticatie bevestigen en doorgaan",
  "initialAuth.saving": "Opslaan…",
  "initialAuth.loadFailed":
    "De status van de authenticatie-instelling kon niet worden geladen. Probeer het opnieuw om door te gaan.",
  "initialAuth.retry": "Opnieuw proberen",
  "initialAuth.saveFailed":
    "De authenticatie-instelling kon niet worden opgeslagen.",
  "initialAuth.required":
    "Voltooi de authenticatie-instelling voordat je verdergaat.",
  "initialAuth.alreadyCompleted":
    "De authenticatie-instelling is al voltooid. Vernieuw om door te gaan.",
  "initialAuth.replaceRequired":
    "Meld je aan met het tijdelijke beheerderswachtwoord en vervang het.",
  "initialAuth.invalidCode":
    "Voer de installatiecode in uit de serverconsole of, op desktop, uit logs/console.log in de datamap van Scryer.",
  "initialAuth.rateLimited":
    "Te veel onjuiste installatiecodes. Wacht een minuut en probeer het opnieuw.",
  "initialAuth.modeConflict":
    "Deze keuze botst met de opstartomgeving of het opgegeven wachtwoord.",
  "initialAuth.acknowledgeRequired":
    "Bevestig dat je zonder authenticatie wilt doorgaan.",
  "initialAuth.sessionExpired":
    "Deze tijdelijke sessie is verlopen. Meld je opnieuw aan om door te gaan.",
  "initialAuth.replacementTitle": "Kies een nieuw wachtwoord",
  "initialAuth.replacementDescription":
    "Bij het aanmelden is een tijdelijk beheerderswachtwoord gebruikt. Vervang het door een ander wachtwoord dat alleen jij kent.",
  "initialAuth.showPasswords": "Wachtwoorden tonen",
  "initialAuth.signOut": "Afmelden",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "Het externe account kon niet worden gekoppeld.",
  "error.reason.CATALOG_TAG_INVALID": "De titeltag is ongeldig.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Voer een IP-adres in, zoals 127.0.0.1 of 192.168.1.20, zonder poort.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "SCRYER_BIND legt het adres van Scryer vast op deze installatie, dus het kan hier niet worden gewijzigd.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Kies een adres of de standaard, niet beide.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer gebruikt deze netwerkinstelling al, dus een herstart is niet nodig.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer kan zichzelf hier niet herstarten. Herstart het op dezelfde manier als je het hebt gestart.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "De catalogus met vertragingsprofielen is ongeldig.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "Het beleid voor vertrouwde proxy's is ongeldig.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "Het seedingprofiel is ongeldig.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "De plugindescriptor is niet compatibel met deze SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "De plugindescriptor vraagt ongeldige hostrechten aan.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "API-sleutels worden niet ondersteund voor WebSocket-verbindingen.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Bewijs van de Scryer-webclient is vereist voor WebSocket-toegang zonder authenticatie.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Een toegestane hostnaam is ongeldig. Voer maximaal 64 hostnamen in zonder schema, poort of pad.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "Deze lijst mist de hostnaam die deze pagina gebruikt, dus opslaan zou deze pagina buitensluiten. Voeg die naam eerst toe.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Voeg een vertrouwde proxy toe voordat je doorgestuurde adressen alleen van vertrouwde proxy's vertrouwt.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Scryer is bereikt via een hostnaam die niet in de lijst met toegestane hostnamen staat.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "De artefact-URL verwijst naar een privé- of anderszins verboden bestemming.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "De host van het artefact kon niet worden opgezocht.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "De indexercategorie past niet bij het onderwerp van de release.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Scene-ondertitels worden nog voorbereid",
  "importHistory.skipReason.ALREADY_IMPORTED": "Al geïmporteerd",
  "importHistory.skipReason.DUPLICATE_FILE": "Dubbel bestand",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Geblokkeerd door een regel na het downloaden",
  "importHistory.skipReason.POLICY_MISMATCH":
    "Komt niet overeen met het importbeleid",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "De identiteit van de titel kon niet worden bepaald",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "De aflevering kon niet worden herkend",
  "importHistory.skipReason.NO_VIDEO_FILES": "Geen videobestanden gevonden",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "Download bevat ongewenste uitvoerbare bestanden",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "Download is nog bezig",
  "importHistory.skipReason.SOURCE_CHANGED": "Bron gewijzigd na inspectie",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "Bron is tijdelijk niet beschikbaar",
  "importHistory.skipReason.DISK_FULL": "Onvoldoende schijfruimte",
  "importHistory.skipReason.PERMISSION_DENIED": "Toegang geweigerd",
  "importHistory.skipReason.PASSWORD_REQUIRED":
    "Wachtwoord voor archief vereist",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Archiefuitpakker vereist",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Uitpakken van archief duurde te lang",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "Uitpakken van archief is geblokkeerd tot je het opnieuw probeert",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT": "Titelmap vraagt aandacht",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "De lijstaanbieder vroeg om minder verzoeken.",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "De lijstaanbieder kon niet worden bereikt.",
  "error.reason.LIST_SOURCE_FAILED":
    "De aanbieder gaf geen leesbare lijst terug.",
  "error.fallback.accountSecurityVerificationFailed":
    "Verificatie van de accountbeveiliging is mislukt.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Gekoppelde app kon niet worden ingetrokken.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Gekoppelde apps konden niet worden geladen.",
  "error.fallback.connectionFailed": "Verbinding mislukt",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Verbinding gelukt, maar Prowlarr-detectie kon niet starten",
  "error.fallback.connectionTestFailed": "Verbindingstest mislukt",
  "error.fallback.embyConnectTestFailed": "Emby Connect-test mislukt",
  "error.fallback.failedToCompleteSetup": "Installatie voltooien mislukt",
  "error.fallback.failedToCreateLibrary": "Bibliotheek maken mislukt",
  "error.fallback.failedToFinalizeImport": "Import afronden mislukt",
  "error.fallback.failedToLoadImportActivity":
    "Importactiviteit laden mislukt.",
  "error.fallback.failedToLoadImportProgress": "Importvoortgang laden mislukt",
  "error.fallback.failedToLoadPreview": "Voorbeeld laden mislukt",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Status van Prowlarr-detectie laden mislukt",
  "error.fallback.failedToLoadQueue": "Wachtrij laden mislukt.",
  "error.fallback.failedToLoadWarmupProgress":
    "Voortgang van de voorbereiding laden mislukt",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Prowlarr-detectie herstarten mislukt",
  "error.fallback.failedToSave": "Opslaan mislukt",
  "error.fallback.failedToUpdateFacetVisibility":
    "Bijwerken van de getoonde mediatypen mislukt.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Sponsorvoorkeur bijwerken mislukt.",
  "error.fallback.importFailed": "Import mislukt",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "Het resultaat van het aanmaken is onzeker. Laad de OAuth-applicaties opnieuw voordat je het nogmaals probeert.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Dit OAuth-verzoek heeft een ongeldige client of redirect-URI.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Kan deze integratie niet autoriseren.",
  "error.fallback.unableToCancelImport": "Kan de import niet annuleren.",
  "error.fallback.unableToCreateAPIKey": "Kan geen API-sleutel maken.",
  "error.fallback.unableToDeleteOAuthApplication":
    "Kan de OAuth-applicatie niet verwijderen.",
  "error.fallback.unableToLoadAPIKeys": "Kan de API-sleutels niet laden.",
  "error.fallback.unableToLoadOAuthApplications":
    "Kan de OAuth-applicaties niet laden.",
  "error.fallback.unableToRevokeAPIKey": "Kan de API-sleutel niet intrekken.",
  "error.fallback.unableToSaveOAuthApplication":
    "Kan de OAuth-applicatie niet opslaan.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Er loopt al een andere zoekopdracht. Wacht tot die klaar is of annuleer hem voordat je deze zoekopdracht start.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "De doorverwijzingslus van het downloadartefact is uitgeput.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Het downloadartefact overschreed de limiet voor doorverwijzingen.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "De doorverwijzing van het downloadartefact liep in een lus.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Doorverwijzingen van downloadartefacten moeten HTTP(S)- of magnet-URL's gebruiken.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "Artefactdownload wordt niet ondersteund: er is geen resolver voor indexerartefacten gekoppeld.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "Automatisch zoeken vereist een titel.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "Automatisch zoeken vereist een titel en kan geen gezocht item selecteren.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "De bandbreedtelimiet moet nul of groter zijn.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "Een canonieke downloadinzending vereist een download-id.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "Client-id is vereist.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Verbindingstests worden niet ondersteund voor dit type downloadclient.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "De doorverwijslocatie van het downloadartefact was ongeldig.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "De doorverwijzing van het downloadartefact had geen locatie.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "De release heeft geen downloadartefact om op te halen.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "De download-URL is opgezocht, maar het resultaat was geen NZB, magnet-URI of torrentbestand.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "De URL van het downloadartefact is ongeldig.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "De downloadclient heeft geen geldige basis-URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Ongeldige configuratie-JSON van de downloadclient.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "De configuratie van de downloadclient is niet gevonden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd heeft een API-sleutel of een gebruikersnaam en wachtwoord nodig.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "De downloadclient is uitgeschakeld.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Kan geen basis-URL uit de configuratie bepalen: host is vereist.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "Het item in de downloadclient is niet gevonden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "De downloadclient is niet gevonden.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Er is geen downloadclient van dit type ingesteld.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Dit type downloadclient wordt niet ondersteund.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "De downloadclient ontbreekt of is uitgeschakeld.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Geef minstens één configuratieveld van de downloadclient op.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "De URL mag geen ingesloten inloggegevens bevatten.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "De URL moet een host bevatten.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "Ongeldige URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "De URL moet http of https gebruiken.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "De HTTP-downloader vereist een absoluut pad voor de downloadmap.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "De downloadmap is geen map.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "De downloadmap is niet beschrijfbaar.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "De HTTP-downloader heeft een downloadmap nodig.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "De downloadmap is niet bereikbaar.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "Een download kan niet worden gepauzeerd.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "Een download kan niet worden hervat.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "De via de proxy gestuurde download-URL komt niet overeen met de toegewezen indexeroorsprong.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "De toegewezen proxy van de downloadclient is uitgeschakeld.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "De downloadproxy is niet gevonden.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "De gekozen downloadclient komt niet meer in aanmerking. Vernieuw de routering en probeer het opnieuw.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "De downloadbron moet een NZB-URL zijn.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Een bronhint is vereist om een download in de wachtrij te zetten.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "De downloadinzending is niet gevonden.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID":
    "Ongeldige afleveringswaarde.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Doorverwijzingen van downloadartefacten moeten HTTP(S)-URL's gebruiken.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Deze download is al naar de HTTP-downloader gestuurd.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "De HTTP-download is niet gevonden.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "De wachtrij van de HTTP-downloader is niet beschrijfbaar.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "De wachtrij van de HTTP-downloader kan niet worden gelezen.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Een instelling van de HTTP-downloader valt buiten het toegestane bereik.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Niet-ondersteund facet voor zoeken op ID.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "Een artefactbron van de indexer is vereist.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "De basis-URL van de indexer is ongeldig.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Voor het vernieuwen van de mogelijkheden van de indexer is de basis-URL nodig.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "Het vernieuwen van de caps van de indexer kreeg de toegewezen proxy niet mee; directe verzending wordt geweigerd.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "De indexerinstellingen zijn ongeldig.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "De indexerconfiguratie is niet gevonden.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Ongeldige cursor voor indexerfouten.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "De indexerkoppeling is gewijzigd; vernieuw de routering en probeer het opnieuw.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "De indexer is niet gevonden.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Deze indexeraanbieder wordt niet ondersteund.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "De proxy is uitgeschakeld voor deze indexer.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "De indexerproxy is niet gevonden.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "De indexer gaf een ander item terug; verzenden wordt geweigerd.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "De indexer gaf een andere pagina terug; verzenden wordt geweigerd.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "Indexerroutering is niet beschikbaar.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "De indexerinstellingen zijn tijdens de validatie gewijzigd; laad opnieuw en probeer het nogmaals.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Geef minstens één configuratieveld van de indexer op.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Een magnet vereist het torrentprotocol.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "Het uitvoeren van een levenscycluszoekopdracht vereist een geaccepteerde ontvangstintentie.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "Het uitvoeren van een levenscycluszoekopdracht vereist een vooraf toegewezen run-id van de taak.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "De gematchte titel is niet gevonden.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "De bijbehorende afleveringen zijn gepauzeerd of worden al gedownload. Hervat de gepauzeerde verwerving of wacht tot de download klaar is.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "De routering staat geen ingeschakelde, compatibele downloadclient toe.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "De NZBGet-taak-ID is ongeldig.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "De instelling KeepHistory van NZBGet staat op 0, dus voltooide downloads worden verwijderd voordat Scryer ze kan importeren. Zet KeepHistory in NZBGet op minstens 1.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet ondersteunt deze verzoeksignatuur niet.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "De NZBGet-wachtrij-ID is ongeldig.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Deze NZBGet-versie is te oud. Scryer heeft NZBGet 12.0 of nieuwer nodig.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "Het opgehaalde NZB-artefact overschrijdt de groottelimiet.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "De compressie van de NZB-download wordt niet ondersteund; alleen gewone, gzip-, zlib- of zstd-NZB's kunnen worden klaargezet.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "De gecomprimeerde NZB-inhoud kon niet worden uitgepakt.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "De inhoud van de NZB-download leek geen XML te zijn.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "Het hoofdelement van de NZB-download moet <nzb> zijn.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Het decoderen van de NZB-XML-tekst is mislukt.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "De inhoud van de NZB-download bevat inhoud buiten het hoofdelement.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "De inhoud van de NZB-download was geen geldige XML: onverwacht einde van het bestand.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "De uitvoernaam is geen gewone bestandsnaam.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "Taak-ID en vervangend wachtwoord zijn vereist.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "Verwerving is gepauzeerd voor inhoud die deze release dekt. Hervat die voordat je zoekt.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "Verwerving is gepauzeerd terwijl deze zoekopdracht wachtte. Hervat die voordat je zoekt.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr heeft de ingestelde inloggegevens geweigerd.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "De Prowlarr-configuratie is ongeldig.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Bovenliggende Prowlarr-configuraties zijn alleen voor beheer; zoek via de gesynchroniseerde onderliggende indexers.",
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
  "httpRelease.refusal.noAudioResource":
    "Geen enkele mediabron voldoet aan de vereiste audiotalen.",
  "httpRelease.refusal.unsupportedAuth":
    "Deze bron vereist inloggen bij de provider, en dat kan de HTTP-downloader niet.",
  "httpRelease.refusal.unknownContainer":
    "De gedownloade inhoud kon niet worden herkend als een ondersteunde videocontainer. Het gedeeltelijke bestand is bewaard.",
  "httpRelease.refusal.destinationExists":
    "Het doel bestaat al. Bestaande bestanden zijn ongemoeid gelaten.",
  "httpRelease.refusal.publicationFailed":
    "De download kon niet veilig op dit bestandssysteem worden geplaatst. Het gedeeltelijke bestand is bewaard.",
  "httpRelease.refusal.recoveryUnverified":
    "De bestaande uitvoer kon niet tegen deze download worden geverifieerd. Hij is bewaard voor inspectie.",
  "palette.title": "Kleurenpalet",
  "palette.description": "Kies een weergave voor je account op elk apparaat.",
  "palette.scryerDefault": "Scryer-standaard",
  "palette.slate": "Leisteen",
  "palette.ocean": "Oceaan",
  "palette.forest": "Bos",
  "palette.plum": "Pruim",
  "palette.ember": "Gloed",
  "palette.graphite": "Grafiet",
  "palette.papyrus": "Papyrus",
  "palette.choose": "Kleurenpalet kiezen",
  "palette.saveFailed":
    "Je weergave kon niet worden opgeslagen. Je vorige keuze is hersteld.",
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
  "httpRelease.refusal.diskFull":
    "De schijf raakte vol terwijl een bestand werd gedownload.",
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
  "settings.publicUrlBindPending": "Luisteradres na herstart",
  "settings.networkGroupTitle": "Netwerk",
  "settings.networkTitle": "Wie Scryer kan bereiken",
  "settings.networkHelp":
    "Kies of alleen deze computer of ook andere computers in je netwerk Scryer kunnen openen. Wijzigingen worden actief nadat Scryer opnieuw is gestart.",
  "settings.networkAdvanced": "Geavanceerd",
  "settings.networkCustom": "Een specifiek adres op deze computer",
  "settings.networkCustomLabel": "IP-adres",
  "settings.networkCustomHelp":
    "Voer een IP-adres in dat bij deze computer hoort, zoals het adres in je netwerk. Scryer houdt de huidige poort.",
  "settings.networkPinnedEnvironment":
    "Deze opties zijn uitgeschakeld omdat SCRYER_BIND in de startconfiguratie van Scryer deze instelling overschrijft. Ontwikkelruns die met cargo xtask serve zijn gestart, stellen die automatisch in. Wijzig het adres in je startconfiguratie en start Scryer opnieuw, of verwijder de overschrijving om het hier te beheren.",
  "settings.networkPinnedContainer":
    "Netwerktoegang wordt bepaald door de poorten die je container publiceert, dus die kan hier niet worden gewijzigd.",
  "settings.networkClear": "Standaard gebruiken",
  "settings.networkSaved": "Netwerktoegang opgeslagen.",
  "settings.networkLoadError": "Kan netwerktoegang niet laden.",
  "settings.networkSaveError": "Kan netwerktoegang niet opslaan.",
  "settings.networkPendingSource": "Na herstart",
  "settings.networkRestartPending":
    "Scryer luistert na de herstart op {{address}}.",
  "settings.networkRestartNow": "Nu herstarten",
  "settings.networkRestarting": "Scryer wordt opnieuw gestart…",
  "settings.networkRestartUnreachable":
    "Scryer heeft 45 seconden niet gereageerd. Als je hebt gewijzigd wie Scryer kan bereiken, open het dan op het nieuwe adres ({{address}}) of controleer de serveruitvoer.",
  "settings.networkRestartFailed": "Kan Scryer niet opnieuw starten.",
  "settings.networkFallbackTitle":
    "Scryer luistert op {{address}} in plaats van op het ingestelde adres.",
  "settings.networkFallback.unbindable":
    "Scryer kon {{address}} niet gebruiken en bleef daarom alleen vanaf deze computer bereikbaar. Controleer of het adres bij deze computer hoort en kies opnieuw.",
  "settings.networkFallback.storedInvalid":
    "Het opgeslagen netwerkadres is ongeldig, dus Scryer gebruikte de standaard. Kies opnieuw om het te vervangen.",
  "settings.networkFallback.storedUnreadable":
    "Het opgeslagen netwerkadres kon niet worden gelezen, dus Scryer gebruikte de standaard. Kies opnieuw om het te vervangen.",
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
  "settings.pluginSettings": "Plugininstellingen",
  "settings.pluginSettingsLoadFailed": "Kan plugininstellingen niet laden.",
  "settings.pluginSettingsLoading": "Plugininstellingen laden…",
  "settings.additionalArchivePasswords": "Extra wachtwoorden",
  "settings.additionalArchivePasswordsHelp":
    "Eén wachtwoord per regel. Wordt alleen geprobeerd wanneer een archief een wachtwoord vereist.",
  "settings.pluginSecretSaved":
    "Er is een waarde opgeslagen. Voer een vervanging in of wis hem.",
  "settings.showEnteredPasswords": "Ingevoerde wachtwoorden tonen",
  "settings.hideEnteredPasswords": "Ingevoerde wachtwoorden verbergen",
  "settings.pluginSettingsSaveFailed": "Kan plugininstellingen niet opslaan.",
  "settings.regoValidationUnavailable":
    "Validatie niet beschikbaar. Controleer je verbinding en probeer opnieuw op te slaan.",
  "settings.regoValidationFailed":
    "Validatie van de regel mislukt. Fouten tonen.",
  "settings.regoFileAvailability":
    "Alleen beschikbaar bij het scoren van een geïmporteerd bestand met media-informatie. Tijdens het zoeken naar releases is input.file null; controleer dat voordat je velden leest.",
  "settings.regoExtraAvailability":
    "Attributen die de indexer levert. Sleutels verschillen per indexer en worden niet voorgesteld.",
  "settings.regoSnippetLabel": "Fragment",
  "settings.regoHelper.blockScore":
    "Geeft de standaard blokkeringsstraf (-10000) terug. Andere scoringsitems kunnen deze straf nog compenseren.",
  "settings.regoHelper.sizeGib": "Zet een aantal bytes om in gibibytes (GiB).",
  "settings.regoHelper.langMatches":
    "Vergelijkt een taalcode met een andere code of een ondersteunde taalalias.",
  "settings.regoHelper.normalizeSource":
    "Normaliseert een bronlabel, zoals webdl naar WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Normaliseert een codeclabel, zoals x265 naar H.265.",
  "settings.regoHelper.lower": "Zet een string om naar kleine letters.",
  "settings.regoHelper.upper": "Zet een string om naar hoofdletters.",
  "settings.regoHelper.count":
    "Telt items in een array, set of object, of tekens in een string.",
  "settings.regoHelper.objectGet":
    "Leest een objectsleutel en geeft de standaardwaarde terug als die ontbreekt. Gebruik een benoemd invoerfeit in aanvraag- en levenscyclusregels.",
  "settings.regoHelper.startsWith":
    "Geeft terug of een string met een voorvoegsel begint.",
  "settings.regoSnippet.scoreEntry":
    "Voeg een benoemde scoreaanpassing toe wanneer een releasevoorwaarde overeenkomt.",
  "settings.regoSnippet.tagScore":
    "Voeg een scoreaanpassing toe voor een titeltag. Vervang de plaatshouders voor tag en score.",
  "settings.regoSnippet.nullableField":
    "Controleer of er een releasegroep is voordat je de naam in kleine letters vergelijkt.",
  "settings.regoSnippet.denyRequest":
    "Wijs een aanvraag af wanneer het feit voor volwassenen-inhoud waar is.",
  "settings.regoSnippet.manualRequest":
    "Vereis handmatige beoordeling wanneer het recente aantal goedkeuringen een drempel bereikt.",
  "settings.regoHelper.daysSince":
    "Hele dagen tussen een RFC3339-tijdstempel en het tijdstip van evaluatie. Alleen voor levenscyclusregels.",
  "settings.regoSnippet.unmonitorTagged":
    "Stop met monitoren van een onderwerp met een tag.",
  "settings.regoSnippet.tagAfterDays":
    "Tag een onderwerp dat meer dan een aantal dagen geleden is toegevoegd.",
  "settings.regoSnippet.setProfile":
    "Zet grote titels over naar een benoemd kwaliteitsprofiel.",
  "settings.trustedProxiesTitle": "Vertrouwde proxy's voor snelheidsbeperking",
  "settings.trustedProxiesHelp":
    "Vertrouw X-Forwarded-For alleen van deze proxyadressen bij het identificeren van clients voor snelheidsbeperking. Dit wijzigt geen inlogregels, lokale toegang of uitzonderingen op de snelheidsbeperking. Wijzigingen gelden direct.",
  "settings.trustedProxiesAddresses":
    "IPv4-, IPv6- of CIDR-adressen (één per regel of gescheiden door komma's)",
  "settings.trustedProxiesEmptyHelp":
    "Een lege lijst opslaan betekent dat geen enkele proxy wordt vertrouwd. Opgeslagen instellingen overschrijven SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Bron: opgeslagen instellingen",
  "settings.trustedProxiesEnvironmentSource":
    "Bron: omgeving (standaard geen vertrouwde proxy's)",
  "settings.trustedProxiesReset": "Omgeving/standaard gebruiken",
  "settings.trustedProxiesSaved": "Beleid voor vertrouwde proxy's toegepast.",
  "settings.trustedProxiesLoadError":
    "Kan instellingen voor vertrouwde proxy's niet laden.",
  "settings.trustedProxiesSaveError":
    "Kan instellingen voor vertrouwde proxy's niet opslaan.",
  "mediaInfo.discIntactImport":
    "De schijfkopie wordt als één bestand geïmporteerd. Koppel voor afleveringen elke titel op de schijf expliciet.",
  "mediaInfo.discReviewRequired": "Schijfanalyse moet worden beoordeeld",
  "mediaInfo.discImportMovie": "Film importeren",
  "mediaInfo.discSkip": "Overslaan (niet toegewezen)",
  "mediaInfo.discAutomaticChoice": "Automatisch langste titel",
  "mediaInfo.discNoTitles":
    "Er zijn geen ondersteunde schijftitels gevonden. De bron blijft op zijn plaats.",
  "scoring.mandatoryRejection": "Verplichte vereiste niet gehaald",
  "scoring.finalScoreRejection": "Eindscore afgewezen",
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
  "series.interactiveSearchSeason": "Seizoen zoeken",
  "help.seasonInteractiveSearchTooltip":
    "Zoek nu naar dit hele seizoen en kies welke release in de wachtrij komt.",
  "label.refresh": "Vernieuwen",
  "label.loadMore": "Meer laden",
  "label.refreshing": "Vernieuwen…",
  "label.retry": "Opnieuw proberen",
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
  "label.account": "Account",
  "label.actions": "Acties",
  "label.advanced": "Geavanceerd",
  "label.custom": "Aangepast",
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
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Filteritems van de catalogus mogen niet leeg zijn.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Kies een minimale beoordeling tussen 0 en 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Kies geldige catalogustags.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "Het minimumjaar mag niet hoger zijn dan het maximumjaar.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED":
    "Voer een configuratiesleutel in.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Voer een geldig eindig getal in.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Geef precies één configuratiewaarde op.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "De configuratiewaarde valt buiten het toegestane bereik.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Kies de aangepaste taak die moet worden uitgevoerd.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Een id van een aangepaste taak kan alleen bij een aangepaste taak worden gebruikt.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Kies een ondersteund mediatype.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Filteritems van Ontdekken mogen niet leeg zijn.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Kies een geldig aantal resultaten per sectie.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Kies een sectie van Ontdekken om te openen.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Kies een minimale beoordeling tussen 0 en 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Kies een ondersteunde weergave van Ontdekken.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "Het minimumjaar mag niet hoger zijn dan het maximumjaar.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "De downloadclient kon niet worden gevonden.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "De gekozen downloadclient gebruikt een ander providertype.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID": "Het download-id is ongeldig.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Kies een ondersteund type geschiedenisgebeurtenis voor titels.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Elke aanvraag moet een unieke idempotentiesleutel hebben.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "Een idempotentiesleutel is vereist.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "De gekozen bibliotheek heeft een ander mediatype.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Elke bronhoofdmap kan maar één keer worden gekoppeld.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "De koppeling heeft een incompatibel mediatype.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Koppel elke bronhoofdmap voordat je verdergaat.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Verbind een bron of voeg een koppeling toe.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Maak opnieuw verbinding om de bronhoofdmap te ontdekken voordat je die koppelt.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "De bronkoppeling vereist een bronsleutel en type.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "De koppeling komt niet overeen met de verbonden bron.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "De koppeling verwijst naar een bron die niet is geselecteerd.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Kies één Prowlarr-bron.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Kies een hoofdmap die bij de gekozen bibliotheek hoort.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Wacht tot het ontdekken van bronnen klaar is voordat je verdergaat.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Verbind minstens één Arr- of Prowlarr-bron.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Voer de basis-URL van de Arr-instantie in.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Kies tussen 1 en 100 indexerfouten.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Log in met een interactieve sessie om verder te gaan.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Kies één afleveringsbeleid voor een serie- of animelijst.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Kies geldige canonieke uitsluitingen.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Kies de lijst die je wilt uitsluiten.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Kies een mediatype voor dit lijstfilter.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Kies een ondersteunde oorspronkelijke taal.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Alleen openbare lijsten kunnen hier worden gevolgd.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Verminder het aantal filters op minimale beoordeling.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Kies een minimale beoordeling binnen de schaal van de bron.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Kies een schaal voor het beoordelingsfilter.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Kies een ondersteunde beoordelingsbron.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Voer een waarde in voor het beoordelingsfilter.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Kies een doelpad of een hoofdmap, niet beide.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Kies titels of een hoofdmap van een bibliotheek.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Kies consistente MFA-vereisten voor deze inlogmethode.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Kies een MFA-vereiste voor inloggen via Jellyfin.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "De levenscyclusregel kon niet worden gevonden.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Voer een geldige metadatadatum in.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Voer een geldig metadata-id in.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Het meldingskanaal kon niet worden gevonden.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Kies een ondersteund proxyprotocol.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Kies een ondersteunde proxyprovider.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "De time-out voor aanvragen moet positief zijn.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Voer een kwaliteitsprofiel-id in.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Voer een naam voor het kwaliteitsprofiel in.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Voer minstens 1 in als minimumaantal ontbrekende afleveringen voor een pack.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Voer een percentage van 0 tot 100 in voor packs met meerdere seizoenen.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Voeg minstens één kwaliteitsniveau toe.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Voer een geldige waarde voor het kwaliteitsprofiel in.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Extra releasegegevens moeten een JSON-object zijn.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Kies zowel een seizoen als een aflevering.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "Een zoekopdracht naar een seriefilm kan geen seizoen of aflevering bevatten.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Deze zoekopdracht gebruikt een titel, geen vrije tekst. Voer een zoekopdracht op vrije tekst uit als interactieve zoekopdracht.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Kies een titel om naar releases te zoeken.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Kies een leaseduur of een onbeperkte lease, niet beide.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Gebruik de titelopties om gereserveerde tags te wijzigen.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "Herstellen is alleen beschikbaar voordat de installatie is voltooid.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "Herstellen is niet beschikbaar voor deze installatie.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Inspecteer de herstelbundel opnieuw voordat je verdergaat.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "De geüploade herstelbundel is ongeldig.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "De upload voor herstel kon niet worden gevonden. Inspecteer de bundel opnieuw.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Kies een hoofdmap.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Kies een onderwerp voor uitsluitingen van afleveringen of seizoenen.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Kies een opgeslagen regel of een niet-opgeslagen matcher, niet beide.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Kies een opgeslagen regel of geef een concept met de bijbehorende actie op.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Kies titels of een bibliotheek, niet beide.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Kies titels of een bibliotheek voor de voorbeeldweergave.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Voer de regelbron in om een voorbeeld van deze matcher te zien.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Selecteer titels wanneer je onderwerpen selecteert, zonder een bibliotheek te selecteren.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Bevestig dat het inline shellscript wordt uitgevoerd.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND":
    "Het script kon niet worden gevonden.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "Het scriptpad moet absoluut zijn.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Voer een pad naar een scriptbestand in.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Vul de velden in die voor dit schema vereist zijn.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Maak een nieuw script om een andere trigger te gebruiken.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Kies een ondersteund type nabewerkingsscript.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Bekijk en bevestig de ondertitelbestanden voordat je ze verwijdert.",
  "error.reason.INTERFACE_TAG_NOT_FOUND":
    "De titeltag kon niet worden gevonden.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID":
    "Voer een geldige tijdstempel in.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Deze installatie komt niet in aanmerking voor de gevraagde upgrade.",
  "error.libraryScanAlreadyRunning":
    "Er wordt al een bibliotheekscan uitgevoerd.",
  "error.externalImportSessionGone":
    "Deze importsessie is verlopen. Maak opnieuw verbinding om verder te gaan.",
  "error.tagAlreadyExists": "Er bestaat al een tag met deze naam.",
  "error.ruleTargetsPerson":
    "Je hebt het recht om rechten te beheren nodig om aanvragervelden in een regel te gebruiken.",
  "error.rulePackUpToDate": "Dit regelpakket is al up-to-date.",
  "error.lifecycleArmCountMismatch":
    "Het aantal kandidaten is gewijzigd. Bekijk en bevestig het huidige aantal opnieuw.",
  "error.mfaStepUpRequired":
    "De verificatie voor instellingen is verlopen. Voer een authenticatorcode in om verder te gaan.",
  "error.reauthenticationRequired": "Bevestig je identiteit om verder te gaan.",
  "error.rateLimited": "Te veel aanvragen. Probeer het zo meteen opnieuw.",
  "error.authenticationRequired": "Log in om verder te gaan.",
  "error.internal": "Interne serverfout",
  "error.internalReference": "Interne serverfout. Referentie-id: {{id}}",
  "error.disconnected": "Verbinding verbroken",
  "label.discard": "Wijzigingen negeren",
  "label.clear": "Wissen",
  "label.add": "Toevoegen",
  "label.remove": "Verwijderen",
  "label.yes": "Ja",
  "label.no": "Nee",
  "label.filter": "Filter",
  "label.filterOptions": "Filteropties",
  "label.noMatchingOptions": "Geen overeenkomende opties",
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
  "label.duration": "Duur",
  "label.output": "Uitvoer",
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
  "dashboard.newImportBadge": "Nieuwe import",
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
  "dashboard.columnQuota": "Quotum",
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
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop meldt voor deze map de hoofdschijf van de Mac. De werkelijke vrije ruimte kan afwijken.",
  "dashboard.storageUnavailable": "Gebruik niet beschikbaar",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "{{size}} in deze bibliotheek",
  "dashboard.storageRootSize": "{{size}} hier",
  "dashboard.storageRingHint":
    "Deze map beslaat {{folder}}% van de schijf. De schijf is voor {{disk}}% vol.",
  "dashboard.tagLow": "LAAG",
  "dashboard.tagCrit": "KRITIEK",
  "dashboard.queueCount": "{{count}} actief",
  "dashboard.queueCountOne": "1 actief",
  "dashboard.columnType": "Type",
  "dashboard.requestedBy": "Aangevraagd door {{names}}",
  "dashboard.panel.stats": "In één oogopslag",
  "dashboard.panel.statsDescription":
    "Bibliotheekgrootte en de ophaalacties en imports van de afgelopen 24 uur.",
  "dashboard.panel.requestsDescription":
    "Aanvragen die op goedkeuring wachten, oudste eerst.",
  "dashboard.panel.manualImportsDescription":
    "Downloads die niet vanzelf konden worden geïmporteerd.",
  "dashboard.panel.recentlyImportedDescription":
    "De nieuwste titels en afleveringen die aan de bibliotheek zijn toegevoegd.",
  "dashboard.panel.indexersDescription":
    "Indexerstatus, zoekopdrachten, ophaalacties en API-quotum.",
  "dashboard.panel.downloadClientsDescription":
    "Status van downloadclients en live activiteit.",
  "dashboard.panel.storageDescription": "Gebruikte ruimte per hoofdmap.",
  "dashboard.panel.activeQueueDescription":
    "Wat er nu wordt gedownload en hoe lang het nog duurt.",
  "dashboard.recycleBin": "Wacht op verwijdering",
  "dashboard.panel.recycleBinDescription":
    "Bestanden in de prullenbak die in de komende 72 uur definitief worden verwijderd, inclusief achterstallige items.",
  "dashboard.recycleBinEmpty":
    "Er staan in de komende 72 uur geen prullenbakitems op de planning voor verwijdering.",
  "dashboard.recycleBinWindow": "Komende 72 uur",
  "dashboard.recycleBinDueNow": "Nu aan de beurt",
  "dashboard.recycleBinDueIn": "Over {{hours}} u",
  "dashboard.lifecycleUpcoming": "Komende levenscyclusacties",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Acties die ingeschakelde levenscyclusregels binnenkort uitvoeren, eerstvolgende eerst. Voeg dit paneel meer dan eens toe om verschillende acties te volgen.",
  "dashboard.lifecycleUpcomingEmpty":
    "Geen enkele ingeschakelde levenscyclusregel heeft een actie op komst.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Geen enkele ingeschakelde levenscyclusregel heeft een van deze acties op komst.",
  "dashboard.lifecycleUpcomingOff":
    "Levenscyclusregels zijn uitgeschakeld voor deze instantie, dus er komen geen acties aan.",
  "dashboard.lifecycleUpcomingPaused": "Acties gepauzeerd",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Kies welke acties dit paneel volgt en hoe het heet.",
  "dashboard.lifecycleUpcomingName": "Paneelnaam",
  "dashboard.lifecycleUpcomingAllActions": "Alle acties",
  "dashboard.layout.edit": "Dashboard bewerken",
  "dashboard.layout.editing": "Dashboard wordt bewerkt",
  "dashboard.layout.editHint":
    "Sleep panelen om ze te verplaatsen en sleep een rand of hoek om het formaat te wijzigen.",
  "dashboard.layout.editHintStacked":
    "Sleep panelen om de volgorde te wijzigen.",
  "dashboard.layout.panels": "Panelen",
  "dashboard.layout.reset": "Standaard herstellen",
  "dashboard.layout.resetConfirmTitle": "Dashboard herstellen?",
  "dashboard.layout.resetConfirmDescription":
    "Elke schermgrootte gaat terug naar de standaardindeling. Je opgeslagen indeling wordt verwijderd.",
  "dashboard.layout.unsavedTitle": "Niet-opgeslagen dashboardwijzigingen",
  "dashboard.layout.unsavedDescription":
    "Je hebt het dashboard anders ingedeeld zonder op te slaan. Weggaan en die wijzigingen verwerpen?",
  "dashboard.layout.trayTitle": "Dashboardpanelen",
  "dashboard.layout.trayDescription":
    "Sleep een paneel naar het dashboard of voeg het aan het einde toe.",
  "dashboard.layout.placed": "Op dashboard",
  "dashboard.layout.addPanel": "{{name}} toevoegen",
  "dashboard.layout.dragPanel": "{{name}} naar het dashboard slepen",
  "dashboard.layout.movePanel": "{{name}} verplaatsen",
  "dashboard.layout.removePanel": "{{name}} verwijderen",
  "dashboard.layout.configurePanel": "{{name}} configureren",
  "dashboard.layout.applyPanelSettings": "Toepassen",
  "dashboard.layout.empty":
    "Er staan geen panelen op het dashboard. Open Panelen om er enkele toe te voegen.",
  "dashboard.layout.saved": "Dashboardindeling opgeslagen.",
  "dashboard.layout.saveFailed":
    "De dashboardindeling kon niet worden opgeslagen.",
  "dashboard.layout.resetDone":
    "Dashboard teruggezet naar de standaardindeling.",
  "dashboard.layout.resetFailed":
    "De dashboardindeling kon niet worden hersteld.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Deze indeling gebruikt een aantal kolommen dat de server niet accepteert.",
  "dashboard.layout.refusal.tooManyPanels":
    "Deze indeling heeft meer panelen dan de server toestaat.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Deze indeling noemt een paneel dat de server niet herkent.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Deze indeling plaatst hetzelfde paneel twee keer.",
  "dashboard.layout.refusal.outsideGrid":
    "Een paneel in deze indeling staat buiten het raster.",
  "dashboard.layout.refusal.sizeInvalid":
    "Een paneel in deze indeling heeft geen breedte of hoogte.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Een paneel in deze indeling heeft instellingen die de server niet kan opslaan.",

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
  "settings.securitySessionDuration": "Login geldig gedurende",
  "settings.securitySessionDurationInvalid":
    "De sessieduur moet een geheel getal van 1 tot 365 dagen zijn.",
  "settings.securityPasswordMinLengthInvalid":
    "Minimale wachtwoordlengte moet minstens {{min}} zijn.",
  "settings.openMediaServers": "Mediaservers openen",
  "settings.securitySkipLocalIps": "Overslaan voor lokale IP's",
  "settings.securitySkipLocalIpsHelp":
    "Wanneer ingeschakeld, kunnen aanroepers van 10.0.0.0/8, 172.16.0.0/12 of 192.168.0.0/16 Scryer gebruiken zonder in te loggen.",
  "settings.securityMcpEnabled": "MCP-server toestaan",
  "settings.securityMcpEnabledHelp":
    "Hiermee kunnen codeeragents de skills van Scryer via MCP op /mcp gebruiken met een API-sleutel. Als dit uit staat, wordt elke MCP-aanvraag geweigerd; API-sleutels blijven werken met de GraphQL-API.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED is ingesteld en bepaalt of de MCP-server antwoordt. De opgeslagen keuze geldt nadat de variabele is verwijderd.",
  "settings.securityLocalTrust": "Vertrouwen in het lokale netwerk",
  "settings.securityLocalTrustHelp":
    "Open beheerdersmodus en Overslaan voor lokale IP's vertrouwen een aanvraag vanwege het adres waar die vandaan komt. Deze instellingen beperken dat vertrouwen.",
  "settings.securityLocalTrustProxyWarning":
    "Onveilig achter een reverse proxy die clientadressen niet doorgeeft. Elke aanvraag komt dan binnen vanaf het lokale adres van de proxy en slaat de login over.",
  "settings.securityAuthlessProxyWarning":
    "Zonder login laat Scryer elke aanroeper vanaf een lokaal adres toe. Achter een reverse proxy die clientadressen niet doorgeeft, komt elke bezoeker binnen vanaf het lokale adres van de proxy en krijgt volledige toegang.",
  "settings.securityRestrictLocalTrustToProxies":
    "Doorgegeven adressen alleen van vertrouwde proxy's vertrouwen",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Als dit aan staat, geldt een vermelde vertrouwde proxy alleen als lokaal wanneer die een lokaal clientadres doorgeeft, en worden doorstuurheaders van andere aanroepers niet vertrouwd. Lokale aanroepers die rechtstreeks verbinden, gelden nog steeds als lokaal. Vereist minstens één vertrouwde proxy.",
  "settings.securityLocalTrustAllowedHosts": "Toegestane hostnamen",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Aanvragen die op hun adres worden vertrouwd, moeten een IP-adres, localhost, de host van de openbare URL of een van deze hostnamen noemen. Dit blokkeert DNS-rebinding. Eén naam per regel; laat leeg om de controle uit te schakelen.",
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
  "settings.securityAccessControl": "Toegangsbeheer",
  "profile.apiKeyMfaTitle": "Verifiëren om een API-sleutel te maken",
  "profile.apiKeyMfaDescription":
    "Voer een authenticator- of herstelcode in om door te gaan met het maken van je API-sleutel.",
  "profile.apiKeyMfaCode": "Authenticator- of herstelcode",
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
  "settings.indexerSearch": "Indexer-zoekfunctie",
  "settings.indexerClients": "Clientbeheer",
  "indexerClients.endpoints": "Endpoints",
  "indexerClients.existing": "Indexerclients",
  "indexerClients.none": "Nog geen indexerclients.",
  "indexerClients.key": "Sleutel",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "De sleutel voor {{name}} vernieuwen?",
  "indexerClients.revokeConfirmTitle": "De sleutel voor {{name}} intrekken?",
  "indexerClients.mfaTitle": "Verifiëren om indexerclients te wijzigen",
  "indexerClients.mfaDescription":
    "Voer een authenticator- of herstelcode in om door te gaan met het wijzigen van indexerclients.",
  "indexerClients.secretOnce":
    "Bewaar deze sleutel nu. Hij wordt niet opnieuw getoond.",
  "indexerClients.apiKey": "API-sleutel",
  "indexerClients.keyActive": "Sleutel actief",
  "indexerClients.keyRevoked": "Sleutel ingetrokken",
  "indexerClients.lastUsed": "Laatst gebruikt",
  "indexerClients.never": "Nooit",
  "indexerClients.outcome.caps": "Antwoord met mogelijkheden voorbereid",
  "indexerClients.outcome.search": "Zoekantwoord voorbereid",
  "indexerClients.outcome.partial": "Gedeeltelijk zoekantwoord voorbereid",
  "indexerClients.outcome.artifact": "Download opgehaald",
  "indexerClients.outcome.refused": "Aanvraag geweigerd",
  "indexerClients.outcome.unavailable": "Aanvraag tijdelijk niet beschikbaar",
  "indexerClients.outcome.failed": "Aanvraag mislukt",
  "indexerClients.outcome.unknown": "Resultaat niet beschikbaar",
  "indexerClients.edit": "Client bewerken",
  "indexerClients.rotate": "Sleutel vernieuwen",
  "indexerClients.revoke": "Sleutel intrekken",
  "indexerClients.create": "Client maken",
  "indexerClients.name": "Clientnaam",
  "indexerClients.protocols": "Toegestane protocollen",
  "indexerClients.grants": "Toegestane indexers",
  "indexerClients.allCategories": "Alle categorieën op deze indexer toestaan",
  "indexerClients.grantAll": "Elke indexer toestaan",
  "indexerClients.grantIndexer": "Indexer",
  "indexerClients.granted": "Toegestaan",
  "indexerClients.grantAllCategories": "Alle categorieën",
  "indexerClients.enableRequiresKey":
    "Vernieuw de sleutel voordat je deze client inschakelt.",
  "indexerClients.error.enableRequiresKey":
    "De sleutel van deze client is ingetrokken. Vernieuw de sleutel voordat je hem inschakelt.",
  "indexerClients.categories": "Toegestane categorieën",
  "indexerClients.noCategories":
    "Geen categorieën geselecteerd: deze indexer geeft geen resultaten aan de client.",
  "indexerClients.save": "Client opslaan",
  "indexerClients.keyChangeWarning":
    "De huidige sleutel en de bijbehorende ophaallinks werken direct niet meer. Werk de tool bij met een nieuwe sleutel om de toegang te herstellen.",
  "indexerClients.error.session":
    "Log in met je account om indexerclients te beheren. Overslaan van login voor lokale IP's geldt niet voor clientsleutels.",
  "indexerClients.error.permissions":
    "Alle applicatierechten zijn vereist om indexerclients te beheren.",
  "indexerClients.error.key":
    "De clientsleutel is ongeldig, ingetrokken of uitgeschakeld.",
  "indexerClients.error.unavailable":
    "Beheer van indexerclients is niet beschikbaar.",
  "indexerClients.error.missing":
    "Deze client bestaat niet meer. Vernieuw de clientlijst.",
  "indexerClients.error.changed":
    "Deze client is gewijzigd. Vernieuw de clientlijst en open hem opnieuw voordat je opslaat.",
  "indexerClients.error.name":
    "Voer een clientnaam van 1 tot 120 bytes in, zonder stuurtekens.",
  "indexerClients.error.grant":
    "Selecteer bestaande afzonderlijke indexers elk één keer, met geldige categoriebeperkingen.",
  "indexerClients.error.revision":
    "De revisiecapaciteit van deze client is uitgeput.",
  "settings.proxies": "Proxy's",
  "settings.proxyUsername": "Gebruikersnaam",
  "settings.proxyPassword": "Wachtwoord",
  "settings.proxyCredentialsStored": "Inloggegevens ingesteld",
  "settings.proxyCredentialUnchanged": "Ongewijzigd",
  "settings.proxyClearCredentials": "Opgeslagen inloggegevens wissen",
  "settings.proxyCredentialsHelp":
    "Inloggegevens worden versleuteld opgeslagen en nooit opnieuw getoond. Laat beide leeg als de proxy er geen nodig heeft.",
  "settings.proxyCredentialsStoredHelp":
    "Voor deze proxy zijn inloggegevens opgeslagen. Laat de velden leeg om ze te behouden, of typ nieuwe waarden om ze te vervangen.",
  "settings.proxyRemoteDns": "DNS bij de proxy omzetten",
  "settings.proxyRemoteDnsHelp":
    "DNS bij de proxy omzetten is het gedrag van socks5h: de proxy zoekt de doelhostnamen op in plaats van deze machine.",
  "settings.proxiesHelp":
    "Proxy's leiden het verkeer voor de indexers en downloadclients waaraan je ze toewijst. Een oplosser beantwoordt browserchallenges, een standaardproxy is een HTTP- of SOCKS-tussenstap, en een tunnel gebruikt een eigen transport.",
  "settings.proxyFamilySolver": "Oplosser",
  "settings.proxyFamilyStandard": "Standaard",
  "settings.proxyFamilyTunnel": "Tunnel",
  "settings.proxyFamilyOther": "Overig",
  "settings.proxyHealth": "Status",
  "settings.proxyLastError": "Laatste fout",
  "settings.proxyHealthHealthy": "Gezond",
  "settings.proxyHealthUnhealthy": "Niet gezond",
  "settings.proxyEmpty": "Geen proxy's geconfigureerd.",
  "settings.proxyTest": "Testen",
  "settings.proxyTestTitle": "{{name}} testen",
  "settings.proxyTestUrl": "Test-URL",
  "settings.proxyTestDescription":
    "Haal deze URL op via de opgeslagen proxy en toon het openbare IP-adres dat het endpoint meldt.",
  "settings.proxyTestSolverDescription":
    "Laat de oplosser deze URL ophalen en toon het uitgaande IP-adres. Dit controleert het ophalen, maar niet het oplossen van challenges of de route van ander Scryer-verkeer.",
  "settings.proxyTestRunning": "De uitgaande verbinding wordt getest…",
  "settings.proxyTestExitIp": "Uitgangs-IP van de proxy",
  "settings.proxyTestSolverIp": "Uitgangs-IP van de oplosser",
  "settings.proxyTestNoIp": "Het antwoord bevatte geen herkenbaar IP-adres.",
  "settings.proxyTimeout": "Time-out",
  "settings.proxyCreateNew": "Proxy verbinden",
  "settings.proxyCreate": "Proxy maken",
  "settings.proxyUpdate": "Proxy bijwerken",
  "settings.proxyDeleteConfirmDescription": "Proxy {{name}} verwijderen?",
  "settings.proxyValidation": "Een naam en een basis-URL zijn vereist.",
  "settings.proxyEndpoint": "Endpoint",
  "settings.proxyEndpointHelp":
    "ssh://host:poort. Als je de poort weglaat, wordt poort 22 gebruikt.",
  "settings.proxyAssignment": "Proxy",
  "settings.proxyDirect": "Rechtstreeks (geen proxy)",
  "settings.proxyMissing": "Ontbrekende proxy",
  "settings.proxyMissingHelp": "De toegewezen proxy is niet gevonden.",
  "settings.proxyDisabledHelp": "De toegewezen proxy is uitgeschakeld.",
  "settings.proxyDisabledSuffix": "(uitgeschakeld)",
  "settings.proxyClearPassword": "Opgeslagen wachtwoord wissen",
  "settings.proxyTunnelAuthHelp":
    "SSH vereist een gebruikersnaam en een Ed25519- of ML-DSA-privésleutel. Authenticatie met een wachtwoord wordt niet ondersteund.",
  "settings.proxyPrivateKey": "Privésleutel",
  "settings.proxyPrivateKeyHelp":
    "Ed25519- en ML-DSA-privésleutels (ssh-mldsa44-ed25519) worden ondersteund; maak er een met `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 of nieuwer) of `ssh-keygen -t ed25519` en plak de OpenSSH-privésleutel",
  "settings.proxyPrivateKeyStored": "Privésleutel ingesteld",
  "settings.proxyPrivateKeyUnchanged":
    "Er is een privésleutel opgeslagen. Plak een nieuwe om hem te vervangen.",
  "settings.proxyClearPrivateKey": "Opgeslagen privésleutel wissen",
  "settings.proxyPrivateKeyPassphrase": "Wachtwoordzin van de sleutel",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Alleen nodig als de privésleutel met een wachtwoordzin is beveiligd.",
  "settings.proxyHostKey": "Hostsleutel",
  "settings.proxyHostKeyPinnedAt": "Vastgezet op {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Nog niet vastgezet. De eerste geslaagde verbinding zet de hostsleutel van de server vast.",
  "settings.proxyHostKeyReset": "Hostsleutel opnieuw instellen",
  "settings.proxyHostKeyResetDescription":
    "Vergeet de vastgezette hostsleutel. De volgende verbinding vertrouwt en vastzet wat de server aanbiedt, dus doe dit alleen als je zeker weet dat de sleutel van de server echt is gewijzigd.",
  "settings.proxyValidationTunnelUsername":
    "Een tunnel heeft een gebruikersnaam nodig.",
  "settings.proxyValidationTunnelAuth":
    "Een SSH-tunnel heeft een Ed25519- of ML-DSA-privésleutel nodig.",
  "settings.downloadClientProxyHelp":
    "Elk soort proxy kan worden toegewezen. Een challenge-oplosser heeft geen effect op een native client, omdat de aanvragen daarvan niet door een plugin-guest worden gedaan.",
  "status.proxyCreated": "Proxy gemaakt.",
  "status.proxyUpdated": "Proxy bijgewerkt.",
  "status.proxyDeleted": "Proxy {{name}} verwijderd.",
  "status.proxyTestPassed": "Proxytest geslaagd.",
  "status.proxyTestFailed": "Proxytest mislukt.",
  "status.editingProxy": "Proxy {{name}} wordt bewerkt.",
  "status.proxyHostKeyReset":
    "Hostsleutel voor {{name}} opnieuw ingesteld. De volgende verbinding zet de server opnieuw vast.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:poort. Als je de poort weglaat, wordt poort 51820 gebruikt.",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard-sleutels zijn 32 bytes in base64, precies zoals `wg genkey` ze afdrukt (44 tekens die eindigen op `=`)",
  "settings.proxyPeerPublicKey": "Openbare sleutel van de peer",
  "settings.proxyPeerPublicKeyHelp":
    "De regel `PublicKey` uit de sectie `[Peer]` van de server. Een openbare sleutel is openbaar en wordt daarom volledig getoond.",
  "settings.proxyPresharedKey": "Vooraf gedeelde sleutel",
  "settings.proxyPresharedKeyHelp":
    "Optioneel. De regel `PresharedKey`, als de server er een gebruikt.",
  "settings.proxyPresharedKeyStored": "Vooraf gedeelde sleutel ingesteld",
  "settings.proxyPresharedKeyUnchanged":
    "Er is een vooraf gedeelde sleutel opgeslagen. Plak een nieuwe om hem te vervangen.",
  "settings.proxyClearPresharedKey":
    "Opgeslagen vooraf gedeelde sleutel wissen",
  "settings.proxyTunnelAddresses": "Adressen",
  "settings.proxyTunnelAddressesHelp":
    "De regel `Address` uit de sectie `[Interface]`, bijvoorbeeld 10.6.0.2/32. Eén per regel of gescheiden door komma's.",
  "settings.proxyTunnelDnsServers": "DNS-servers",
  "settings.proxyTunnelDnsServersHelp":
    "Optionele resolvers die via de tunnel worden bereikt, één per regel of gescheiden door komma's. Zonder resolver moeten bestemmingen via een IP-adres worden aangesproken.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Optioneel, tussen {{min}} en {{max}}. Laat leeg voor de standaardwaarde {{default}}.",
  "settings.proxyTunnelKeepalive": "Keepalive",
  "settings.proxyTunnelKeepaliveHelp":
    "Optioneel, in seconden. Laat leeg voor de standaardwaarde {{default}}, of stel 0 in om keepalive uit te schakelen.",
  "settings.proxyTunnelPublicKey": "Openbare sleutel van deze tunnel",
  "settings.proxyTunnelPublicKeyHelp":
    "Plak dit in de sectie `[Peer]` van de server als de regel `PublicKey`.",
  "settings.proxyTunnelPublicKeyPending":
    "Wordt opgeslagen nadat de privésleutel is opgeslagen.",
  "settings.proxyTunnelPublicKeyCopy": "Kopiëren",
  "settings.proxyImportConfig": "Een WireGuard-configuratie importeren",
  "settings.proxyImportConfigHelp":
    "Plak de volledige configuratie die je van je VPN-provider hebt gekregen, of kies het .conf-bestand, en de velden hieronder worden ermee ingevuld. Elk veld accepteert ook één losse geplakte regel.",
  "settings.proxyImportConfigApply": "Formulier invullen",
  "settings.proxyImportConfigFile": "Bestand kiezen",
  "status.proxyImportConfigFilled":
    "Het formulier is ingevuld vanuit de WireGuard-configuratie.",
  "status.proxyImportConfigUnreadable":
    "Dat lijkt geen WireGuard-configuratie.",
  "status.proxyImportConfigFirstPeer":
    "Er zijn {{count}} peers; alleen de eerste is geïmporteerd.",
  "status.proxyImportConfigIgnored":
    "{{keys}} genegeerd; een tunnelproxy gebruikt die niet.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard heeft een privésleutel nodig.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard heeft de openbare sleutel van de peer nodig.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard heeft minstens één interfaceadres nodig, bijvoorbeeld 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} lijkt geen WireGuard-sleutel: die zijn 32 bytes in base64, precies zoals `wg genkey` ze afdrukt (44 tekens die eindigen op `=`).",
  "settings.proxyValidationWireguardMtu":
    "De MTU van de tunnel moet tussen {{min}} en {{max}} liggen.",
  "settings.proxyValidationWireguardKeepalive":
    "Keepalive is een geheel aantal seconden, en 0 schakelt het uit.",
  "status.proxyTunnelPublicKeyCopied": "Openbare sleutel gekopieerd.",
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
  "settings.libraryRemoveRootsTitle": "Hoofdmappen verwijderen",
  "settings.libraryRemoveRootsConfirm":
    "Als je {{paths}} verwijdert, wordt ook elke titel daaronder uit de catalogus verwijderd. Mediabestanden op schijf worden niet verwijderd.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} titels)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} titel)",
  "settings.libraryRootsRemovedTitles":
    "Bibliotheek opgeslagen. Titels uit de catalogus verwijderd: {{count}}.",
  "settings.libraryEmpty": "Geen bibliotheken beschikbaar.",
  "settings.libraryCreated": "Bibliotheek aangemaakt.",
  "settings.librarySaved": "Bibliotheek opgeslagen.",
  "settings.libraryDeleted": "Bibliotheek verwijderd.",
  "settings.librarySaveFailed": "Bibliotheek opslaan mislukt.",
  "settings.libraryDeleteFailed": "Bibliotheek verwijderen mislukt.",
  "settings.libraryDeleteQueued":
    "De bibliotheek wordt verwijderd. Ze blijft in de lijst staan tot haar titels zijn verwijderd.",
  "settings.libraryDeleteProgressClearing":
    "Titelrecords wissen: {{processed}} van {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Titels verwijderen: {{processed}} van {{total}}",
  "settings.librarySettingsLoadFailed":
    "Bibliotheekinstellingen laden mislukt.",
  "settings.libraryRequiredAudioLabel": "Vereiste audio",
  "settings.libraryEffectiveAudio": "Effectief: {{value}}",
  "settings.libraryEffectiveValue": "Effectief: {{value}}",
  "settings.searchLanguages": "Zoektalen voor releases",
  "settings.searchLanguagesHelp":
    "Releasenamen waarop ook wordt gezocht, in volgorde. Automatische zoekopdrachten vallen erop terug; interactieve zoekopdrachten proberen ze allemaal.",
  "settings.searchAliases": "Aangepaste releasenamen",
  "settings.searchAliasesHelp": "Scheid namen met puntkomma's",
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
  "jobs.nothingToDo": "Niets te doen, gecontroleerd {{value}}",
  "jobs.startedAt": "Gestart {{value}}",
  "jobs.completedAt": "Voltooid {{value}}",
  "jobs.failedToTrigger": "Taak starten mislukt",
  "jobs.column.name": "Naam",
  "jobs.column.schedule": "Schema",
  "jobs.column.nextRun": "Volgende run",
  "jobs.column.lastRun": "Laatste run",
  "jobs.column.status": "Status",
  "jobs.action.run": "Uitvoeren",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Dit schema is niet meer geldig, dus het script wordt er niet volgens uitgevoerd. Bewerk het script om een nieuw schema te kiezen.",
  "jobs.scheduleReason.unknown":
    "Dit schema kan niet worden geëvalueerd, dus het script wordt er niet volgens uitgevoerd.",
  "jobs.action.runNow": "Nu uitvoeren",
  "jobs.cancelSearchRequested":
    "Annulering aangevraagd. De huidige zoekstap wordt afgerond voordat de overige stappen stoppen.",
  "jobs.cancelSearchNotRunning":
    "Deze zoekopdracht wordt niet meer uitgevoerd.",
  "jobs.cancelSearchFailed": "De zoekopdracht annuleren is mislukt.",
  "jobs.action.runArtworkNow": "Nu uitvoeren (schema overslaan)",
  "jobs.status.idle": "Inactief",
  "jobs.status.queued": "In wachtrij",
  "jobs.status.discovering": "Ontdekken",
  "jobs.status.running": "Actief",
  "jobs.status.completed": "Voltooid",
  "jobs.status.warning": "Waarschuwing",
  "jobs.status.failed": "Mislukt",
  "jobs.status.paused": "Gepauzeerd",
  "jobs.status.cancelling": "Wordt geannuleerd",
  "jobs.status.cancelled": "Geannuleerd",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} downloadwerkruimte(n) bevatten {{bytes}} bytes aan uitgepakte archieven",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} download(s) konden bij elke poging niet worden uitgepakt; probeer hun import opnieuw om het nog eens te proberen",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "{{unmarked}} item(s) in de .scry-ex-mappen van bibliotheekhoofdmappen zijn niet door Scryer gemaakt en blijven staan",
  "jobs.triggerSource.manual": "Handmatig",
  "jobs.triggerSource.scheduledStartup": "Gepland bij opstarten",
  "jobs.triggerSource.scheduledInterval": "Gepland interval",
  "jobs.triggerSource.scheduledDaily": "Dagelijks gepland",
  "jobs.triggerSource.systemInternal": "Systeem intern",
  "jobs.triggerSource.rule": "Regel",
  "jobs.triggerSource.qualityProfile": "Kwaliteitsprofiel",
  "jobs.builtin.title": "Takenschema",
  "jobs.custom.title": "Jouw taken",
  "jobs.custom.description":
    "Scripts die je volgens een schema of op aanvraag uitvoert.",
  "jobs.custom.add": "Taak toevoegen",
  "jobs.custom.addTitle": "Taak toevoegen",
  "jobs.custom.editTitle": "Taak bewerken",
  "jobs.custom.editorDescription":
    "Schrijf een script of verwijs naar een script op schijf en kies dan wanneer het wordt uitgevoerd.",
  "jobs.custom.empty":
    "Nog geen taken. Voeg een script toe om het volgens een schema uit te voeren.",
  "jobs.custom.edit": "Taak bewerken",
  "jobs.custom.enable": "Taak inschakelen",
  "jobs.custom.disable": "Taak uitschakelen",
  "jobs.custom.disabled": "Uitgeschakeld",
  "jobs.custom.delete": "Taak verwijderen",
  "jobs.custom.capturedOutput": "Vastgelegde uitvoer",
  "jobs.custom.noOutput": "Nog geen runs met vastgelegde uitvoer.",
  "jobs.custom.started": "Gestart",
  "jobs.custom.duration": "Duur",
  "jobs.custom.exitCode": "Exitcode",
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
  "settings.qualityProfileInheritNamed": "Overerven van globaal ({{name}})",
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
  "settings.acquisitionWalkIntensity": "Intensiteit van de zoekronde",
  "settings.acquisitionWalkIntensityHelp":
    "Hoeveel van de machine de zoekronde mag gebruiken. Normaal schakelt vanzelf over naar Rustig zodra meer dan 10.000 items ontbreken of onder hun cutoff zitten, zodat een grote bibliotheek op de achtergrond blijft. Gretig schakelt nooit over.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Rustig: ongeveer een tiende van de tijd, één titel tegelijk",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normaal: ongeveer een vijfde van de tijd, twee titels tegelijk",
  "settings.acquisitionWalkIntensity.EAGER":
    "Gretig: ongeveer de helft van de tijd, vier titels tegelijk",
  "settings.acquisitionMaxScopesPerCycle": "Max. items geëvalueerd per cyclus",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Evaluatielimiet voor één ophaalcyclus. Indexer-rate limits — niet dit aantal — bepalen het werkelijke verzoektarief.",
  "settings.acquisitionReconvergeDays": "Opnieuw convergeren na (dagen)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 schakelt het uit (aanbevolen): geconvergeerde items worden via RSS gevolgd. Schakel alleen in als noodmaatregel wanneer een feed onvolledig blijkt.",
  "settings.movieAvailability": "Filmbeschikbaarheid",
  "settings.libraryMovieAvailabilityDescription":
    "Overschrijf de beschikbaarheidsinstellingen van het facet Films voor deze bibliotheek. Elke film kan nog steeds zijn eigen minimale beschikbaarheid instellen.",
  "settings.movieAvailabilityFacetDescription":
    "Wanneer automatisch zoeken naar een film begint. Elke filmbibliotheek kan deze instellingen overschrijven, en elke film kan zijn eigen minimale beschikbaarheid instellen.",
  "settings.movieDefaultAvailability": "Standaard minimale beschikbaarheid",
  "settings.movieDefaultAvailabilityHelp":
    "Geldt voor elke film die geen eigen minimale beschikbaarheid instelt.",
  "settings.movieReleaseMarket": "Releasemarkt",
  "settings.movieReleaseMarketHelp":
    "Landcode van twee letters volgens ISO-3166, gebruikt om bioscoop-, digitale en fysieke releasedatums te kiezen.",
  "settings.movieAvailabilityDelay": "Beschikbaarheidsverschuiving (dagen)",
  "settings.movieAvailabilityDelayHelp":
    "Negatieve waarden maken vroeger ophalen mogelijk; positieve waarden stellen het uit. Nul begint op de releasedatum.",
  "settings.movieAvailabilityStatus.available": "Beschikbaar",
  "settings.movieAvailabilityStatus.waiting": "Wachten",
  "settings.movieAvailabilityStatus.unknown": "Onbekend",
  "settings.movieAvailability.known": "Bekende datum",
  "settings.movieAvailability.estimated": "Geschatte datum",
  "settings.movieAvailability.reason.available":
    "De gekozen drempel is bereikt.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Releasedatums zijn nog niet bekend.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Datums voor de gekozen markt worden vernieuwd.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "De bioscooprelease is onbekend.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "De datum van de digitale of fysieke release is onbekend.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "De bekende datum van de thuisrelease kon niet worden gelezen.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Geschat op basis van de vroegste digitale of fysieke release in een willekeurige markt.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Geschat op 90 dagen na de vroegste bioscooprelease in een willekeurige markt.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Geschat op basis van de vroegste bioscooprelease in een willekeurige markt.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Geschat op basis van de vroegste thuisrelease in een willekeurige markt.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Wachten op de releasedatum.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "De effectieve releasedatum valt buiten het bereik.",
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
  "settings.seedingProfileNameRequired": "Voer een naam in voor dit profiel.",
  "settings.seedingProfileRatioInvalid":
    "Voer een getal van nul of meer in, of laat leeg.",
  "settings.seedingProfileDurationInvalid":
    "Voer een duur in zoals 90m, 36h, 1d 12h of 2w, of laat leeg.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Voer een geheel getal van 0 of meer in, of laat leeg.",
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
  "settings.seedingProfileSeasonPackOverride": "Overschrijven",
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
  "settings.watchHistory": "Kijkgeschiedenis",
  "settings.watchHistoryNotRead": "Nog niet gelezen",
  "settings.watchHistoryLastFullRead": "Laatst volledig gelezen {{time}}",
  "settings.watchHistoryIncomplete": "Laatste keer onvolledig gelezen",
  "settings.watchHistoryIncompleteHelp":
    "Levenscyclusregels behandelen de kijkgeschiedenis als onbekend totdat elke ingeschakelde mediaserver volledig is gelezen. Reden: {{reason}}",
  "settings.watchHistorySignalCount":
    "{{count}} bekeken items van {{accounts}} gekoppelde accounts",
  "settings.watchHistoryDisabled": "Niet gelezen zolang uitgeschakeld",
  "settings.watchHistoryStale": "Verouderd",
  "settings.watchHistoryStaleHelp":
    "Levenscyclusregels behandelen de kijkgeschiedenis als onbekend totdat elke ingeschakelde mediaserver recent volledig is gelezen.",
  "settings.watchSyncReason.credentialMissing":
    "Er is geen API-sleutel opgeslagen voor deze verbinding.",
  "settings.watchSyncReason.providerUnsupported":
    "Dit type mediaserver ondersteunt het lezen van kijkgeschiedenis niet.",
  "settings.watchSyncReason.baseUrlInvalid":
    "De basis-URL van de verbinding is geen bruikbaar adres.",
  "settings.watchSyncReason.plexServerNotSelected":
    "Er is geen Plex-server gekozen voor deze verbinding.",
  "settings.watchSyncReason.plexServerUnreachable":
    "De gekozen Plex-server staat niet bij het account, of vermeldt geen adres waarop hij bereikbaar is.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "Een gekoppeld Plex-account heeft een id dat de server niet kan opzoeken.",
  "settings.watchSyncReason.participantIdMissing":
    "Een gekoppeld account heeft geen gebruikers-id op de mediaserver.",
  "settings.watchSyncReason.accessDenied":
    "De mediaserver weigerde de toegang.",
  "settings.watchSyncReason.requestRejected":
    "De mediaserver weigerde de aanvraag.",
  "settings.watchSyncReason.requestFailed":
    "De mediaserver kon niet worden bereikt.",
  "settings.watchSyncReason.responseUnreadable":
    "De mediaserver stuurde een antwoord dat Scryer niet kon lezen.",
  "settings.watchSyncReason.itemsUnreadable":
    "Sommige bekeken items konden niet worden gelezen.",
  "settings.watchSyncReason.pagingNotHonoured":
    "De mediaserver gaf de kijkgeschiedenis niet pagina voor pagina terug zoals gevraagd.",
  "settings.watchSyncReason.filterNotHonoured":
    "De mediaserver gaf niet-bekeken items terug toen om bekeken items werd gevraagd.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Sommige bekeken films konden niet aan een bibliotheektitel worden gekoppeld.",
  "settings.watchSyncReason.unplacedFavorites":
    "Sommige favorieten konden niet aan media in de bibliotheek worden gekoppeld, dus de favorieten van dat account gelden niet als bekend.",
  "settings.watchSyncReason.storeFailed":
    "Scryer kon de gelezen kijkgeschiedenis niet opslaan.",
  "settings.watchSyncReason.sourceUnavailable":
    "Het lezen van kijkgeschiedenis is niet beschikbaar in deze build.",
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
  "settings.renameTokenTitleWithArticle":
    "Titel met een lidwoord aan het begin dat naar het einde is verplaatst volgens de metadatataal",
  "settings.renameTokenTitleFirstCharacter":
    "Eerste letter of cijfer na taalbewust sorteren op lidwoord; behoudt niet-Latijnse tekens en valt terug op _",
  "rename.namingLanguage": "Naamgevingstaal: {{language}}",
  "rename.organizingFolderChanges":
    "Titels waarvan de ordeningsmap verandert: {{count}}",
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
  "settings.renameTokenAudioLanguages": "Talen van audiosporen (bijv. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Bitdiepte van video (bijv. 10)",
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
  "settings.featuresHeader": "Functies",
  "settings.apiExplorerLabel": "API-verkenner inschakelen",
  "settings.apiExplorerHelp":
    "Voegt GraphiQL toe aan het navigatie-item API voor gebruikers met Systeeminstellingen beheren. Aanvragen worden uitgevoerd met de bibliotheekrechten van de API-sleutel of OAuth.",
  "apiExplorer.accessMode": "Toegang als",
  "apiExplorer.renameTab": "Tabblad hernoemen",
  "apiExplorer.tabName": "Naam van tabblad",
  "apiExplorer.apiKey": "API-sleutel",
  "apiExplorer.oauth": "OAuth-app",
  "apiExplorer.apiKeyHelp":
    "Je app- en bibliotheekrechten, zonder interactieve accounttoegang. Abonnementen zijn niet beschikbaar.",
  "apiExplorer.oauthHelp":
    "Alleen je bibliotheekrechten. App-instellingen en accountbewerkingen zijn niet beschikbaar.",
  "apiExplorer.sessionHelp":
    "Gebruikt je huidige sessie. Geen inloggegevens of clientinstellingen nodig.",
  "settings.experimentalFeaturesLabel": "Experimentele functies inschakelen",
  "settings.experimentalFeaturesHelp":
    "Experimentele functies kunnen op elk moment zonder aankondiging veranderen. We doen ons best om compatibel te blijven met eerdere wijzigingen, maar kunnen dat niet garanderen.",
  "settings.personalizedDiscoveryLabel": "Gepersonaliseerd ontdekken",
  "settings.personalizedDiscoveryHelp":
    "Stuurt een samenvatting van je bibliotheek naar de metadatagateway, zodat Ontdekken titels kan aanbevelen op basis van wat je hebt. Schakel uit om Ontdekken te beperken tot openbare feeds.",
  "settings.disabledFacetsLabel": "Mediatypen",
  "settings.disabledFacetsHelp":
    "Schakel een mediatype uit voor iedereen. Het verdwijnt uit navigatie, Ontdekken, zoeken en keuzelijsten, en de zoekopdrachten, scans en vernieuwingen ervan stoppen. Titels die je al hebt, blijven bereikbaar.",
  "settings.disabledFacetsLastEnabled":
    "Er moet minstens één mediatype ingeschakeld blijven.",
  "settings.srrdbFilenameRecoveryLabel":
    "Versluierde bestandsnamen herstellen via srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Wanneer een automatische import uit SABnzbd of NZBGet videobestanden met versluierde namen bevat, stuurt Scryer de CRC-32-controlesom en grootte van elk bestand naar srrdb.com, een dienst van derden, om de oorspronkelijke bestandsnaam op te zoeken. Verder wordt niets over je bibliotheek of het bestand verstuurd. Bestanden op schijf worden nooit hernoemd.",
  "discovery.personalizedDisabled":
    "Gepersonaliseerd ontdekken is uitgeschakeld voor deze instantie.",
  "discovery.browseBy.action": "Actie",
  "discovery.browseBy.adventure": "Avontuur",
  "discovery.browseBy.comedy": "Komedie",
  "discovery.browseBy.crime": "Misdaad",
  "discovery.browseBy.documentary": "Documentaires",
  "discovery.browseBy.drama": "Drama",
  "discovery.browseBy.family": "Familie",
  "discovery.browseBy.fantasy": "Fantasy",
  "discovery.browseBy.history": "Geschiedenis",
  "discovery.browseBy.horror": "Horror",
  "discovery.browseBy.mystery": "Mysterie",
  "discovery.browseBy.romance": "Romantiek",
  "discovery.browseBy.science-fiction": "Sciencefiction",
  "discovery.browseBy.thriller": "Thrillers",
  "discovery.browseBy.war": "Oorlog",
  "discovery.browseBy.western": "Westerns",
  "discovery.browseBy.sports": "Sport",
  "discovery.browseBy.supernatural": "Bovennatuurlijk",
  "discovery.browseBy.coming-of-age": "Coming-of-age",
  "discovery.browseBy.found-family": "Gekozen familie",
  "discovery.browseBy.revenge": "Wraak",
  "discovery.browseBy.heist": "Overvallen",
  "discovery.browseBy.time-travel": "Tijdreizen",
  "discovery.browseBy.dystopia": "Dystopie",
  "discovery.browseBy.cyberpunk": "Cyberpunk",
  "discovery.browseBy.superhero": "Superhelden",
  "discovery.browseBy.vampire": "Vampiers",
  "discovery.browseBy.zombie": "Zombies",
  "discovery.browseBy.survival": "Overleven",
  "discovery.browseBy.space": "Ruimte",
  "discovery.browseBy.detective": "Detectives",
  "discovery.browseBy.organized-crime": "Georganiseerde misdaad",
  "discovery.browseBy.period-drama": "Kostuumdrama's",
  "discovery.browseBy.psychological": "Psychologisch",
  "discovery.browseBy.mythology": "Mythologie",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Vechtsport",
  "discovery.browseBy.music": "Muziek",
  "discovery.browseBy.workplace": "Werkvloer",
  "discovery.browseBy.medical": "Medisch",
  "discovery.browseBy.military": "Militair",
  "discovery.browseBy.spy": "Spionnen",
  "discovery.browseBy.royal-politics": "Koninklijke intriges",
  "discovery.browseBy.first-love": "Eerste liefde",
  "discovery.browseBy.forbidden-love": "Verboden liefde",
  "discovery.browseBy.lgbtq": "LHBTQ+",
  "discovery.browseBy.samurai": "Samoerai",
  "discovery.browseBy.magical-girl": "Magical girls",
  "discovery.browseBy.genreHeading": "Bladeren op genre",
  "discovery.browseBy.themeHeading": "Bladeren op thema",
  "discovery.browseBy.titleCount": "{{count}} titels",
  "discovery.railScroll.right": "{{heading}}: naar rechts scrollen",
  "discovery.railScroll.left": "{{heading}}: naar links scrollen",
  "discovery.section.seeAll": "Alles bekijken",
  "discovery.section.seeAllLabel": "Alles bekijken: {{section}}",
  "discovery.section.backToDiscovery": "Terug naar Ontdekken",
  "discovery.section.titleCount": "{{count}} titels",
  "discovery.section.sortLabel": "Sorteren op",
  "discovery.section.sort.relevance": "Relevantie",
  "discovery.section.sort.popularity": "Populariteit",
  "discovery.section.sort.rating": "Beoordeling",
  "discovery.section.sort.releaseDate": "Releasedatum",
  "discovery.section.sort.title": "Titel",
  "discovery.section.hideOwned": "In bezit verbergen",
  "discovery.section.hideRequested": "Aangevraagd verbergen",
  "discovery.section.empty": "Geen titels voldoen aan deze filters.",
  "discovery.section.loadMore": "Meer laden",
  "discovery.section.preferenceSaveFailed":
    "De rastervoorkeur kon niet worden opgeslagen.",
  "settings.keepHistoryForever": "Geschiedenis altijd bewaren",
  "settings.historyRetentionDaysHeader": "Geschiedenis bewaren gedurende",
  "settings.historyRetentionDaysSuffix": "dagen",
  "settings.securitySessionDurationSuffix": "dagen",
  "settings.generalSaved": "Algemene instellingen opgeslagen.",
  "settings.verificationDepthHelp":
    "Hoe grondig Scryer een gekopieerd bestand controleert voordat het de bron aanraakt.",
  "settings.verificationDepthLabel": "Verificatiediepte",
  "settings.verificationDepthFull": "Volledig teruglezen",
  "settings.verificationDepthFullHelp":
    "Leest de kopie volledig terug en vergelijkt die met de controlesom die tijdens het kopiëren is berekend.",
  "settings.verificationDepthQuick": "Snelle controle (standaard)",
  "settings.verificationDepthQuickHelp":
    "Vergelijkt de bestandsgrootte en steekproeven van het begin en einde van de inhoud. Sneller, maar met een zwakkere garantie.",
  "settings.verificationDepthSaved": "Verificatiediepte opgeslagen.",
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
  "settings.metadataLanguageMismatch":
    "Titels en beschrijvingen worden in deze taal opgehaald: {{current}}.",
  "settings.metadataLanguageApply": "{{language}} gebruiken voor metadata",
  "theme.label": "Thema",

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
  "search.addToAnotherLibrary": "Aan een andere bibliotheek toevoegen",
  "search.requestForAnotherLibrary": "Aanvragen voor een andere bibliotheek",
  "search.chooseLibraryToView":
    "Kies een bibliotheek om {{name}} in te bekijken",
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
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Er is nog geen releasedatum bekend. Automatische zoekopdrachten wachten tot die er is.",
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
  "search.monitorType.firstSeason": "Eerste seizoen",
  "search.monitorType.pilot": "Pilotaflevering",
  "search.monitorType.allSeasonPilots": "Eerste aflevering van elk seizoen",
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
  "toast.viewInActivity": "Bekijken in activiteit",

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
  "title.moveAction": "Verplaatsen",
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
  "title.contextPopular": "Populair",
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
  "title.clearBlockedRelease": "{{releaseName}} van de blokkeerlijst halen",
  "title.clearBlockedReleaseHint":
    "Haal deze release van de blokkeerlijst zodat hij opnieuw kan worden opgehaald",
  "title.markedBadFile": "Als slecht gemarkeerd",
  "title.badFileEntry": "Slecht bestand ({{size}})",
  "title.unmarkBadFile":
    "Markering als slecht bestand opheffen voor {{releaseName}}",
  "title.unmarkBadFileAction": "Markering als slecht opheffen",
  "title.unmarkBadFileHint":
    "Hef de markering van dit bestand op zodat dezelfde inhoud opnieuw kan worden geïmporteerd.",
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
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "{{count}} Usenet-release(s) verborgen, geen ingeschakelde Usenet-downloadclient: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "{{count}} torrentrelease(s) verborgen, geen ingeschakelde torrent-downloadclient: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "{{count}} release(s) voor directe download verborgen, geen ingeschakelde HTTP-downloadclient: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "{{count}} Usenet-release(s) verborgen, de plugin van een ingeschakelde downloadclient is niet geladen: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "{{count}} torrentrelease(s) verborgen, de plugin van een ingeschakelde downloadclient is niet geladen: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "{{count}} release(s) voor directe download verborgen, de plugin van een ingeschakelde downloadclient is niet geladen: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "{{count}} release(s) verborgen, geen ingeschakelde downloadclient accepteert ze: {{names}}",
  "indexerSearch.skipReason.queryBudget": "Boven de querylimiet",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Boven de querylimiet tot {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Boven de querylimiet, opnieuw over {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Deels doorzocht: de querylimiet hield de overige verzoeken tegen. Resultaten van de verzonden verzoeken blijven behouden.",
  "indexerSearch.caps.fresh": "Mogelijkheden uit gecachte momentopname",
  "indexerSearch.caps.managed": "Mogelijkheden van beheerde indexer",
  "indexerSearch.caps.refreshed": "Mogelijkheden vernieuwd",
  "indexerSearch.caps.stale": "Eerdere mogelijkheden worden gebruikt",
  "indexerSearch.caps.permissive":
    "Mogelijkheden onbekend; gevraagde zoekopdracht wordt geprobeerd",
  "indexerSearch.caps.provider": "Mogelijkheden opgegeven door provider",
  "indexerSearch.caps.unknown": "Bron van mogelijkheden niet beschikbaar",
  "indexerSearch.caps.refreshFailed": "Vernieuwen van mogelijkheden mislukt",
  "indexerSearch.caps.refreshDeferred":
    "Vernieuwen van mogelijkheden uitgesteld",
  "indexerSearch.caps.refreshUnavailable":
    "Vernieuwen van mogelijkheden niet beschikbaar",
  "indexerSearch.caps.retryAfter":
    "Wachttijd van provider voor nieuwe poging: {{seconds}} seconden",
  "indexerSearch.refine.title": "Verfijnen",
  "indexerSearch.refine.reset": "Herstellen",
  "indexerSearch.facet.protocol": "Protocol",
  "indexerSearch.facet.resolution": "Resolutie",
  "indexerSearch.facet.source": "Bron",
  "indexerSearch.facet.videoCodec": "Videocodec",
  "indexerSearch.facet.audioCodec": "Audiocodec",
  "indexerSearch.facet.audioChannels": "Audiokanalen",
  "indexerSearch.facet.audio": "Audio & HDR",
  "indexerSearch.facet.flags": "Kenmerken",
  "indexerSearch.facet.indexer": "Indexer",
  "indexerSearch.facet.size": "Grootte",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× upload",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}} getoond",
  "indexerSearch.sort.label": "Sorteren",
  "indexerSearch.column.release": "Release",
  "indexerSearch.column.indexer": "Indexer",
  "indexerSearch.column.size": "Grootte",
  "indexerSearch.column.age": "Leeftijd",
  "indexerSearch.column.peers": "Peers / opgehaald",
  "indexerSearch.row.select": "Release selecteren",
  "indexerSearch.row.grab": "Ophalen",
  "indexerSearch.row.download": "Bestand downloaden",
  "indexerSearch.download.unavailable":
    "Deze release is een magnetlink en heeft geen bestand om te downloaden",
  "indexerSearch.row.expand": "Details tonen",
  "indexerSearch.row.collapse": "Details verbergen",
  "indexerSearch.row.grabs": "{{count}} keer opgehaald",
  "indexerSearch.row.swarm":
    "{{seeders}} seeders · {{leechers}} leechers · {{peers}} peers",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Releasedetails",
  "indexerSearch.detail.publishDate": "Gepubliceerd",
  "indexerSearch.detail.releaseGroup": "Releasegroep",
  "indexerSearch.detail.openOnIndexer": "Openen op indexer",
  "indexerSearch.detail.notAvailable": "Niet gemeld",
  "indexerSearch.detail.leechers": "Leechers",
  "indexerSearch.detail.volumeFactors": "Download-/uploadfactor",
  "indexerSearch.detail.minimumSeedRatio": "Minimale seedratio",
  "indexerSearch.detail.minimumSeedTime": "Minimale seedtijd",
  "indexerSearch.age.hours": "{{count}} u",
  "indexerSearch.age.days": "{{count}} d",
  "indexerSearch.age.months": "{{count}} mnd",
  "indexerSearch.age.years": "{{count}} j",
  "indexerSearch.footer.selected": "{{count}} geselecteerd",
  "indexerSearch.footer.grabSelected": "Selectie ophalen",
  "indexerSearch.footer.downloadSelected": "{{count}} downloaden",
  "indexerSearch.empty.prompt":
    "Voer een zoekopdracht in en doorzoek je indexers.",
  "indexerSearch.empty.searching": "Indexers doorzoeken…",
  "indexerSearch.empty.noResults": "Geen releases gevonden.",
  "grabDialog.title.one": "Release ophalen",
  "grabDialog.title.many": "{{count}} releases ophalen",
  "grabDialog.summary.mix": "MIX",
  "grabDialog.summary.mixed": "{{count}} geselecteerde releases",
  "grabDialog.assign.label": "Toewijzen aan titel",
  "grabDialog.assign.placeholder": "Doorzoek de titels in je bibliotheek…",
  "grabDialog.assign.count": "{{shown}} van {{total}} titels",
  "grabDialog.assign.loading": "Titels zoeken…",
  "grabDialog.assign.empty": "Geen bibliotheektitel gevonden.",
  "grabDialog.gap.missing": "{{count}} ontbrekend",
  "grabDialog.gap.complete": "Compleet",
  "grabDialog.gap.wanted": "Gezocht",
  "grabDialog.season": "Seizoen",
  "grabDialog.episode": "Aflevering",
  "grabDialog.episodic.help":
    "Laat beide leeg, dan leest Scryer het seizoen en de aflevering uit de releasenaam.",
  "grabDialog.episodic.incomplete":
    "Vul zowel een seizoen als een aflevering in, of laat beide leeg.",
  "grabDialog.assign.suggested": "Voorgestelde titels",
  "grabDialog.routing.loading": "Downloadclients bepalen…",
  "grabDialog.routing.single": "1 release",
  "grabDialog.routing.group": "{{count}} releases",
  "grabDialog.category": "Categorie",
  "grabDialog.category.default": "Standaard van de client",
  "grabDialog.footer.partial": "{{count}} verstuurd",
  "grabDialog.cta.grab": "Ophalen",
  "grabDialog.client": "Downloadclient",
  "grabDialog.client.placeholder": "Kies een downloadclient",
  "grabDialog.client.none": "Er is geen downloadclient ingeschakeld.",
  "grabDialog.option.replace":
    "Het bestaande bestand vervangen door deze release",
  "grabDialog.option.acknowledge":
    "Ik begrijp dat deze release wordt afgewezen door {{codes}}",
  "grabDialog.conflict": "{{name}} heeft al een download die bezig is.",
  "grabDialog.status.unlinked": "{{name}} naar {{client}} gestuurd",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "Die release staat niet meer in een actieve zoekopdracht. Voer de zoekopdracht opnieuw uit.",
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
  "title.inheritQualityProfile": "Overnemen ({{name}})",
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
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Automatische back-ups vereisen een back-upsleutel.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "De sleutel voor automatische back-ups kan niet worden gewist zolang automatische back-ups aanstaan. Zet automatische back-ups eerst uit.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "De sleutel voor automatische back-ups kan niet in hetzelfde verzoek worden vervangen en gewist.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "De sleutel voor automatische back-ups moet minstens 8 tekens zonder witruimte bevatten.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "Het back-uppad moet een map zijn.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "Het back-uppad is niet beschrijfbaar.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Kan dit kwaliteitsprofiel niet verwijderen, omdat het de algemene standaard is.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Kan dit kwaliteitsprofiel niet verwijderen, omdat een bibliotheek het toestaat voor aanvragen.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Kan dit kwaliteitsprofiel niet verwijderen, omdat een bibliotheek het gebruikt.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Kan dit kwaliteitsprofiel niet verwijderen, omdat het het ingestelde profiel voor een mediatype is.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Kan dit kwaliteitsprofiel niet verwijderen, omdat openstaande media-aanvragen het gebruiken.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Kan dit kwaliteitsprofiel niet verwijderen, omdat titels het gebruiken.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Kan vertrouwde proxy's niet tegelijk opslaan en resetten.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "De kolommen van de catalogusweergave moeten overeenkomen met de opgeslagen apparaatklasse en het facet.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "De bundel met vertrouwde certificaten bevatte geen leesbaar X.509-certificaat.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Wijzig het standaardwachtwoord van admin voordat je formulierlogin inschakelt.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Stel een ingeschakelde login voor een volledige beheerder in voordat je formulierlogin inschakelt.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Het bereikplafond per convergentiecyclus moet minstens 1 zijn.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Dit mediatype heeft geen standaardbibliotheek.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "De standaardbeschikbaarheid van films moet announced, in_cinemas of released zijn.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "De id van het vertragingsprofiel is vereist.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Een vertragingsprofiel noemt een onbekende bibliotheek.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Het vertragingsprofiel is niet gevonden.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Elke routeringsvermelding voor downloadclients moet een downloadclient noemen.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Elk item met een vertrouwd certificaat moet precies één X.509-certificaat bevatten.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Kon de back-upmap niet aanmaken.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Kon de afsluitende PEM-inhoud van het vertrouwde certificaat niet verwerken.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Kon het PEM-blok van het vertrouwde certificaat niet verwerken.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Kon het testbestand in het back-uppad niet verwijderen.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "Formulierlogin kan niet worden uitgeschakeld zolang SCRYER_DISABLE_DEFAULT_ADMIN true is, omdat werken zonder login het standaardaccount admin gebruikt; verwijder eerst die instelling en herstart.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "Het aantal bewaardagen voor de geschiedenis moet minstens 1 zijn.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "De maximale grootte van de afbeeldingscache moet minstens 1 MiB zijn.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Elke routeringsvermelding voor indexers moet een indexer noemen.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "De taal moet een taalcode zijn van maximaal 16 letters, cijfers of koppeltekens.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "Je hebt geen toegang tot deze bibliotheek.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "De bibliotheek is niet gevonden.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "Een limiet is vereist en moet groter dan nul zijn.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "Er is minstens één wijziging in een media-instelling vereist.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "De metadatataal moet een van eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces of rus zijn.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "‘Specials & OVA's monitoren’ is alleen beschikbaar voor animebibliotheken.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "De tabelinstellingen voor films kunnen geen afleveringenkolom bevatten.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Instellingen voor filmbeschikbaarheid vereisen een filmbibliotheek.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Instellingen voor filmbeschikbaarheid vereisen het bereik movie.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "De releasemarkt voor films moet een landcode van twee letters volgens ISO-3166 zijn.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "De interpreter moet een absoluut pad zijn of een opdrachtnaam zonder padscheidingstekens.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "De kleur moet een hexadecimale kleur in de vorm #RRGGBB zijn.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "De minimale wachtwoordlengte moet minstens 8 zijn.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "De rechtengroep is ongeldig: het numerieke groeps-id valt buiten het bereik.",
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
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Twee kwaliteitsprofiel-id's verschillen alleen in hoofdlettergebruik.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Dit kwaliteitsprofiel-id is dubbelzinnig, omdat profiel-id's alleen in hoofdlettergebruik verschillen.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "Een kwaliteitsprofiel-id is vereist.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Het kwaliteitsprofiel is niet gevonden.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "Het kwaliteitsprofiel is onbekend.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "Het pad van de prullenbak is onveilig of overlapt met beheerde media.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "De bewaartermijn van de prullenbak moet tussen 1 en 3650 dagen liggen.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Een kwaliteitsprofiel voor aanvragen is onbekend.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "De vangnetinterval voor opnieuw convergeren mag niet negatief zijn.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Het pad van de hoofdmap is vereist.",
  "error.reason.SETTINGS_ROOT_REQUIRED": "Er is minstens één hoofdmap vereist.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Seizoensmappen zijn alleen geldig voor serie- en animebibliotheken.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Sjablonen voor seizoensmappen worden alleen ondersteund voor series en anime.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "De sessieduur moet tussen 1 en 365 dagen liggen.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "Deze instellingswaarde is ongeldig. Een rechtenmasker is een octaal getal van 3 of 4 cijfers.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "Een bron is vereist.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "De minimale scorepercentages voor ondertitels moeten tussen 0 en 100 liggen.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "Het zoekinterval voor ondertitels moet minstens 1 uur zijn.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "De maximale verschuiving voor ondertitelsynchronisatie mag niet negatief zijn.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "De drempelpercentages voor ondertitelsynchronisatie moeten tussen 0 en 100 liggen.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "De volgorde van een tabelkolom moet groter dan of gelijk aan 0 zijn.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Een tabelkolom wordt niet ondersteund.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "De afbeeldingscache van titels wordt al vernieuwd.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "De bundel met vertrouwde certificaten moet PEM-gecodeerde X.509-certificaten bevatten.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "De bundel met vertrouwde certificaten mag alleen PEM-blokken met X.509-certificaten bevatten.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Er moet minstens één mediatype zichtbaar blijven.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Er moet minstens één mediatype ingeschakeld blijven.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Dit mediatype is uitgeschakeld voor deze instantie.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "De kolominstellingen van een tabel bevatten dezelfde kolom meer dan eens.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "Je hebt geen rechten om kwaliteitsprofielen te bekijken.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "Je hebt geen rechten om de prullenbakinstellingen te bekijken.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "Je hebt geen rechten om de verificatie-instellingen te bekijken.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "De archiefplugin ondersteunt dit archiefformaat voor ondertitels niet.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "De uitvoer van de archiefplugin viel buiten de uitvoermap.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "Het ondertitelarchief bevatte geen ondersteund ondertitelbestand.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "Het bestand is te klein voor een ondertitelbestandshash.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND":
    "Het mediabestand is niet gevonden.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Er zijn geen ingeschakelde ondertitelproviders geconfigureerd.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Een begeleidend ondertitelbestand mag geen symlink zijn.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "Het ondertitelarchief bevat te veel bestanden.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "Het ondertitelarchief bevat meerdere ondertitelbestanden met dezelfde rangorde.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "De ondertitelartefacten bevatten te veel bestanden.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "Het ondertitelartefact overschrijdt de limieten voor nesting of invoer.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "Het ondertitelartefact wordt uitgepakt tot meer dan de limiet van 128 MiB.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Niet-ondersteund formaat van ondertitelartefact.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Niet-ondersteund ondertitelformaat.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Ongeldige taalcode voor ondertitels.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Geen enkele geïnstalleerde ondertitelplugin ondersteunt dit aanbiedertype.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Geef minstens één configuratieveld van de ondertitelprovider op.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "De instellingen van de ondertitelaanbieder moeten een geldig JSON-object zijn.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "De configuratienaam van de ondertitelprovider mag niet leeg zijn.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "De configuratie van de ondertitelprovider is niet gevonden.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Deze ondertitelaanbieder is niet ingesteld.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Het type ondertitelprovider mag niet leeg zijn.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "Het begeleidende ondertitelbestand is gewijzigd tijdens de inhoudscontrole.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Het begeleidende ondertitelbestand overschrijdt de groottelimiet voor de inhoudscontrole.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Een begeleidend ondertitelbestand moet een gewoon bestand zijn.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "De titel is niet gevonden.",
  "error.reason.TITLE_NOT_FOUND": "De titel kon niet worden gevonden.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "Levenscyclus-zoeken vereist een geaccepteerde bevestiging voor de bijbehorende acquisitietaakrun.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "Handmatig opschonen vereist een titel en facet.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "De download wacht op afstemming van de nieuwe poging.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "De koppeling van de download is tijdens de nieuwe poging gewijzigd; afstemming is vereist.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Deze download heeft nog geen vaste identiteit; de bronnen blijven vastgehouden.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "De nieuwe downloadpoging is niet langer eigenaar van deze taak.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "De downloadinzending kon niet worden gevonden.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND":
    "De import kon niet worden gevonden.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "De import is gewijzigd terwijl het vrijgeven werd aangevraagd; vernieuw de wachtrij.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "De download voor de nieuwe importpoging kon niet worden gevonden.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Deze download wordt nog geïmporteerd; geef de bronnen vrij zodra dat klaar is.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Een andere import van deze download houdt de bronnen vast; vernieuw de wachtrij.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND":
    "De bewerking kon niet worden gevonden.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "De nieuwe poging met wachtwoord wacht op afstemming; de koppeling blijft behouden.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "Het antwoord op de nieuwe poging hoort bij een andere download; afstemming is vereist.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "Het antwoord op de nieuwe poging is in strijd met de waargenomen voortgang; afstemming is vereist.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "Het opschonen van bronnen is al eigenaar van deze download.",
  "error.ruleUnknownInputPath":
    "Onbekend invoerpad van de regel: {{path}}. Kies een gedocumenteerd veld.",
  "error.ruleDynamicInputPath":
    "Dit invoerpad van de regel kan niet statisch worden bepaald: {{path}}. Noem het veld rechtstreeks.",
  "error.rulePackageRequired":
    "De regel moet het toegewezen pakket declareren.",
  "error.ruleInputImportUnsupported":
    "Verwijs rechtstreeks naar de regelinvoer in plaats van deze onder een andere naam te importeren.",
  "error.ruleActionValueNotLiteral":
    "Geef deze head een eenvoudige literal: een string tussen aanhalingstekens, een geheel getal voor set_lease_days, of een lijst met strings tussen aanhalingstekens voor tag- en audiotaal-heads.",
  "error.ruleActionValueInvalid":
    "De waarde van deze head is ongeldig: een naam mag niet leeg zijn, tags moeten geldige taglabels zijn, een lease duurt 0 tot 3650 dagen, en waarden voor monitoring en taal moeten waarden zijn die Scryer aanbiedt.",
  "error.ruleActionUnknownQualityProfile":
    "Geen kwaliteitsprofiel heeft deze naam, dus de regel kan het niet toepassen.",
  "error.ruleActionUndefinedTag":
    "Deze tag is niet gedefinieerd in Instellingen › Tags, dus hij wordt weggelaten wanneer de regel wordt toegepast.",
  "settings.regoSnippet.shapeRequest":
    "Stel de lease in die een goedkeuring vastlegt wanneer een feit geldt.",
  "settings.regoSnippet.tagRequest":
    "Tag de aangevraagde titel wanneer een feit geldt.",
  "error.ruleHostHelperRedefined":
    "days_since wordt door Scryer geleverd en kan niet opnieuw worden gedefinieerd. Geef je eigen hulpfunctie een andere naam.",
  "error.ruleUnreferencedRule":
    "Deze regel is geen actie en niets anders in de bron gebruikt hem. Controleer de spelling als hij als actie bedoeld was.",
  "error.ruleMatchRequired":
    "Definieer een booleaanse match-regel voor deze levenscyclusmatcher.",
  "error.ruleVoteRequired":
    "Definieer voor deze aanvraagregel een stem (approve, deny of manual), een waarde die de goedkeuring vormgeeft, of add_tags.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Kies een actie of een actiereeks, niet beide.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Kies een actie of een actiereeks.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Gebruik invoer voor een actiereeks om een reeks te maken.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "De schemaversie van de actiereeks mag niet negatief zijn.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Een stap om monitoring te stoppen accepteert alleen de optie voor onderliggende items.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Kies of de stap om monitoring te stoppen ook onderliggende items omvat.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Een kwaliteitsprofielstap accepteert alleen een doelprofiel.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Kies een doelkwaliteitsprofiel voor de stap.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Een zoekstap accepteert alleen een zoekvoorwaarde.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Kies een zoekvoorwaarde voor de stap.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Een tagstap accepteert alleen tags.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "Kies tags voor de stap.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Deze actiestap accepteert geen parameters.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Kies een leaseduur voor de voorbeeldweergave of een onbeperkte lease, niet beide.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Kies de beschikbaarheid aangekondigd, in de bioscoop of uitgebracht.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "Minimale beschikbaarheid kan alleen voor een film worden ingesteld.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Seizoensmappen kunnen alleen voor series of anime worden ingesteld.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "Releasenummering kan alleen voor series of anime worden ingesteld.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "Bibliotheeknummering kan alleen voor series of anime worden ingesteld.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "Geavanceerde monitoring kan alleen voor series of anime worden ingesteld.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Kies minstens één seizoen of seriefilm voor geavanceerde monitoring.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Gebruik geavanceerde monitoring om seizoenen of seriefilms te kiezen.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Kies een ondersteunde metadatataal.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Kies maximaal 32 zoekopties.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Zoekaliassen moeten tussen 1 en 200 tekens bevatten, zonder stuurtekens.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Kies een geconfigureerde hoofdmap van de bibliotheek.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Kies een hoofdmap in de bibliotheek van de titel.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "De bibliotheek van de titel is niet beschikbaar.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Kies een ondersteunde zoektaal.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "De configuratie moet geldige JSON zijn.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "De meldingsconfiguratie moet geldige JSON zijn.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Schakel formulierlogin in voordat je login via de mediaserver inschakelt.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Gebruik een OAuth-sessie voor deze bewerking.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "De map bestaat niet.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "De map kan niet worden gelezen.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "De map kan niet worden geopend.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "De definitie van de levenscyclusactie is ongeldig.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "Het voorbeeld voor de aanvraagregel is ongeldig.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "Automatisch zoeken vereist een titel en optioneel een seizoen, zonder filters van Gezocht.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Kies een absoluut mappad.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Kies een map.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer herkent de audiotaal van een route niet.",
  "lists.refusal.syncCapInvalid":
    "Het maximumaantal titels per synchronisatie moet minstens 1 zijn.",
  "lists.refusal.disabled":
    "Deze lijst staat uit. Zet hem aan om hem te synchroniseren.",
  "lists.refusal.exclusionIdsRequired":
    "Een uitsluiting heeft minstens één id nodig.",
  "lists.refusal.exclusionTitleRequired":
    "Een uitsluiting heeft een titel nodig.",
  "lists.refusal.accountRequired": "Kies een gekoppeld account.",
  "lists.refusal.accountReconnectRequired":
    "Koppel dit account opnieuw om het te blijven gebruiken.",
  "lists.refusal.accountProviderMismatch":
    "Dat account hoort bij een andere provider.",
  "lists.refusal.accountIdentityMissing":
    "De provider heeft niet gezegd van wie dit account is. Koppel opnieuw.",
  "lists.refusal.accountIdentityUnverified":
    "Het account kon niet worden geverifieerd. Koppel het opnieuw.",
  "lists.refusal.accountLinkingUnsupported":
    "Deze provider ondersteunt het koppelen van een account niet.",
  "lists.refusal.accountLinkOriginInvalid":
    "Het koppelen van een account kan niet vanaf dit adres starten.",
  "lists.refusal.accountLinksTooMany":
    "Er wachten te veel accountkoppelingen om te worden afgerond. Rond er een af of wacht tot die verloopt, en koppel dan opnieuw.",
  "lists.refusal.accountLinkResultInvalid":
    "Het antwoord van de provider was niet bruikbaar. Start de koppeling opnieuw.",
  "lists.refusal.accountLinkIssuerInvalid":
    "Het antwoord kwam niet van de provider. Start de koppeling opnieuw.",
  "lists.refusal.accountKeyUnsupported":
    "Accounts van deze provider worden niet met een sleutel gekoppeld.",
  "lists.refusal.accountKeyRequired":
    "Deze provider koppelt met een eigen sleutel, en de geïnstalleerde providerplugin vraagt daar niet om. Een beheerder moet de plugin bijwerken.",
  "lists.refusal.accountKeyInvalid":
    "Dat lijkt geen sleutel. Plak hem als één regel, zonder spaties.",
  "lists.refusal.accountKeyRejected":
    "De provider accepteerde die sleutel niet. Controleer of je hem volledig hebt gekopieerd en probeer het opnieuw.",
  "lists.refusal.accountAuthUnavailable":
    "Accountkoppelingen zijn niet beschikbaar op deze server.",
  "lists.refusal.accountAuthAccessDenied":
    "De provider heeft geen toegang verleend. Koppel opnieuw en keur het verzoek goed.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "De provider accepteerde de goedkeuring niet. Start de koppeling opnieuw.",
  "lists.refusal.accountAuthBusy":
    "Scryer verwerkt nu te veel accountkoppelingen. Probeer het zo meteen opnieuw.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "De aanmeldservice van Scryer kon deze server niet bevestigen. Probeer het over een paar minuten opnieuw. Blijft dit gebeuren, dan moet een beheerder controleren of de klok van de server juist staat en of de server het internet kan bereiken.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "De eigen app van deze server bij de provider heeft een callbackadres dat niet overeenkomt met het adres waarop Scryer wordt geopend. Een beheerder moet dit corrigeren in de instellingen van de provider.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "Het antwoord van de provider was niet bruikbaar. Start de koppeling opnieuw.",
  "lists.refusal.accountAuthInvalidRequest":
    "Het koppelingsverzoek was niet bruikbaar. Start de koppeling opnieuw.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Deze provider is nog niet ingesteld voor accountkoppelingen. Een beheerder moet het instellen van de provider afmaken.",
  "lists.refusal.accountAuthProviderRejected":
    "De provider weigerde de koppeling. Start de koppeling opnieuw.",
  "lists.refusal.accountAuthProviderUnavailable":
    "De provider antwoordt nu niet. Probeer het later opnieuw.",
  "lists.refusal.accountAuthRateLimited":
    "De provider vroeg Scryer het rustiger aan te doen. Wacht een minuut en probeer het opnieuw.",
  "lists.refusal.accountAuthReconnectRequired":
    "De provider accepteert deze aanmelding niet meer. Start de koppeling opnieuw.",
  "lists.refusal.accountAuthRelayUnavailable":
    "De aanmeldservice van Scryer antwoordt nu niet. Probeer het later opnieuw.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Deze server kon de provider niet bereiken. Controleer de internetverbinding en probeer het opnieuw.",
  "lists.refusal.accountAuthUnsupported":
    "Accounts van deze provider kunnen niet op deze manier worden gekoppeld.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Deze provider werkt niet met een eigen app. Een beheerder moet die uit de instellingen van de provider verwijderen.",
  "lists.refusal.providerAppUnsupported":
    "Deze provider werkt niet met een eigen app.",
  "lists.refusal.providerAppRedirectInvalid":
    "De redirect-URI is geen geldige URL.",
  "lists.refusal.providerAppIncomplete":
    "Een provider-app heeft een client-id nodig, een secret als de provider dat vereist, en een geldige callback-URI voor accounts.",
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
  "title.changeFolderHeading": "Map wijzigen",
  "title.changeFolderDescription":
    "Corrigeer welke bestaande map bij deze titel hoort. Er worden geen bestanden verplaatst.",
  "title.changeFolderAction": "Map wijzigen",
  "title.changeFolderDialogTitle": "Map wijzigen",
  "title.changeFolderDialogDescription":
    "Kies de map die bij {{name}} hoort. Scryer wijst het eigendom opnieuw toe en scant de map opnieuw; er worden geen bestanden verplaatst.",
  "title.changeFolderLibrary": "Bibliotheek",
  "title.changeFolderCurrentFolder": "Huidige map",
  "title.changeFolderCurrentFolderUnknown":
    "Wordt getoond zodra je een map kiest",
  "title.changeFolderCurrentRoot": "Huidige hoofdmap",
  "title.changeFolderCurrentRootUnknown": "Onbekend",
  "title.changeFolderRootLabel": "Hoofdmap",
  "title.changeFolderRootScopeHelp":
    "Alleen mappen binnen de hoofdmappen van de bibliotheek van deze titel kunnen worden gekozen.",
  "title.changeFolderNoRoots":
    "De bibliotheek van deze titel heeft geen hoofdmappen om te doorbladeren.",
  "title.changeFolderBrowseLoading": "Mappen laden…",
  "title.changeFolderBrowseEmpty": "Hier zijn geen submappen.",
  "title.changeFolderBrowseFailed": "Kan mappen niet weergeven.",
  "title.changeFolderUp": "Eén niveau omhoog",
  "title.changeFolderOpen": "Openen",
  "title.changeFolderSelectPrompt":
    "Kies een map om een voorbeeld van de wijziging te zien.",
  "title.changeFolderPreviewLoading": "De gekozen map wordt gecontroleerd…",
  "title.changeFolderPreviewFailed":
    "Kan geen voorbeeld van de mapwijziging tonen.",
  "title.changeFolderSelectedFolder": "Gekozen map",
  "title.changeFolderOwnershipUnowned":
    "Geen enkele titel is eigenaar van deze map.",
  "title.changeFolderOwnershipThisTitle":
    "Deze titel is al eigenaar van deze map.",
  "title.changeFolderOwnershipAnother": "{{name}} is eigenaar van deze map.",
  "title.changeFolderNoOpHelp":
    "Er wordt niets ingediend. Kies een andere map of sluit dit venster.",
  "title.changeFolderTrackedMediaCurrent":
    "Gevolgde media in de huidige map: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Gevolgde media in de gekozen map: {{count}}",
  "title.changeFolderNoFilesMoved":
    "Er worden geen bestanden verplaatst. Alleen de mapkoppeling en de daarvan afgeleide mediakoppelingen veranderen.",
  "title.changeFolderConflictHeading": "Deze map hoort al bij een andere titel",
  "title.changeFolderChooseResolution":
    "Kies Mappen wisselen of Map overnemen om verder te gaan.",
  "title.changeFolderSwapAction": "Mappen wisselen",
  "title.changeFolderSwapExplanation":
    "{{owner}} krijgt de huidige map van deze titel en deze titel krijgt {{folder}}. Beide titels worden opnieuw gescand.",
  "title.changeFolderTakeOverAction": "Map overnemen",
  "title.changeFolderTakeOverExplanation":
    "Deze titel krijgt {{folder}}. {{owner}} blijft zonder map achter, is niet meer gematcht en moet worden hersteld in Openstaande imports.",
  "title.changeFolderConfirm": "Map wijzigen",
  "title.changeFolderApplying": "Map wordt gewijzigd…",
  "title.changeFolderApplyFailed": "Kan de mapkoppeling niet wijzigen.",
  "title.changeFolderOutcomeAssigned":
    "{{name}} is nu eigenaar van {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "{{name}} en {{other}} hebben van map gewisseld.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} was al eigenaar van die map; er is niets gewijzigd.",
  "title.changeFolderDetachedMedia":
    "{{count}} mediakoppelingen zijn losgemaakt.",
  "title.changeFolderScanSummary":
    "Scan: {{scanned}} gescand • {{matched}} gematcht • {{imported}} geïmporteerd • {{unmatched}} niet gematcht",
  "title.changeFolderDisplacedNote":
    '{{name}} is {{folder}} kwijtgeraakt en is nu niet gematcht. Herstel dit in Openstaande imports, waar het verschijnt met de reden "Mapeigendom gewijzigd door gebruiker".',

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
  "pendingImports.selectItem": "{{name}} selecteren",
  "pendingImports.selectAll": "Alle imports selecteren",
  "pendingImports.bulkIgnoreConfirmTitle": "Geselecteerde imports negeren?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "{{count}} geselecteerde imports naar Genegeerde imports verplaatsen?",
  "pendingImports.bulkIgnoreResult":
    "{{ignored}} imports genegeerd; {{failed}} mislukt.",
  "pendingImports.ignoreSuccess": "Import genegeerd voor {{name}}.",
  "pendingImports.ignoreFailed": "Openstaande import negeren mislukt.",
  "pendingImports.resolveSuccess": "Openstaande import opgelost voor {{name}}.",
  "pendingImports.resolveFailed": "Openstaande import oplossen mislukt.",
  "pendingImports.prev": "Vorige",
  "pendingImports.next": "Volgende",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Bibliotheek:",
  "pendingImports.knownTitle": "Bekende titel:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "Titelmap moet worden hersteld",
  "pendingImports.invalidOwnershipHelp":
    "Deze titel claimt ten onrechte een hoofdmap van de bibliotheek of de bovenliggende map daarvan. Controleer het herstel van titelmappen in Activiteit. De originele bestanden blijven behouden; verplaats geen bestanden naar de vastgelegde hoofdmap.",
  "pendingImports.reason.title_already_owns_another_folder":
    "Titel heeft al een andere map",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "Het opzoeken van metadata kon het externe id van deze map niet bepalen; de volgende scan probeert het opnieuw",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Mapeigendom gewijzigd door gebruiker",
  "pendingImports.folderOwnershipChangedHelp":
    "Deze map is aan een andere titel gegeven, dus deze titel heeft er geen meer. Open de titel en gebruik Map wijzigen om de juiste map te kiezen, of gebruik Negeren om dit item te verbergen.",
  "pendingImports.ownershipConflictHelp":
    "Deze titel is toegewezen aan {{folder}}. Verplaats de bestanden uit deze map daarheen, of verwijder de dubbele map, en scan dan opnieuw.",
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
  "nzb.currentFile": "Huidig bestand",
  "nzb.searchFailed": "Release-zoekopdracht mislukt.",
  "nzb.queue": "In wachtrij",
  "nzb.movieAvailabilityWarning": "Automatisch zoeken wacht: {{reason}}",
  "nzb.queueAdditionalFile": "Als extra bestand in wachtrij zetten",
  "nzb.noConsideredResults": "Geen releases passeerden het kwaliteitsprofiel.",
  "nzb.showScoringLog": "Scoringlog tonen",
  "nzb.hideScoringLog": "Scoringlog verbergen",
  "nzb.score": "Score",
  "nzb.recommended": "Aanbevolen",
  "nzb.size": "Grootte",
  "nzb.scoringLog": "Scoringlog",
  "nzb.total": "Totaal",

  "media.posterAlt": "Poster van {{name}}",
  "media.posterCountdown.leavingToday": "Verdwijnt vandaag",
  "media.posterCountdown.leavingTomorrow": "Verdwijnt morgen",
  "media.posterCountdown.leavingInDays": "Verdwijnt over {{count}} dagen",
  "media.posterCountdown.leavingInDays.one": "Verdwijnt over {{count}} dag",

  "activity.filterBarLabel": "Filter downloadactiviteit",
  "activity.import": "Import",
  "activity.activity": "Activiteit",
  "activity.history": "Geschiedenis",
  "activity.jobs": "Taken",
  "activity.jobs.running": "Nu actief",
  "activity.jobs.noRunning": "Er zijn geen actieve taken.",
  "activity.jobs.noHistory": "Geen afgeronde runs komen overeen met deze filters.",
  "activity.jobs.runsInScryer": "Draait in Scryer",
  "activity.jobs.runsOnWorker": "Draait op {{worker}}",
  "activity.jobs.finishesAt": "Verwacht klaar {{value}}",
  "activity.jobs.pause": "Pauzeren",
  "activity.jobs.resume": "Hervatten",
  "activity.jobs.cancel": "Annuleren",
  "activity.jobs.controlFailed": "De taak kon niet worden gewijzigd.",
  "activity.jobs.services.title": "Achtergronddiensten",
  "activity.jobs.services.wantedWalk": "Ronde langs gezochte items",
  "activity.jobs.services.titleHydration": "Titelmetadata",
  "activity.jobs.services.posterOverlays": "Posteroverlays",
  "activity.jobs.services.mediaServerPlayback": "Koppeling met mediaservers",
  "activity.jobs.services.downloadQueue": "Downloadwachtrij",
  "activity.jobs.services.weaverBridge": "Weaver-brug",
  "activity.jobs.services.jobScheduler": "Taakplanner",
  "activity.jobs.services.libraryRefresh": "Bibliotheek vernieuwen",
  "activity.jobs.services.artworkSchedule": "Artwork coderen",
  "activity.jobs.services.fullHashBackfill": "Volledige hashes aanvullen",
  "activity.jobs.services.subtitleSchedule": "Ondertitels zoeken",
  "activity.jobs.services.autoBackupSchedule": "Automatische back-up",
  "activity.jobs.services.customJobSchedule": "Geplande scripts",
  "activity.jobs.services.manualImports": "Handmatige imports",
  "activity.jobs.services.downloadDeletes": "Downloads verwijderen",
  "activity.jobs.services.notifications": "Meldingen",
  "activity.jobs.services.navigationBadges": "Navigatiebadges",
  "activity.jobs.services.storageCapacity": "Opslagruimte",
  "activity.jobs.services.lifecyclePlaybackWatch":
    "Afspeelbewaking voor levenscyclus",
  "activity.jobs.services.runtimeHealth": "Runtimestatus",
  "activity.jobs.services.imageCache": "Afbeeldingscache",
  "activity.jobs.services.state.idle": "Inactief",
  "activity.jobs.services.state.working": "Bezig",
  "activity.jobs.services.state.waiting": "Wachtend",
  "activity.jobs.services.state.failing": "Mislukt",
  "activity.jobs.services.lastActivity": "Laatst actief {{value}}",
  "activity.jobs.services.nextWake": "Volgende start {{value}}",
  "activity.jobs.services.noActivity":
    "Geen activiteit sinds Scryer is gestart",
  "activity.jobs.filter.kind": "Taak",
  "activity.jobs.filter.allKinds": "Alle taken",
  "activity.jobs.filter.state": "Status",
  "activity.jobs.filter.allStates": "Alle statussen",
  "activity.jobs.filter.starter": "Gestart door",
  "activity.jobs.filter.allStarters": "Iedereen",
  "activity.jobs.filter.servicePasses": "Dienstrondes tonen",
  "activity.jobs.starter.user": "Een gebruiker",
  "activity.jobs.starter.schedule": "Schema",
  "activity.jobs.starter.system": "Scryer",
  "activity.jobs.progress.items": "{{done}} van {{total}} items",
  "activity.jobs.progress.files": "{{done}} van {{total}} bestanden",
  "activity.jobs.progress.titles": "{{done}} van {{total}} titels",
  "activity.jobs.progress.bytes": "{{done}} van {{total}}",
  "activity.jobs.progress.frames": "{{done}} van {{total}} frames",
  "activity.jobs.progressDone.items": "{{done}} items",
  "activity.jobs.progressDone.files": "{{done}} bestanden",
  "activity.jobs.progressDone.titles": "{{done}} titels",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "{{done}} frames",
  "activity.jobs.refusal.notActive": "Deze taak is al afgerond.",
  "activity.jobs.refusal.notCancellable": "Deze taak kan niet worden geannuleerd.",
  "activity.jobs.refusal.notPausable": "Deze taak kan niet worden gepauzeerd.",
  "activity.jobs.refusal.notPaused": "Deze taak is niet gepauzeerd.",
  "activity.jobs.refusal.cancelRequested": "Deze taak wordt al geannuleerd.",
  "activity.jobs.refusal.controlDenied": "Alleen wie deze taak startte of een beheerder kan hem wijzigen.",
  "activity.jobs.refusal.sharedCancelDenied": "Deze taak draait voor alle gebruikers, dus alleen een beheerder kan hem annuleren.",
  "activity.jobs.outcome.cancelled": "Geannuleerd",
  "activity.jobs.outcome.abandoned": "Gestopt zonder een resultaat te melden",
  "activity.jobs.queuePosition": "Nr. {{position}} in de wachtrij · {{reason}}",
  "transcoding.job.reason.passFailed": "De codering bleef mislukken.",
  "transcoding.job.reason.passRefused":
    "De worker weigerde de codering uit te voeren.",
  "transcoding.job.reason.workerRefused": "De worker nam de taak niet aan.",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "Het bronbestand is groter of kleiner dan een worker aanneemt.",
  "transcoding.job.reason.sourceUnreadable":
    "Het bronbestand kon niet worden gelezen.",
  "transcoding.job.reason.sourceChanged":
    "Het bronbestand is van grootte veranderd nadat de taak in de wachtrij is gezet.",
  "transcoding.job.reason.assemblyUnavailable":
    "Alle delen zijn binnen, maar deze Scryer kan ze nog niet samenvoegen tot één bestand.",
  "transcoding.job.reason.assemblyFailed":
    "Het samenvoegen van de delen tot één bestand is mislukt.",
  "transcoding.job.reason.scratchUnavailable":
    "De tijdelijke transcodeermap van Scryer kon niet worden gebruikt.",
  "transcoding.job.reason.pausedByOperator": "Gepauzeerd door een beheerder.",
  "transcoding.job.reason.pausedBySchedule":
    "Gepauzeerd buiten het transcodeerschema.",
  "transcoding.job.reason.pausedByPauseSwitch":
    "Gepauzeerd omdat transcoderen is gepauzeerd.",
  "transcoding.job.reason.waitingForSchedule":
    "Wacht tot het transcodeerschema het toestaat.",
  "transcoding.job.reason.waitingForPauseSwitch":
    "Wacht tot transcoderen wordt hervat.",
  "transcoding.job.reason.waitingForWorker":
    "Wacht tot een worker verbinding maakt.",
  "transcoding.job.reason.waitingForFreeWorker": "Wacht op een vrije worker.",
  "transcoding.job.reason.waitingForCapableWorker":
    "Wacht op een worker met de encoder van het profiel.",
  "transcoding.job.reason.waitingForTenBitEncoder": "Wacht op een worker waarvan de encoder 10-bits video schrijft.",
  "transcoding.job.reason.waitingForNewerWorker": "Wacht op een worker die nieuw genoeg is om deze taak uit te voeren.",
  "transcoding.job.reason.attachmentsLost": "Het gecodeerde bestand mist bijlagen die de bron wel heeft.",
  "transcoding.job.reason.guardBitDepth": "De encoder kan de bitdiepte van het profiel voor deze bron niet schrijven.",
  "transcoding.job.reason.guardFilter": "De ffmpeg van de worker mist een filter dat de codering nodig heeft.",
  "transcoding.job.reason.waitingInQueue": "Wacht op eerdere taken.",
  "transcoding.job.reason.waitingForWorkerReturn":
    "Wacht tot de eigen worker opnieuw verbinding maakt.",
  "transcoding.job.phase.encoding": "Coderen",
  "transcoding.job.phase.assembling": "Delen samenvoegen",
  "transcoding.job.source.mapped":
    "Leest de bron uit opslag die op de host van de worker is gekoppeld.",
  "transcoding.job.source.link": "Leest de bron via de verbinding.",
  "transcoding.job.source.linkFallback":
    "Leest de bron via de verbinding: {{reason}}",
  "transcoding.job.sourceFallback.invalid":
    "het gekoppelde pad is niet bruikbaar",
  "transcoding.job.sourceFallback.inScratch":
    "het gekoppelde pad ligt in de werkmap van de worker",
  "transcoding.job.sourceFallback.notFound":
    "het gekoppelde bestand is niet gevonden",
  "transcoding.job.sourceFallback.notAFile":
    "het gekoppelde pad is geen bestand",
  "transcoding.job.sourceFallback.permissionDenied":
    "de worker mag het gekoppelde bestand niet lezen",
  "transcoding.job.sourceFallback.sizeDiffers":
    "de grootte van het gekoppelde bestand wijkt af",
  "transcoding.job.sourceFallback.sampleDiffers":
    "de inhoud van het gekoppelde bestand wijkt af",
  "transcoding.job.sourceFallback.ioError":
    "het lezen van het gekoppelde bestand is mislukt",
  "transcoding.job.sourceFallback.timedOut":
    "het lezen van het gekoppelde bestand duurde te lang",
  "transcoding.job.sourceFallback.readFailed":
    "het gekoppelde bestand kon tijdens een doorgang niet meer worden gelezen",
  "transcoding.job.sourceFallback.failedEarlier":
    "het gekoppelde bestand is bij een eerdere doorgang mislukt",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer kon de bron niet lezen om die te controleren",
  "transcoding.job.sourceFallback.proofMalformed":
    "het opgeslagen inhoudsbewijs van de bron is ongeldig",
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
  "queue.state.waitingForDiskSpace": "Wachten op schijfruimte",
  "activity.refreshTimedOut": "Time-out bij vernieuwen",
  "activity.refreshBehind":
    "Het vernieuwen van de wachtrij heeft de laatste update niet bereikt. Probeer het opnieuw.",
  "activity.retry": "Opnieuw proberen",
  "activity.loadMore": "Meer laden",
  "activity.staleData":
    "Het laatste geslaagde resultaat wordt getoond. Vernieuwen is mislukt.",
  "activity.countUnknown":
    "Het aantal imports dat aandacht nodig heeft, is nog niet beschikbaar",
  "activity.runningJobs": "Langlopende taken: {{count}}",
  "activity.countStale":
    "Het aantal imports dat aandacht nodig heeft, is mogelijk verouderd",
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
  "queue.assignTitleSearchHint": "Typ een titelnaam om te zoeken…",
  "queue.assignTitleQueued":
    "Titel toegewezen. Import wordt opnieuw geëvalueerd.",
  "queue.assignTitleFailed": "Titel toewijzen mislukt.",
  "queue.assignTitleBeforeImport":
    "Wijs een titel toe voordat je handmatige import start.",
  "queue.ignore": "Negeren",
  "queue.dismissImportWarning": "Waarschuwing negeren — blijven seeden",
  "queue.resumeImportTracking": "Importbewaking hervatten",
  "queue.state.importDismissed": "Importwaarschuwing genegeerd",
  "activity.importFilter.dismissed": "Genegeerde waarschuwingen",
  "queue.importTrackingFailed": "Kan de importbewaking niet wijzigen.",
  "queue.importDismissedSuccess":
    "Waarschuwing genegeerd. Het item in de downloadclient, het seeden en de bestanden zijn ongewijzigd gelaten. Je vindt het onder Genegeerde waarschuwingen om de bewaking te hervatten.",
  "queue.importTrackingResumed":
    "Importbewaking hervat. De normale importcontroles blijven gelden.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Alleen een geblokkeerde import kan worden genegeerd, en alleen een genegeerde import kan worden hervat. Vernieuw de wachtrij en probeer het opnieuw.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Deze download heeft geen geverifieerde ophaalgeschiedenis in Scryer. Hij is niet op de blokkeerlijst gezet of verwijderd, en er is geen vervangende zoekopdracht aangevraagd.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Dit clientitem hoort nu bij een andere download. Vernieuw de wachtrij en probeer het opnieuw.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Deze download is al geïmporteerd, mislukt of genegeerd, dus de waarschuwing kan niet meer veranderen.",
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
  "queue.passwordRetryAccepted":
    "Wachtwoord bijgewerkt en nieuwe poging geaccepteerd.",
  "queue.passwordRetryRefused":
    "De downloadclient weigerde de nieuwe poging. De download is behouden.",
  "queue.passwordRetryUncertain":
    "Het resultaat van de nieuwe poging is onzeker. De download blijft behouden in afwachting van afstemming; er is geen nieuwe poging verstuurd.",
  "queue.passwordRetryFailed":
    "De nieuwe poging met wachtwoord kon niet worden gestart. Vernieuw de taak om de huidige status te controleren.",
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
  "importHistory.showPassword": "Wachtwoord tonen",
  "importHistory.hidePassword": "Wachtwoord verbergen",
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
  "system.facetLabel": "Facetten",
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
  "settings.advancedConfig": "Geavanceerd",
  "settings.managedIndexerBadge": "Beheerd",
  "settings.managedByIndexer": "Beheerd door {{name}}",
  "settings.managedByParent": "Beheerd door parent",
  "settings.managesIndexerCount": "Beheert {{count}} indexers",
  "settings.managedIndexerReadOnly":
    "Beheerde indexers worden door hun parent-sync bestuurd en kunnen niet direct worden bewerkt.",
  "settings.indexerRateLimits": "Snelheidslimieten",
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
  "settings.trashPacksTitle": "TRaSH Guides-taalpakketten",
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
  "settings.ruleRegoSource": "Rego-bron",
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
  "settings.scoringNavRules": "Regels",
  "settings.scoringNavCommunity": "Community",
  "settings.communityRulePacks": "Beschikbare regelpakketten",
  "settings.communityRulePacksAllInstalled":
    "Alle communityregelpakketten zijn al geïnstalleerd.",
  "settings.rulePackAuthor": "Auteur",
  "settings.rulePackInstall": "Installeren",
  "settings.rulePackInstalling": "Installeren…",
  "settings.rulePackTagFilter": "Tagfilter",
  "settings.rulePackTagFilterAll": "Alle titels",
  "settings.ruleLibraryCommunityEmpty":
    "Geen community-regelpakketten beschikbaar. Ververs de plugin registry om te controleren op nieuwe packs.",
  "settings.arrImportAction": "Importeren uit Arr",
  "settings.ruleAiPrompt": "AI-prompt",
  "settings.ruleAiPromptTitle": "Een regel maken met AI",
  "settings.ruleAiPromptDescription":
    "Beschrijf het resultaat dat je wilt en kopieer de prompt dan naar een AI-assistent.",
  "settings.ruleAiPromptOutcome": "Gewenst resultaat",
  "settings.ruleAiPromptOutcomePlaceholder":
    "Bijvoorbeeld: geef 100 punten aan releases met Japanse audio.",
  "settings.ruleAiPromptCopy": "Prompt kopiëren",
  "settings.ruleAiPromptCopied": "Gekopieerd",
  "settings.arrImportTitle": "Arr custom formats importeren",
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
  "settings.arrImportDialogDescription":
    "Importeer custom formats uit Sonarr of Radarr als scoringsregels.",
  "settings.arrImportTabConnect": "Verbinden",
  "settings.arrImportTabPaste": "JSON plakken",
  "settings.arrImportBaseUrl": "Basis-URL",
  "settings.arrImportApiKey": "API-sleutel",
  "settings.arrImportStart": "Import starten",
  "settings.arrImportStartAnother": "Opnieuw importeren",
  "settings.arrImportRunning": "Custom formats importeren…",
  "settings.arrImportRunFailed":
    "De import stopte voordat er regels konden worden opgeslagen.",
  "settings.arrImportCounts":
    "{{total}} custom formats: {{saved}} opgeslagen, {{review}} te beoordelen, {{skipped}} overgeslagen, {{failed}} mislukt",
  "settings.arrImportStateSaved": "Opgeslagen, uitgeschakeld",
  "settings.arrImportStateNeedsReview":
    "Opgeslagen, uitgeschakeld, moet worden beoordeeld",
  "settings.arrImportStateSavedFailedTranslation":
    "Opgeslagen zonder omzetting",
  "settings.arrImportStateSkipped": "Bestaat al, overgeslagen",
  "settings.arrImportStatePending": "In behandeling",
  "settings.arrImportStateFailed": "Niet geïmporteerd",
  "settings.arrImportUnmatchedProfiles":
    "Kwaliteitsprofielen zonder Scryer-profiel met dezelfde naam: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Namen van kwaliteitsprofielen die de bron herhaalt met verschillende scores: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Migreren vanuit Maintainerr",
  "settings.maintainerrImportTitle": "Migreren vanuit Maintainerr",
  "settings.maintainerrImportDescription":
    "Scryer leest de regelgroepen van een draaiende Maintainerr en slaat elke groep op als levenscyclusregel.",
  "settings.maintainerrImportBaseUrl": "Maintainerr-URL",
  "settings.maintainerrImportStart": "Import starten",
  "settings.maintainerrImportStartAnother": "Opnieuw importeren",
  "settings.maintainerrImportRunning": "Regelgroepen importeren…",
  "settings.maintainerrImportRunningCount":
    "Regelgroepen importeren… {{done}} van {{total}}",
  "settings.maintainerrImportRunFailed":
    "De import stopte voordat elke regelgroep was opgeslagen.",
  "settings.maintainerrImportCounts":
    "{{total}} regelgroep(en): {{saved}} opgeslagen, {{untranslated}} zonder omzetting opgeslagen, {{skipped}} overgeslagen, {{failed}} niet geïmporteerd",
  "settings.maintainerrImportStateSaved": "Opgeslagen, uitgeschakeld",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Zonder omzetting opgeslagen, uitgeschakeld",
  "settings.maintainerrImportStateSkipped": "Bestaat al, overgeslagen",
  "settings.maintainerrImportStatePending": "In behandeling",
  "settings.maintainerrImportStateFailed": "Niet geïmporteerd",
  "settings.maintainerrImportSeverityError": "Niet omgezet",
  "settings.maintainerrImportSeverityWarning": "Controleren",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (regel {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "De regels van de groep, zoals Maintainerr ze combineert, kunnen nooit overeenkomen.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "De groep gebruikt geen regels.",
  "settings.maintainerrImportCode.groupRulesEmpty":
    "De groep heeft geen regels.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "De groep heeft meer regels dan één levenscyclusregel kan bevatten.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "Het mediatype van de groep is er geen waarop Scryer acties uitvoert.",
  "settings.maintainerrImportCode.ruleInvalid":
    "Een regel is onjuist opgebouwd.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Een regel vergelijkt met een andere eigenschap die ontbreekt.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Een regel per gebruiker noemt geen gebruiker.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Een regel leest een applicatie die Maintainerr niet vermeldt, meestal een waarmee het niet is verbonden.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Een regel leest een eigenschap die Maintainerr niet vermeldt.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Een regel leest een eigenschap waarvoor Scryer geen bijbehorend feit heeft.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Een regel leest collecties, afspeellijsten of labels van de mediaserver.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Een regel leest een eigenschap die Scryer alleen voor een ander mediatype heeft.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "De vergelijking van een regel kan niet exact in Scryer worden uitgedrukt.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Een regel vergelijkt datums op gelijkheid, wat afhangt van de tijdzone van Maintainerr.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Een regel leest een lijst waarvan Scryer maar een deel heeft, op een manier die titels kan matchen die Maintainerr niet zou matchen.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Een regel matcht op het ontbreken van een waarde, die bij Scryer kan ontbreken waar Maintainerr hem wel heeft.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Een regel vergelijkt een datum die Scryer anders kan vastleggen dan Maintainerr, in een richting die titels kan matchen die Maintainerr niet zou matchen.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Een regel noemt een gebruiker die geen enkele Scryer-gebruiker als naam heeft, en zou elke titel zonder weergaven door die gebruiker matchen.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "De groep geldt in Maintainerr voor één mediaserverbibliotheek; de geïmporteerde regel geldt voor elke Scryer-bibliotheek.",
  "settings.maintainerrImportCode.customValueInvalid":
    "De waarde van een regel kan niet worden gelezen zoals Maintainerr die leest.",
  "settings.maintainerrImportCode.actionMissing": "De groep heeft geen actie.",
  "settings.maintainerrImportCode.actionUnsupported":
    "De actie van de groep heeft geen Scryer-equivalent voor het mediatype.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "Het kwaliteitsprofiel van de groep is er geen dat Sonarr of Radarr vermeldt.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Geen enkel Scryer-kwaliteitsprofiel heeft de naam van het kwaliteitsprofiel van de groep.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "De omgezette regel is groter dan een levenscyclusregel mag zijn.",
  "settings.maintainerrImportCode.sourceInvalid":
    "De omgezette regel heeft de validatie voor levenscyclusregels niet doorstaan.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Een regel noemt een gebruiker die geen enkele Scryer-gebruiker als naam heeft, dus hij matcht niets voor die gebruiker.",
  "settings.maintainerrImportCode.factApproximate":
    "Een regel leest een Scryer-feit dat iets afwijkt van dat van Maintainerr.",
  "settings.maintainerrImportCode.actionApproximate":
    "De actie van de groep komt overeen met Scryer-acties die iets afwijken van die van Maintainerr.",
  "settings.arrImportDiagnosticAtCondition":
    "{{message}} (voorwaarde {{number}})",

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
  "settings.refReleaseNormalizedTokens":
    "Geordende, genormaliseerde tokens die de releaseparser oplevert",
  "settings.refReleaseAudioChannels":
    "Audiokanaalconfiguratie (bijv. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "ISO 639-3 audiotaalcodes (bijv. eng, jpn). Bevat de talen die de indexer-listing meldde, vastgelegd toen de release werd opgehaald, en talen die Scryer afleidt: een dual-audio- of MULTi-markering voegt de oorspronkelijke taal van de titel toe (en eng wanneer geen taal wordt genoemd), en een release zonder label voegt de oorspronkelijke taal toe wanneer het profiel audiotalen vereist. Bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard, dragen alleen bij wat de naam en het bestand tonen",
  "settings.refReleaseIndexerLanguages":
    "ISO 639-3 audiotaalcodes die de indexer-listing zelf meldde, vastgelegd toen de release werd opgehaald. Nooit afgeleid uit de naam of de titel; leeg als de indexer niets meldde",
  "settings.refReleaseLangsSub": "ISO 639-3 ondertitelingstaalcodes",
  "settings.refReleaseIsDualAudio":
    "True wanneer de releasenaam een dual-audio-markering bevat",
  "settings.refReleaseIsAtmos": "True wanneer Dolby Atmos-audio aanwezig is",
  "settings.refReleaseIsDV":
    "True wanneer Dolby Vision-metadata gedetecteerd is",
  "settings.refReleaseHasHdrFallback":
    "True wanneer de releaseparser een HDR-fallbacklaag detecteert",
  "settings.refReleaseDetectedHdr":
    "True wanneer HDR gedetecteerd is (niet-DV)",
  "settings.refReleaseIsRemux": "True voor volledige remux (geen transcoding)",
  "settings.refReleaseIsBdDisk": "True voor Blu-ray disc-bron",
  "settings.refReleaseStereoscopy":
    "Presentatie volgens de releasenaam; null betekent onbekend",
  "settings.refSectionStereoscopy": "— Stereoscopische presentatie",
  "settings.refStereoPresentation":
    "two_d, three_d of mixed_2d_3d; dit zijn claims in de naam, geen geverifieerde streameigenschappen",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard of anaglyph; null wanneer niet opgegeven, tegenstrijdig of gemengd",
  "settings.refStereoSampling":
    "half of full voor side-by-side of top/bottom; null wanneer onbekend",
  "settings.refStereoEncoding":
    "mvc wanneer expliciet bevestigd door een 3D-markering; null wanneer onbekend",
  "settings.refReleaseStereoscopyTokens":
    "Canonieke stereotokens: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc en stereo:<field>_conflict. Leeg betekent onbekend. Ruwe normalized_tokens behouden hun oorspronkelijke betekenis.",
  "settings.refReleaseRevision":
    "Numerieke releaserevisie: 0 voor origineel, 1 voor PROPER/REPACK/RERIP, 2 voor REPACK2, enzovoort",
  "settings.refReleaseIsProper": "True wanneer de release als Proper getagd is",
  "settings.refReleaseIsRepack": "True wanneer de release als Repack getagd is",
  "settings.refReleaseIsAiEnhanced":
    "True wanneer de parser een AI-enhanced encode-markering detecteerde",
  "settings.refReleaseIsHardcodedSubs":
    "True wanneer hardcoded ondertitels gedetecteerd zijn in de releasenaam",
  "settings.refReleaseIsPasswordProtected":
    "True wanneer de indexer-listing de release als met wachtwoord beveiligd markeerde. Een indexer-listinggegeven dat is vastgelegd toen de release werd opgehaald; null wanneer de indexer het niet meldde, en null voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard",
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
    "Hele dagen van de publicatietijd bij de indexer tot het moment dat de release werd opgehaald. Een indexer-listinggegeven dat bij het ophalen is vastgelegd: de leeftijd bij het ophalen, die daarna niet meer verandert. Een nog niet opgehaalde release wordt nu gemeten. Null wanneer de publicatietijd onbekend is, en null voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard",
  "settings.refReleaseThumbsUp":
    "Indexer thumbs-up-stemmen. Een indexer-listinggegeven dat is vastgelegd toen de release werd opgehaald; null wanneer de indexer geen stemmen meldde, en null voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard",
  "settings.refReleaseThumbsDown":
    "Indexer thumbs-down-stemmen. Een indexer-listinggegeven dat is vastgelegd toen de release werd opgehaald; null wanneer de indexer geen stemmen meldde, en null voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard",
  "settings.refReleaseExtra":
    "Indexerspecifieke listingattributen (platte waarden en lijsten van waarden), leesbaar als input.release.extra.<key>. Indexer-listinggegevens die zijn vastgelegd toen de release werd opgehaald; een leeg object voor bestanden die zijn ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard, dus elke opzoeking van input.release.extra.<key> is undefined (niet null) en een vergelijking zoals == null komt niet overeen",
  "settings.refReleaseProtocol":
    "Downloadprotocol: usenet, torrent of http; null wanneer onbekend. Vastgelegd uit de listing voor import en latere herscoring. Historische bestanden blijven onbekend, tenzij hun listing protocolmetadata bewaarde.",
  "settings.ruleTestListingProtocol": "Downloadprotocol",
  "settings.ruleTestModeLabel": "Wat testen",
  "settings.ruleTestModeRelease": "Releasenaam",
  "settings.ruleTestModeStoredFile": "Een opgeslagen bestand testen",
  "settings.ruleTestStoredFile": "Opgeslagen bestand",
  "settings.ruleTestStoredFileHelp":
    "Gescoord met de eigen grootte van het bestand en de listinggegevens van de indexer die zijn vastgelegd toen het werd opgehaald.",
  "settings.ruleTestStoredFileSelectTitle": "Kies eerst een bibliotheektitel",
  "settings.ruleTestStoredFileLoading": "Bestanden laden…",
  "settings.ruleTestStoredFilePlaceholder": "Kies een bestand",
  "settings.ruleTestStoredFileNone":
    "Geen bestanden voor deze titel of aflevering",
  "settings.ruleTestStoredFileFilter": "Bestanden filteren",
  "settings.ruleTestStoredFileLoadFailed":
    "Kan de bestanden van deze titel niet laden.",
  "settings.ruleTestListingFacts": "Listinggegevens",
  "settings.ruleTestListingFactsHelp":
    "Optionele listinggegevens van de indexer. Alles wat leeg blijft, is onbekend (null) voor de regels. De leeftijd van de release wordt berekend vanaf het publicatietijdstip tot nu.",
  "settings.ruleTestListingPublishedAt": "Gepubliceerd op",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z of Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Duim omhoog",
  "settings.ruleTestListingThumbsDown": "Duim omlaag",
  "settings.ruleTestListingPasswordProtected": "Met wachtwoord beveiligd",
  "settings.ruleTestListingUnknown": "Onbekend",
  "settings.ruleTestListingYes": "Ja",
  "settings.ruleTestListingNo": "Nee",
  "settings.ruleTestListingIndexerLanguages":
    "Indexertalen (gescheiden door komma's)",
  "settings.ruleTestListingExtra": "Extra attributen (JSON-object)",
  "settings.ruleTestListingPublishedAtInvalid":
    "Gepubliceerd op moet een datum zijn (2024-01-31), een RFC 3339-tijd met seconden en een zone (2024-01-31T12:00:00Z), of een RFC 2822-datum (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "Stemmen moeten gehele getallen van nul of meer zijn.",
  "settings.ruleTestListingExtraInvalid":
    "Extra attributen moeten een JSON-object zijn.",
  "settings.ruleTestResultRelease": "Gescoorde release",
  "settings.ruleTestResultListingUnknown":
    "Listinggegevens onbekend: dit bestand is ingescand, overgenomen of geïmporteerd voordat listing-snapshots werden bewaard, dus elk listinggegeven is null voor de regels.",
  "settings.ruleTestResultAgeDays": "Leeftijd (dagen)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} bij ophalen",
  "settings.ruleTestResultCapturedAt": "Vastgelegd",

  "settings.refSectionProfile": "— Actieve kwaliteitsprofielconfiguratie",
  "settings.refProfileId": "Unieke profielidentifier",
  "settings.refProfileName": "Weergavenaam profiel",
  "settings.refProfileMain":
    "Of dit het hoofdkwaliteitsprofiel van de titel is; false bij een toegevoegd kwaliteitsprofiel",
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
  "settings.refProfileScoringPersona":
    "Bepaalde persona: balanced, audiophile, efficient of compatible",
  "settings.refProfileScoringOverrides":
    "Expliciete profielkeuzes; null laat de standaard van de persona ongewijzigd",
  "settings.refSectionScoringOverrides": "— Scoringsoverschrijvingen",
  "settings.refOverrideX265":
    "Niet-4K HEVC toestaan; null neemt de standaard van de persona over",
  "settings.refOverrideDolbyVision":
    "Dolby Vision zonder fallback afwijzen; null neemt de standaard van de persona over",
  "settings.refOverrideCompact":
    "Compacte encodes verkiezen; null neemt de standaard van de persona over",
  "settings.refOverrideLossless":
    "Lossless audio verkiezen; null neemt de standaard van de persona over",
  "settings.refOverrideUpscaled":
    "Opgeschaalde releases bestraffen; null neemt de standaard van de persona over",
  "settings.refCtxCoverageTotalRuntime":
    "Gecombineerde speelduur in minuten van wat de release dekt, indien bekend",
  "settings.refCtxCoverageMemberRuntime":
    "Speelduur in minuten van één gedekt onderdeel, indien bekend",
  "settings.refCtxCoverageMemberCount":
    "Aantal gedekte onderdelen, indien bekend",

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
    "Waar de score wordt gebruikt: canonical (zoeken, ophalen en bibliotheekscoring) of post_download (de importcontrole van het gedownloade bestand)",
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
  "settings.pp.timeoutLabel": "Time-out",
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
  "settings.baseUrl": "Basis-URL",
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
  "settings.pluginCategoryUsenetIndexer": "Usenet-indexer",
  "settings.pluginCategoryTorrentIndexer": "Torrent-indexer",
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
  "settings.pluginRevertToBundled": "Terug naar meegeleverde versie",
  "settings.pluginRevert": "Terugzetten",
  "settings.pluginUninstallWarning":
    "Het verwijderen van deze plugin wist al zijn instellingen definitief. Schakel de plugin liever uit als je je instellingen wilt behouden.",
  "settings.pluginRevertToBundledWarning":
    "Dit verwijdert de gedownloade override voor '{{name}}' en zet terug naar de meegeleverde ingebouwde plugin.",
  "settings.pluginBuiltin": "Ingebouwd",
  "settings.pluginInstalled": "Geïnstalleerd",
  "settings.pluginOfficial": "Officieel",
  "settings.pluginVerifiedCommunity": "Geverifieerde community",
  "settings.pluginUnverified": "Niet geverifieerd",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Verouderd",
  "settings.pluginBlocked": "Geblokkeerd",
  "settings.pluginBlockedNotRunning": "Niet actief",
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
  "settings.pluginManualRepoUrl": "GitHub-repository van plugin",
  "settings.pluginInspectManual": "Repo inspecteren",
  "settings.pluginOverride": "Overschrijven",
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
    "Plugin '{{name}}' teruggezet naar de meegeleverde ingebouwde versie.",
  "status.pluginUninstalled": "Plugin '{{name}}' gedeïnstalleerd.",
  "status.pluginUpgraded": "Plugin '{{name}}' geüpgraded naar v{{version}}.",
  "status.pluginsUpgradeQueued":
    "Upgrades in wachtrij gezet voor {{count}} plugins.",
  "status.pluginAutoUpdateSettingsSaved":
    "Instelling voor automatische plugin-updates opgeslagen.",
  "status.pluginToggled": "Plugin '{{name}}' {{state}}.",
  "status.catalogRefreshed": "Plugincatalogus vernieuwd.",

  "form.indexerNamePlaceholder": "Mijn Newznab Indexer",
  "form.indexerRateLimitSeconds":
    "Minimumaantal seconden tussen zoekopdrachten",
  "form.indexerRateLimitSecondsPlaceholder": "Geen vertraging",
  "form.indexerRateLimitSecondsInvalid":
    "Het minimumaantal seconden tussen zoekopdrachten moet een geheel getal zijn, of leeg voor geen vertraging.",
  "form.indexerMaxQueriesPerMinute": "Max. zoekopdrachten per minuut",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Geen limiet",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Het maximumaantal zoekopdrachten per minuut moet een geheel getal van minstens 1 zijn, of leeg voor geen limiet.",
  "form.indexerMaxRequestsPerMonth": "Max. aanvragen per maand",
  "form.indexerMaxGrabsPerMonth": "Max. ophaalacties per maand",
  "form.indexerMonthlyLimitPlaceholder": "Geen limiet",
  "form.indexerMonthlyLimitHelp":
    "Telt alleen verkeer dat deze Scryer-instantie ziet. Een ophaalactie wordt gereserveerd voordat de release wordt opgehaald en blijft meetellen als de uitkomst onzeker is. Limieten worden op de eerste van elke maand om 00:00 UTC teruggezet.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Het maximumaantal aanvragen per maand moet een geheel getal van minstens 1 zijn, of leeg voor geen limiet.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Het maximumaantal ophaalacties per maand moet een geheel getal van minstens 1 zijn, of leeg voor geen limiet.",
  "form.providerTypePlaceholder": "Providertype",
  "form.subtitleProviderValidation": "Naam en providertype zijn verplicht.",
  "form.subtitleProviderFacetsRequired":
    "Kies minstens één inhoudstype. Scryer zoekt nooit bij een provider zonder inhoudstype.",
  "form.apiKeyInputPlaceholder": "API-sleutel",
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
  "qualityProfile.qualityPreference": "Kwaliteitsvoorkeur",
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
  "qualityProfile.allowBdDisk": "BD-disc",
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
  "qualityProfile.minScoreToGrab": "Minimale score om op te halen",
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
  "seasonSection.seasonSearchResults": "Zoekresultaten voor {{season}}",
  "seasonSection.noEpisodeRecords": "Geen afleveringsrecords voor dit seizoen.",
  "seriesOverview.selectColumn": "Selecteren",
  "seriesOverview.layoutSeasonOther": "Overige afleveringen",
  "seriesOverview.officialEpisodeNumber": "Officieel nummer: {{number}}",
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
  "mediaFile.reviewRequired": "Beoordeling vereist",
  "mediaFile.discReviewInventory":
    "Titels uit de laatste inspectie. De opgeslagen keuze en afleveringskoppelingen blijven gelden tot je een gevalideerde keuze opslaat.",
  "scoring.current": "Huidige score",
  "scoring.score": "Score",
  "scoring.previous": "Vorige score",
  "scoring.change": "Wijziging",
  "scoring.decision": "Beslissing",
  "scoring.manualOverride": "Handmatige keuze",
  "scoring.needsRefresh": "Moet worden vernieuwd",
  "scoring.timeSensitive": "Tijdgevoelig",
  "scoring.customRule": "Aangepaste regel",
  "scoring.systemRule": "Systeemregel",
  "scoring.rejected": "Afgewezen",
  "scoring.refreshOne": "Score vernieuwen",
  "scoring.refreshSelected": "Scores vernieuwen",
  "scoring.refreshFailed":
    "Kan scores niet vernieuwen. Controleer je selectie en rechten.",
  "mediaFile.primary": "Primair",
  "mediaFile.additional": "Extra",
  "mediaFile.makePrimary": "Primair maken",
  "mediaFile.audioCount": "{{count}} audio",
  "mediaFile.commentary": "Commentaar",
  "mediaFile.audioDescription": "Audiodescriptie",
  "mediaFile.hearingImpaired": "Voor slechthorenden",
  "mediaFile.program": "Programma {{id}}",
  "mediaFile.discTitle": "Afspeeltitel van de schijf",
  "mediaFile.discReviewAction": "Schijf vraagt aandacht",
  "mediaFile.discOutcomeAutomatic":
    "Titel {{id}} ({{duration}}) wordt afgespeeld, automatisch gekozen als de langste volledige titel.",
  "mediaFile.discOutcomeManual":
    "Titel {{id}} ({{duration}}) wordt afgespeeld, door jou gekozen. Automatische selectie staat uit voor deze schijf.",
  "mediaFile.discOutcomeUnselected":
    "Er kon geen afspeelbare titel worden gekozen. Kies er hieronder een.",
  "mediaFile.discOutcomeIncomplete":
    "De inspectie van de gekozen titel is niet voltooid ({{status}}). Kies een volledige titel of controleer het bestand opnieuw.",
  "mediaFile.discChooseTitle": "Welke titel moet worden afgespeeld",
  "mediaFile.discAutomaticCurrent": "Momenteel titel {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} hoofdstuk(ken)",
  "mediaFile.discTitleAudioCount": "{{count}} audiospoor/-sporen",
  "mediaFile.discTitleNotSelectable": "Inspectie {{status}}",
  "mediaFile.discTitleMissing": "Niet meer op de schijf",
  "mediaFile.discPlaying": "Wordt afgespeeld",
  "mediaFile.discUseTitle": "Deze titel gebruiken",
  "mediaFile.discStreamsAndChapters": "Streams en hoofdstukken",
  "mediaFile.discTechnicalDetails": "Technische details",
  "mediaFile.discTitleIdentity": "Titel {{id}}",
  "mediaFile.discInspectTitles":
    "Streams en hoofdstukken van titels inspecteren",
  "mediaFile.discAngleInventory":
    "{{count}} camerahoek(en). De media-inspectie dekt de eerste hoek indien beschikbaar.",
  "mediaFile.discTitleAliases": "Gelijkwaardige titel-id's: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "De inspectie van deze titel heeft het analysebudget bereikt.",
  "mediaFile.discTitleStreams": "Titelstreams",
  "mediaFile.discTitleStreamsUnknown":
    "Er zijn geen streammetadata voor deze titel teruggevonden.",
  "mediaFile.discTitleChapters": "Titelhoofdstukken",
  "mediaFile.discTitleChaptersUnknown":
    "Er zijn geen hoofdstukmetadata voor deze titel teruggevonden.",
  "mediaFile.discChapterIdentity": "Hoofdstuk {{id}}",
  "mediaFile.discEpisodeMapping": "Schijftitels aan afleveringen koppelen",
  "mediaFile.discMappingScope":
    "Kies één aflevering voor elke afspeeltitel op de schijf. Niet-gekoppelde titels maken geen afleveringen beschikbaar. De ISO blijft één bestand.",
  "mediaFile.discMappingSave": "Afleveringskoppelingen opslaan",
  "mediaFile.discMappingFailed": "Kan de afleveringskoppelingen niet opslaan",
  "mediaFile.discMappingLoading": "Afleveringen laden…",
  "mediaFile.discMappingNone": "Geen aflevering",
  "mediaFile.discAutomatic": "Automatisch langste geldige titel",
  "mediaFile.discSaving": "Titel wordt geïnspecteerd…",
  "mediaFile.discSelectionFailed":
    "Kan de keuze van de schijftitel niet opslaan",
  "mediaFile.analysisHeading": "Media-inspectie {{status}}",
  "mediaFile.analysisLatestInspection":
    "Laatste inspectie {{status}} om {{time}}",
  "mediaFile.analysisPreviousRetained":
    "De vorige opgeslagen inspectie blijft behouden.",
  "mediaFile.analysisNoneSaved":
    "Er is voor dit bestand geen inspectie opgeslagen.",
  "mediaFile.analysisBudgetExhausted": "Het inspectiebudget is opgebruikt.",
  "mediaFile.analysisSummary":
    "Duur {{duration}} · totaal {{overall}} · video {{video}}",
  "mediaFile.analysisBudgetStopped":
    "De inspectie stopte bij het analysebudget.",
  "mediaFile.analysisProgram": "Programma {{id}}",
  "mediaFile.analysisProgramStreams": "streams {{ids}}",
  "mediaFile.analysisSelected": "geselecteerd",
  "mediaFile.analysisChapters": "Hoofdstukken",
  "mediaFile.analysisAttachments": "Bijlagen",
  "mediaFile.analysisUnknownType": "onbekend type",
  "mediaFile.analysisBytes": "{{count}} bytes",
  "mediaFile.analysisCaptionService":
    "{{standard}}-ondertitelingsdienst {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "onbekende taal",
  "mediaFile.streamUnknownCodec": "onbekende codec",
  "mediaFile.streamLanguage": "Taal",
  "mediaFile.streamProfileLevel": "Profiel / niveau",
  "mediaFile.streamBitrate": "Bitrate",
  "mediaFile.streamEstimatedBitrate": "Geschatte bitrate",
  "mediaFile.streamDimensions": "Afmetingen",
  "mediaFile.streamPixelFormat": "Pixelformaat / diepte",
  "mediaFile.streamFieldOrder": "Veldvolgorde",
  "mediaFile.streamAspectRotation": "Beeldverhouding / rotatie",
  "mediaFile.streamDeclaredFrameRate": "Opgegeven framerate",
  "mediaFile.streamObservedFrameRate": "Waargenomen framerate",
  "mediaFile.streamVfrUnknown": "variabele framerate onbekend",
  "mediaFile.streamVfrObserved": "variabele framerate waargenomen",
  "mediaFile.streamVfrNotObserved": "constante framerate",
  "mediaFile.streamHdr": "HDR-signalen",
  "mediaFile.streamNoHdr": "geen",
  "mediaFile.streamColor": "Kleurprimaire / overdracht / matrix",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Masteringluminantie",
  "mediaFile.streamDolbyVision": "Dolby Vision-profiel / compatibiliteit",
  "mediaFile.streamChannels": "Kanalen / indeling",
  "mediaFile.streamSampleRate": "Samplerate / formaat",
  "mediaFile.streamSampleDepth": "Sampledieptes",
  "mediaFile.streamUnknownLayout": "onbekende indeling",
  "mediaFile.diagnose": "Structurele headers inspecteren",
  "mediaFile.diagnosing": "Headers worden geïnspecteerd…",
  "mediaFile.diagnosticsFailed": "Kan dit bestand niet inspecteren",
  "mediaFile.diagnosticsScope":
    "Begrensde steekproeven van headers valideren niet elk pakket of elk gedecodeerd beeld en de audio-inhoud.",
  "mediaFile.diagnosticsRead": "{{bytes}} bytes gelezen in {{milliseconds}} ms",
  "mediaFile.diagnosticsSamples":
    "{{packets}} transportpakketten en {{frames}} frameheaders bemonsterd",
  "mediaFile.diagnosticsCoverage":
    "{{percent}}% van de bronbytes geïnspecteerd",
  "mediaFile.diagnosticsRanges": "Geïnspecteerde bytebereiken",
  "mediaFile.diagnosticsTruncated":
    "Sommige bereiken of waarschuwingen zijn weggelaten omdat de limiet van het rapport is bereikt.",
  "mediaFile.subtitleCount": "{{count}} subs",
  "mediaFile.delete": "Bestand verwijderen",
  "mediaFile.markBad": "Als slecht markeren",
  "mediaFile.markBadFile": "Als slecht markeren: {{file}}",
  "mediaFile.numberedVersion": "Bestandsversie {{number}}",
  "mediaFile.markBadDescription":
    "Meld {{file}} als slecht. Meldingsregels of een beheerder bepalen wat er daarna gebeurt.",
  "mediaFile.markBadOnly": "Alleen als slecht markeren",
  "mediaFile.markBadOnlyHint":
    "Houd het bestand op schijf en markeer het als slecht, zodat hetzelfde bestand niet opnieuw voor deze titel wordt geïmporteerd.",
  "mediaFile.markBadDeleteSearch": "Als slecht markeren, verwijderen en zoeken",
  "mediaFile.markBadDeleteSearchHint":
    "Vraag ook een beheerder om het bestand te verwijderen en naar een vervanging te zoeken.",
  "mediaFile.markBadReason": "Wat is er mis met dit bestand?",
  "mediaIssue.reasonLabel": "Reden",
  "mediaIssue.reason.corrupted": "Speelt niet af, of speelt beschadigd af",
  "mediaIssue.reason.wrongContent": "Verkeerde film of aflevering",
  "mediaIssue.reason.wrongLanguage": "Verkeerde audiotaal",
  "mediaIssue.reason.audioOutOfSync": "Audio niet synchroon",
  "mediaIssue.reason.poorQuality":
    "Veel slechter dan de kwaliteit doet vermoeden",
  "mediaIssue.reason.other": "Iets anders",
  "mediaFile.submitBadReport": "Melding versturen",
  "mediaFile.markBadSubmitted": "Melding van slechte media verstuurd",
  "mediaFile.markBadSubmitFailed":
    "De melding kon niet worden verstuurd. Controleer of deze versie nog beschikbaar is en probeer het opnieuw.",
  "mediaIssue.reviewTitle": "Beoordeling van slechte media",
  "mediaIssue.reviewHint":
    "Een als slecht gemarkeerd bestand kan via de geblokkeerde releases van de titel weer worden vrijgegeven.",
  "mediaIssue.library": "Bibliotheek",
  "mediaIssue.reviewStatus": "Beoordelingsstatus",
  "mediaIssue.pending": "Wacht op beoordeling",
  "mediaIssue.approved": "Geaccepteerd",
  "mediaIssue.rejected": "Afgewezen",
  "mediaIssue.canceled": "Geannuleerd",
  "mediaIssue.allReports": "Alle meldingen",
  "mediaIssue.noPending":
    "Er wachten geen meldingen op beoordeling in deze bibliotheek.",
  "mediaIssue.noReports":
    "Geen meldingen van slechte media in deze bibliotheek.",
  "mediaIssue.reportsFailed":
    "Kan de meldingen niet laden. Vernieuw om het opnieuw te proberen.",
  "mediaIssue.previousPage": "Vorige pagina",
  "mediaIssue.nextPage": "Volgende pagina",
  "mediaIssue.viewReport": "Melding bekijken",
  "mediaIssue.hideReport": "Melding verbergen",
  "mediaIssue.episodes": "Afleveringen",
  "mediaIssue.requestedAction": "Gevraagde actie",
  "mediaIssue.approvedAction": "Uitgevoerde actie",
  "mediaIssue.executionError": "Uitvoeringsfout",
  "mediaIssue.notStarted": "Geen actie gestart",
  "mediaIssue.blocked": "Als slecht gemarkeerd",
  "mediaIssue.deleting": "Wordt verwijderd",
  "mediaIssue.deleteFailed": "Verwijderen mislukt",
  "mediaIssue.noEligibleRelease": "Geen geschikte vervangende release",
  "mediaIssue.downloadQueued": "Vervangende download in wachtrij",
  "mediaIssue.replacementImported": "Vervanging geïmporteerd",
  "mediaIssue.searching": "Zoeken naar vervanging",
  "mediaIssue.delete": "Verwijderen",
  "mediaIssue.deleteTitle": "Dit bestand verwijderen en opnieuw zoeken?",
  "mediaIssue.deleteHint":
    "Het bestand wordt als slecht gemarkeerd en verwijderd, samen met een eventuele kopie in de downloadmap. Scryer zoekt daarna naar een vervanging.",
  "mediaIssue.deleteRecycleHint":
    "Het bestand wordt als slecht gemarkeerd en naar de prullenbak verplaatst, samen met een eventuele kopie in de downloadmap. Scryer zoekt daarna naar een vervanging.",
  "mediaIssue.deletePermanentHint":
    "De prullenbak staat uit. Het bestand wordt als slecht gemarkeerd en definitief verwijderd, samen met een eventuele kopie in de downloadmap. Scryer zoekt daarna naar een vervanging.",
  "mediaIssue.deleteAndSearch": "Verwijderen en zoeken",
  "mediaIssue.markBadKeepFile": "Als slecht markeren, bestand behouden",
  "mediaIssue.markBadTitle": "Dit bestand als slecht markeren?",
  "mediaIssue.markBadHint":
    "Het bestand blijft op schijf. Hetzelfde bestand wordt niet opnieuw voor deze titel geïmporteerd.",
  "mediaIssue.rejectTitle": "Deze melding afwijzen?",
  "mediaIssue.hardLinkedPair":
    "Dit bestand is gehardlinkt aan de kopie in de downloadmap, dus beide namen wijzen naar dezelfde gegevens. Verwijderen maakt alleen ruimte vrij als beide namen verdwijnen. Verwijder beide namen of annuleer.",
  "mediaIssue.deleteBothNames": "Beide namen verwijderen",
  "mediaIssue.unexpectedPreviewScope":
    "Het voorbeeld wijst niet precies één mediabestand aan, dus dit bestand kan niet worden verwijderd.",
  "mediaIssue.reviewSaved":
    "Beoordeling opgeslagen. Ga naar Alle meldingen om de uitvoeringsstatus te zien.",
  "mediaIssue.recycleBinUnavailable":
    "De prullenbak staat aan maar kan niet worden gebruikt, dus er is niets verwijderd. Controleer de instellingen ervan, of markeer het bestand als slecht en behoud het.",
  "mediaIssue.remediationUnavailable":
    "Deze melding komt niet in aanmerking voor de gekozen actie.",
  "mediaIssue.reportedFileChanged":
    "Het gemelde bestand komt niet meer overeen met de melding. Vraag om een nieuwe melding voor het huidige bestand.",
  "mediaIssue.reject": "Afwijzen",
  "mediaIssue.rejectHint":
    "Het bestand wordt niet als slecht gemarkeerd en er verandert niets op schijf.",
  "subtitle.batchProgress":
    "Ondertitels zoeken: {{completed}} van {{total}} verwerkt.",
  "subtitle.batchCompleted":
    "Zoeken naar ondertitels voltooid: {{downloaded}} gedownload, {{warnings}} items met waarschuwingen.",
  "subtitle.batchRunFailed":
    "Zoeken naar ondertitels mislukt. Controleer de taakdetails en probeer het opnieuw.",
  "subtitle.batchSearch": "Ondertitels zoeken",
  "subtitle.batchQueued":
    "Zoeken naar ondertitels staat in de wachtrij op de achtergrond.",
  "subtitle.batchFailed":
    "Kan het zoeken naar ondertitels niet in de wachtrij zetten.",
  "subtitle.batchSelectionInvalid":
    "Kies tussen één en 1000 afleveringen uit dezelfde serie.",
  "subtitle.batchLanguagesRequired":
    "Stel gewenste ondertiteltalen in voordat je zoekt.",
  "subtitle.batchAlreadyRunning":
    "Er loopt al een ondertitelbatch voor afleveringen.",
  "subtitle.search": "Ondertitels zoeken",
  "subtitle.searching": "Zoeken…",
  "subtitle.download": "Downloaden",
  "subtitle.downloading": "Downloaden…",
  "subtitle.noResults": "Geen ondertitels gevonden",
  "subtitle.score": "Score",
  "subtitle.scoreWithValue": "Score: {{score}}",
  "subtitle.hearingImpaired": "HI",
  "subtitle.forced": "Geforceerd",
  "subtitle.aiTranslated": "AI",
  "subtitle.machineTranslated": "Machinaal",
  "subtitle.external": "Extern",
  "subtitle.manualSearch": "Handmatig zoeken",
  "subtitle.providersRequiredTitle": "Ondertitelprovider vereist",
  "subtitle.providersRequiredBody":
    "Voeg minstens één ondertitelprovider toe en schakel die in voordat je naar ondertitels zoekt.",
  "subtitle.providersRequiredAction": "Ondertitelproviders openen",
  "subtitle.providerUnavailableTitle": "Ondertitelservice niet beschikbaar",
  "subtitle.providerUnavailableBody":
    "Ondertitelservice is momenteel niet beschikbaar voor dit bestand.",
  "subtitle.subtitlesDisabledTitle": "Ondertiteldownloads staan uit",
  "subtitle.subtitlesDisabledBody":
    "Zet ondertiteldownloads aan in de ondertitelinstellingen voordat je naar ondertitels zoekt.",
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
  "settings.releaseNumberingLabel": "Releasenummering",
  "settings.releaseNumberingAuto": "Automatisch",
  "settings.releaseNumberingOfficial": "Officiële volgorde",
  "settings.releaseNumberingAlternate": "Alternatieve volgorde",
  "settings.releaseNumberingDvd": "Dvd-volgorde",
  "settings.releaseNumberingHelper":
    "Hoe afleveringsnummers in releasenamen worden gelezen.",
  "settings.libraryNumberingLabel": "Bibliotheeknummering",
  "settings.libraryNumberingOfficial": "Officiële seizoenen",
  "settings.libraryNumberingCommunity": "Communityseizoenen",
  "settings.libraryNumberingSameAsOfficial":
    "Gelijk aan officieel voor deze serie",
  "settings.libraryNumberingSwitchTitle":
    "Bestanden hernoemen voor de nieuwe bibliotheeknummering",
  "settings.libraryNumberingSwitched": "Bibliotheeknummering gewijzigd",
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
  "settings.importModeHardlinkCopy": "Hardlink / kopie",
  "settings.importModeMove": "Verplaatsen",
  "settings.setPermissionsLinuxLabel": "Unix-permissies instellen",
  "settings.setPermissionsLinuxDescription":
    "Pas geconfigureerde file mode en groep toe bij Unix-imports. Numerieke groepen worden als GID's behandeld.",
  "settings.fileChmodLabel": "Chmod voor bestanden",
  "settings.folderChmodLabel": "Chmod voor mappen",
  "settings.chownGroupLabel": "Groepseigenaar",
  "settings.fileChmodDeriveFromFolder": "Afleiden van folder chmod",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Eigenaar schrijven, overige lezen",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Eigenaar & groep schrijven, overige lezen",
  "settings.chmodPresetOwnerGroupWrite": "Eigenaar & groep schrijven",
  "settings.chmodPresetOwnerWriteGroupRead": "Eigenaar schrijven, groep lezen",
  "settings.chmodPresetEveryoneWrite": "Iedereen schrijven",
  "settings.chmodPresetCustom": "Aangepast",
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
  "settings.minAvailability.default": "Standaard van de bibliotheek gebruiken",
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
  "status.blocklistEntryCleared": "Geblokkeerde release verwijderd",
  "status.episodeFilesDeleteQueued":
    "Verwijdering van {{count}} afleveringsbestanden in wachtrij gezet",
  "status.episodeFilesDeleted": "{{count}} afleveringsbestanden verwijderd",
  "status.mediaFileDeleteQueued":
    "Verwijdering van het mediabestand in de wachtrij gezet",
  "status.mediaFileDeleted": "Het mediabestand is verwijderd",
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
  "status.languageSaveFailed":
    "Kan de taal niet in je profiel opslaan; andere browsers houden hun huidige taal.",
  "status.catalogViewSaveFailed":
    "Kan deze indeling niet in je profiel opslaan; ze geldt alleen in deze browser.",

  "status.editingIndexer": "Indexer {{name}} bewerken",
  "status.editingDownloadClient": "Downloadclient {{name}} bewerken",
  "status.editingSubtitleProvider": "Ondertitelprovider {{name}} bewerken",
  "status.deletingUser": "Gebruiker {{name}} verwijderen?",
  "status.deletingUserListsWarning":
    "De lijsten die deze gebruiker volgt en hun synchronisatiegeschiedenis worden ook verwijderd.",
  "status.userDeleted": "Gebruiker {{name}} verwijderd.",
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
    "De plugin kan deze instellingen niet gebruiken. Controleer ze en probeer het opnieuw.",
  "plugins.failure.authFailed":
    "De dienst heeft de inloggegevens geweigerd. Controleer de API-sleutel, gebruikersnaam of het wachtwoord.",
  "plugins.failure.rateLimited":
    "De dienst vroeg Scryer om het rustiger aan te doen. Probeer het over een tijdje opnieuw.",
  "plugins.failure.upstreamUnavailable":
    "De dienst was niet bereikbaar of gaf geen antwoord. Controleer het adres en probeer het opnieuw.",
  "plugins.failure.unsupported": "De plugin ondersteunt dit niet.",
  "plugins.failure.temporary":
    "De plugin liep tegen een tijdelijk probleem aan. Probeer het over een tijdje opnieuw.",
  "plugins.failure.permanent":
    "De plugin kon dit verzoek niet uitvoeren. Opnieuw proberen helpt pas als er iets verandert.",
  "plugins.failure.hostFailure":
    "De plugin is onverwacht gestopt. Het Scryer-logboek bevat de details.",
  "plugins.failure.timedOut":
    "De plugin deed er te lang over om te antwoorden.",
  "plugins.failure.resourceLimit": "De plugin had onvoldoende geheugen.",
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
    "De dienst stuurde een antwoord dat de plugin niet kon lezen. Controleer of het adres naar de juiste dienst verwijst.",
  "plugins.failure.quotaExceeded":
    "Het account heeft zijn quotum bij de dienst opgebruikt. Wacht tot het wordt gereset of verhoog de limiet.",
  "plugins.failure.itemNotFound": "De dienst heeft dit item niet meer.",
  "plugins.failure.downloadRejected":
    "De downloadclient heeft deze download geweigerd.",
  "plugins.failure.pathNotWritable":
    "De plugin kon niet schrijven naar de ingestelde map. Controleer of de map bestaat en beschrijfbaar is.",
  "plugins.failure.unknown": "De plugin heeft een probleem gemeld: {{code}}.",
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
  "status.grabFailed": "Het ophalen is mislukt.",
  "status.grabResultUnavailable":
    "Het ophalen is voltooid, maar het resultaat is niet meer beschikbaar. Controleer de downloadwachtrij.",
  "status.grabOutcomeUnknown":
    "Het ophalen kon niet tot het einde worden gevolgd. Controleer de downloadwachtrij.",
  "status.apiError": "Verzoek mislukt",
  "status.permissionDenied": "Je hebt geen permissie voor deze actie.",

  "user.created": "Gebruiker {{name}} aangemaakt.",
  "user.permissionsUpdated": "Permissies bijgewerkt voor {{name}}.",
  "user.passwordUpdated": "Wachtwoord bijgewerkt voor {{name}}.",
  "user.mfaReset": "Authenticatiefactoren gereset voor {{name}}.",

  "profile.accountInfo": "Account",
  "profile.appearance": "Weergave",
  "profile.facetVisibility": "Mediatypen",
  "profile.facetVisibilityDescription":
    "Kies welke mediatypen verschijnen in navigatie, Ontdekken, zoeken en keuzelijsten. Titels die je al hebt, blijven bereikbaar.",
  "profile.facetVisibilityLastVisible":
    "Er moet minstens één mediatype zichtbaar blijven.",
  "profile.facetVisibilityDisabledByAdmin":
    "Een beheerder heeft dit mediatype voor iedereen uitgeschakeld.",
  "profile.facetVisibilitySaved": "Voorkeur voor mediatypen opgeslagen.",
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
  "profile.totp": "Authenticator-app",
  "profile.totpDescription":
    "Gebruik een eenmalige code uit 1Password of een andere authenticator voor step-up verificatie.",
  "profile.totpStartEnrollment": "Authenticator instellen",
  "profile.totpOpenSetupLink": "Setuplink openen",
  "profile.totpSecret": "Instelsleutel",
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
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} zoekstappen voltooid. {{title}}",
  "wanted.searchNoEligibleWork":
    "Er zijn geen gemonitorde items die moeten worden gedownload of geüpgraded.",
  "wanted.searchNoAcceptableReleases":
    "Zoeken voltooid; geen acceptabele releases gevonden.",
  "wanted.searchSnapshotMissing":
    "Het zoekantwoord was onvolledig. Controleer Activiteit voordat je het opnieuw probeert.",
  "wanted.searchInvalidSeason":
    "Dit seizoen kon niet worden bepaald. Vernieuw de titel en probeer het opnieuw.",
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
  "wanted.decision.titleYearMismatch": "Ander jaar",
  "wanted.decision.episodicReleaseForMovie": "Afleveringen, geen film",
  "wanted.decision.episodeMismatch": "Aflevering komt niet overeen",
  "wanted.decision.categoryMismatch": "Categorie komt niet overeen",
  "wanted.decision.ambiguousIdentity": "Onduidelijke identiteit",
  "wanted.decision.qualityBlocked": "Geblokkeerd door kwaliteit",
  "wanted.decision.episodeAvailabilityBlocked": "Wacht op uitzenddatum",
  "wanted.decision.minimumSeeders": "Te weinig seeders",
  "wanted.decision.packBelowMissingThreshold":
    "Pack onder drempel voor ontbrekende items",
  "wanted.decision.packForSingleEpisode": "Pack voor één aflevering",
  "wanted.decision.upgradeRejected": "Upgrade afgewezen",
  "wanted.decision.pendingDelay": "Wacht op vertraging",
  "wanted.decision.alreadyActive": "Al actief",
  "wanted.decision.queuedItemBlocksUpgrade": "Wacht op de huidige download",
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
  "wanted.tabWaiting": "Wacht op beschikbaarheid",
  "waiting.title": "Wacht op beschikbaarheid",
  "waiting.noItems": "Er wachten geen gemonitorde films op beschikbaarheid.",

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
  "setup.restoreRefusal.deadlineExceeded":
    "Het herstel duurde langer dan de limiet van één uur en is veilig gestopt. Probeer het opnieuw.",
  "setup.restoreRefusal.maintenanceActive":
    "Er loopt al een herstel of recovery. Wacht tot die klaar is.",
  "setup.restoreRefusal.interrupted":
    "Het herstel is onderbroken voordat het klaar was. Probeer het opnieuw.",
  "setup.restoreRefusal.attemptNotFound":
    "Deze herstelpoging bestaat niet meer. Start het herstel opnieuw.",
  "setup.restoreRefusal.recoveryRequired":
    "Er kon niet worden bevestigd dat het herstel veilig is. Controleer de serverlogs voordat je het opnieuw probeert.",
  "setup.restoreRefusal.operationInvalid":
    "Herstelaanvragen moeten afzonderlijk worden verstuurd. Laad de pagina opnieuw en probeer het nog eens.",
  "setup.restoreRefusal.restartFailed":
    "Het herstel is voorbereid, maar Scryer kon niet opnieuw starten om het toe te passen. Herstel opnieuw proberen voert de herstart opnieuw uit zonder de back-up twee keer klaar te zetten, of start Scryer opnieuw om af te ronden.",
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
  "setup.recommendedHeading": "Aanbevolen",
  "setup.recommendedHint":
    "De plugins die de meeste installaties nodig hebben. Installeer de plugins die passen bij hoe je Scryer gebruikt.",
  "setup.recommendedArchiveTitle": "Archieven uitpakken",
  "setup.recommendedArchiveReason":
    "Installeer dit als je torrents gebruikt of ondertitels downloadt. Beide komen vaak verpakt in RAR- of ZIP-archieven.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Ondertitels",
  "setup.recommendedSubtitlesReason":
    "Installeer dit als Scryer je ondertitels beheert. Enhanced Sync synchroniseert ondertitels met je video, OpenSubtitles dekt films en tv, en Jimaku en AnimeTosho dekken anime.",
  "setup.recommendedAdvancedIndexersTitle": "Geavanceerde indexers",
  "setup.recommendedAdvancedIndexersReason":
    "Installeer dit als je de complexere indexers van Prowlarr gebruikt, die op de Cardigann-engine zijn gebouwd.",
  "setup.recommendedMediaServerTitle": "Mediaserver",
  "setup.recommendedMediaServerReason":
    "Vernieuwt je mediaserver wanneer Scryer iets importeert. Kies degene die je gebruikt.",
  "setup.rulePacksHeading": "Regelpakketten",
  "setup.rulePacksHint":
    "Scoringsregels uit de community die Scryer helpen de beste release te kiezen. Je kunt ze later aanpassen in Instellingen → Regels.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Scoort releases volgens de aanbevelingen van de TRaSH Guides voor releasegroepen, audio, HDR, grootte en ongewenste releases.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Zet dit aan als je anime verzamelt. Verkiest de releases die SeaDex als beste beschikbare vermeldt.",
  "setup.rulePackUnavailable":
    "Nu niet beschikbaar. Vernieuw het register om het opnieuw te proberen.",
  "setup.otherPluginsHeading": "Meer plugins",

  "setup.mediaPathsTitle": "Waar staat je media?",
  "setup.mediaPathsDescription":
    "Stel de rootmappen in waar Scryer je films en series organiseert.",
  "setup.moviesPath": "Filmpad",
  "setup.seriesPath": "Seriepad",
  "setup.animePath": "Animepad",
  "setup.optional": "(optioneel)",
  "setup.browse": "Bladeren",
  "setup.addMediaFolder": "Map toevoegen",
  "setup.removeMediaFolder": "Map verwijderen",
  "setup.mediaPathsNoneChosen":
    "Geen mappen gekozen, dus deze bibliotheek behoudt de mappen die ze heeft.",
  "setup.mediaPathNotReachable": "Nog niet bereikbaar",
  "setup.mediaPathsNotReachableWarning":
    "Sommige mediapaden zijn nog niet bereikbaar. Ze zijn opgeslagen en kun je later wijzigen in Instellingen.",
  "setup.mediaPathsStoredRootsLoaded":
    "De opgeslagen mappen van je bibliotheken zijn geladen en hebben de lijst vervangen. Controleer de mappen en druk dan opnieuw op Volgende.",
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
  "setup.applyingImport": "Import wordt toegepast…",
  "setup.applyingImportDetail":
    "De geïmporteerde monitoringstatus wordt naar je bibliotheken geschreven. Dit gaat door als je de pagina verlaat.",
  "setup.importApplied": "Import toegepast",
  "setup.importAppliedDetail":
    "De monitoringstatus van elke geïmporteerde titel is naar je bibliotheken geschreven.",
  "setup.importFinalizeFailedTitle": "Het afronden van de import is mislukt",
  "setup.importFileEvidence":
    "{{source}} leverde releasegegevens rechtstreeks voor {{direct}} bestanden en voor nog {{history}} via de downloadgeschiedenis.",
  "setup.importFileEvidencePartial":
    "Sommige bestandsgegevens of de downloadgeschiedenis konden niet worden gelezen. De scan gebruikt de beschikbare releasegegevens.",
  "settings.libraryScanArrEvidence":
    "Releasegegevens kwamen uit Arr-bestanden voor {{direct}} bestanden en uit gekoppelde geschiedenis voor nog {{history}}. Conflicten overgeslagen: {{conflicts}}.",
  "setup.titlesApplied": "{{applied}} / {{total}} titels",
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
  "history.eventTypes": "Gebeurtenistypen",
  "history.eventTypesSelected": "{{count}} gebeurtenistypen",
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
  "history.titleMoved": "Verplaatst",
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
  "history.placement": "Plaatsing",
  "history.placementHardLink": "Hardlink gemaakt",
  "history.placementCopy": "Gekopieerd",
  "history.placementSymlink": "Symlink gemaakt",
  "history.placementRenamed": "Op zijn plaats gezet",
  "history.placementAlreadyPresent": "Al in de bibliotheek",
  "history.linkFallbackFailed": "Gekopieerd omdat de hardlink mislukte",
  "history.linkFallbackNotPossible":
    "Gekopieerd omdat een hardlink hier niet mogelijk is",
  "history.linkFallbackUnverifiable":
    "Gekopieerd omdat de hardlink niet kon worden geverifieerd",
  "history.linkFallbackError": "fout {{code}}",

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
  "settings.autoBackupsNextRunNeedsKey":
    "Uitgeschakeld (sla eerst een wachtwoord op)",
  "settings.autoBackupsKeyLabel": "Automatische backupsleutel",
  "settings.autoBackupsKeyHelpLabel": "Over de automatische backupsleutel",
  "settings.autoBackupsSetKey": "Automatische backupsleutel instellen",
  "settings.autoBackupsKeyAlreadySetHint": "(backupsleutel al ingesteld)",
  "settings.autoBackupsKeyCleared": "Back-upsleutel gewist.",
  "settings.autoBackupsClearKeyTitle": "Back-upsleutel wissen?",
  "settings.autoBackupsClearKeyConfirm":
    "De opgeslagen sleutel voor automatische back-ups wordt verwijderd. Bestaande back-ups die ermee zijn gemaakt, hebben hem nog steeds nodig om te herstellen.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "De opgeslagen sleutel voor automatische back-ups wordt verwijderd en automatische back-ups worden uitgeschakeld tot er een nieuwe sleutel is opgeslagen. Bestaande back-ups die ermee zijn gemaakt, hebben hem nog steeds nodig om te herstellen.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Back-upsleutel gewist. Automatische back-ups staan uit tot er een nieuwe sleutel is opgeslagen.",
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
  "settings.backupLocationResetTitle": "De standaard back-upmap gebruiken?",
  "settings.backupLocationResetConfirm":
    "Nieuwe back-ups worden opgeslagen in {{path}}. Bestaande back-ups blijven waar ze zijn en zijn verborgen tot je terugschakelt.",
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
  "settings.recycleBinPath": "Prullenbakmap",
  "settings.recycleBinPathPlaceholder":
    ".scryer-recycle in elke hoofdmap van de bibliotheek",
  "settings.recycleBinPathHelp":
    "Laat leeg om een map .scryer-recycle in elke hoofdmap van de bibliotheek te gebruiken. Een aangepaste map moet een absoluut pad buiten elke hoofdmap van de bibliotheek zijn.",
  "settings.recycleBinPathFilesystemWarning":
    "Houd de map op hetzelfde bestandssysteem als je media. Op een ander bestandssysteem wordt elk bestand bij het verplaatsen naar de prullenbak gekopieerd en daarna het origineel verwijderd; dat is trager en verbreekt hardlinks die met je downloadclient worden gedeeld.",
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
  "settings.recycleBinHistory": "Gerelateerde titelgeschiedenis",
  "settings.recycleBinHistoryFor":
    "Gerelateerde geschiedenis voor {{name}} tonen",
  "settings.recycleBinHistoryEmpty":
    "Er is geen gekoppelde geschiedenis beschikbaar in deze instantie. De titel of gebeurtenissen ontbreken mogelijk, of het item is ouder dan de bewaarde koppelingen met bestanden en acquisities.",
  "settings.recycleBinHistoryTruncated":
    "Deze samenvatting toont maximaal 50 gerelateerde gebeurtenissen uit de laatste 5.000 acquisitie- en bestandsgebeurtenissen voor de titel. Oudere gerelateerde geschiedenis is mogelijk niet opgenomen.",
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
  "settings.recycleBinRestoreBadFileOne":
    "1 item is een bestand dat voor zijn titel als slecht is gemarkeerd.",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} items zijn bestanden die voor hun titels als slecht zijn gemarkeerd.",
  "settings.recycleBinRestoreClearBadFiles":
    "Toch terugzetten en de markering opheffen. Hiervoor heb je het recht nodig om die titels te beheren.",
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
  "settings.recycleBinRetentionDays":
    "Bestanden in de prullenbak bewaren (dagen)",
  "settings.recycleBinRetentionDaysHelp":
    "Bestanden in de prullenbak worden na dit aantal dagen definitief verwijderd.",
  "settings.recycleBinRetentionDaysInvalid":
    "Voer een geheel aantal dagen in van {{min}} tot {{max}}.",
  "settings.recycleBinEffectivePaths": "Verwijderde bestanden gaan nu naar:",
  "settings.recycleBinNoEffectivePaths":
    "Er zijn nog geen hoofdmappen voor bibliotheken geconfigureerd.",
  "settings.recycleBinValidationError":
    "Automatisch opschonen is gepauzeerd tot dit is opgelost: {{error}}",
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
  "appUpgrade.owner.operator": "Beheerder",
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
  "appUpgrade.installationKind.directMsi": "Directe MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS-app",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows-beheerd",
  "appUpgrade.installationKind.disabled": "Uitgeschakeld",
  "appUpgrade.installationKind.unsupported": "Niet ondersteund",
  "appUpgrade.success": "Geüpgraded naar {{version}}",
  "appUpgrade.failed": "Upgrade mislukt.",
  "settings.lifecycleRules": "Levenscyclusregels",
  "nav.rules": "Regels",
  "settings.rulesScoring": "Scoringsregels",
  "settings.lifecycleNavRules": "Regels",
  "settings.lifecycleNavTry": "Een regel proberen",
  "settings.lifecycleNavHistory": "Geschiedenis",
  "settings.lifecycleRuleAction": "Acties",
  "settings.lifecycleActionSequence": "Actiereeks",
  "settings.lifecycleSequenceObserveOnly": "Alleen proefrun",
  "settings.lifecycleSequenceHistoryWaiting": "wacht op een eerdere stap",
  "settings.lifecycleSequenceHistorySearchRequested":
    "zoekopdracht aangevraagd",
  "settings.lifecycleSequenceHistorySearchAccepted": "geaccepteerd",
  "settings.lifecycleSequenceHistoryJob": "taak {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Stoppen met monitoren",
  "settings.lifecycleSequenceStepDeleteFiles": "Bestanden verwijderen",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Kwaliteitsprofiel wijzigen",
  "settings.lifecycleSequenceStepSearch": "Zoeken",
  "settings.lifecycleSequenceStepAddTags": "Tags toevoegen",
  "settings.lifecycleSequenceStepRemoveTags": "Tags verwijderen",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles":
    "Titel en bestanden verwijderen",
  "settings.lifecycleRuleGraceDays": "Wachttijd in dagen",
  "settings.lifecycleRuleGraceDaysHelp":
    "Aantal dagen nadat een onderwerp voor het eerst overeenkomt voordat de actie ervoor aan de beurt is.",
  "settings.lifecycleRuleScheduleHelp":
    "Elke regel draait volgens een eigen schema. Een run evalueert de regel en past die daarna toe op de kandidaten waarvan de wachttijd voorbij is. Het schema wijzigen behoudt de status van de regel. Dagelijkse, wekelijkse en cron-tijden gebruiken de lokale tijd van de server.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Deze regel draait nooit vanzelf. Start hem via Runs en geschiedenis.",
  "settings.lifecycleRuleLibraries": "Toegepaste bibliotheken",
  "settings.lifecycleRuleLibrariesHelp":
    "Laat leeg om op alle bibliotheken toe te passen.",
  "settings.lifecycleRuleLibrariesAll": "Alle bibliotheken",
  "settings.lifecycleRuleCreate": "Levenscyclusregel maken",
  "settings.lifecycleRuleUpdate": "Levenscyclusregel bijwerken",
  "settings.lifecycleRuleCopy": "Kopiëren als nieuwe regel",
  "settings.lifecycleRuleCreateNew": "Nieuwe levenscyclusregel maken",
  "settings.lifecycleRuleValidationRequired":
    "Een naam, matcherbron en actie zijn vereist.",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "Niet-opgeslagen wijzigingen verwerpen?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "De editor voor levenscyclusregels heeft niet-opgeslagen wijzigingen die verloren gaan.",
  "settings.lifecycleRuleDeleting":
    "De levenscyclusregel {{name}} verwijderen?",
  "settings.noLifecycleRulesFound": "Nog geen levenscyclusregels.",
  "settings.lifecycleActionDoNothing": "Niets doen",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Stoppen met monitoren van het bereik, bestanden behouden",
  "settings.lifecycleActionDeleteTitleAndFiles":
    "De titel en de bestanden ervan verwijderen",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Stoppen met monitoren van de titel, alle bestanden verwijderen",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Stoppen met monitoren van de serie, bestaande bestanden verwijderen",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Stoppen met monitoren van het bereik, de bestanden ervan verwijderen",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Stoppen met monitoren van het seizoen, de bestanden ervan verwijderen en daarna de serie verwijderen als die leeg is",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Stoppen met monitoren van het seizoen en daarna van de serie als die leeg is",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Het kwaliteitsprofiel wijzigen en zoeken als het is gewijzigd",
  "settings.lifecyclePreviewTitle": "Voorbeeld",
  "settings.lifecyclePreviewSubtitle":
    "Voer de matcher uit op titels, seizoenen of afleveringen binnen zijn bereik. Het voorbeeld meldt wat zou overeenkomen en verandert niets.",
  "settings.lifecyclePreviewLibrary": "Bibliotheek",
  "settings.lifecyclePreviewLibraryPlaceholder": "Kies een bibliotheek",
  "settings.lifecyclePreviewLimit": "Onderwerpen",
  "settings.lifecyclePreviewLimitHelp": "Maximaal {{max}} onderwerpen per run.",
  "settings.lifecyclePreviewRun": "Voorbeeld uitvoeren",
  "settings.lifecyclePreviewRunning": "Voorbeeld wordt uitgevoerd...",
  "settings.lifecyclePreviewNoTitles": "Er zijn geen titels geëvalueerd.",
  "settings.lifecyclePreviewColOutcome": "Uitkomst",
  "settings.lifecyclePreviewColReasons": "Redencodes",
  "settings.lifecyclePreviewOutcomeMatch": "OVEREENKOMST",
  "settings.lifecyclePreviewOutcomeNoMatch": "GEEN OVEREENKOMST",
  "settings.lifecyclePreviewOutcomeUnknown": "ONBEKEND",
  "settings.lifecyclePreviewOutcomeError": "FOUT",
  "settings.lifecyclePreviewMeta": "Geëvalueerd {{time}} · matcher {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Regel",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "Kies een opgeslagen regel",
  "settings.lifecycleRuleUpdated": "Levenscyclusregel bijgewerkt.",
  "settings.lifecycleRuleCreated":
    "Levenscyclusregel gemaakt en uitgeschakeld opgeslagen.",
  "settings.lifecycleRuleDeleted": "Levenscyclusregel {{name}} verwijderd.",
  "settings.lifecycleRuleState": "Status",
  "settings.lifecycleRuleStateHelp":
    "Uitgeschakelde regels worden nooit geëvalueerd. Een proefrun legt kandidaten vast zonder er iets mee te doen. Ingeschakelde regels handelen naar hun kandidaten zodra elke wachttijd voorbij is.",
  "settings.lifecycleRuleStateUpdated": "{{name}} bijgewerkt.",
  "settings.lifecycleRuleStateDisabled": "Uitgeschakeld",
  "settings.lifecycleRuleStateDisabledHelp": "Wordt nooit geëvalueerd.",
  "settings.lifecycleRuleStateDryRun": "Proefrun",
  "settings.lifecycleRuleStateDryRunHelp":
    "Legt kandidaten vast; voert geen actie uit.",
  "settings.lifecycleRuleStateEnabled": "Ingeschakeld",
  "settings.lifecycleRuleStateEnabledHelp":
    "Handelt naar kandidaten wanneer hun wachttijd voorbij is.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Bewerkt sinds het inschakelen. Bekijk de kandidaten en schakel hem opnieuw in.",
  "settings.lifecycleRuleSystemOwned": "Ingebouwd",
  "settings.lifecycleRuleView": "Bekijken",
  "settings.lifecycleRuleViewTitle": "Ingebouwde regel bekijken",
  "settings.lifecycleRuleSystemOwnedNote":
    "Deze regel wordt met Scryer meegeleverd en kan niet worden bewerkt. Stel de status in via de regellijst.",
  "settings.lifecycleSwitchEnabled": "Levenscyclus",
  "settings.lifecycleSwitchEnabledHelp":
    "Regels evalueren en hun kandidaten op deze instantie tonen.",
  "settings.lifecycleSwitchActionsPaused": "Alle acties pauzeren",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Tijdens de pauze blijven ingeschakelde regels kandidaten vastleggen, maar wordt er niets ontmonitord, gewijzigd of verwijderd.",
  "settings.lifecycleSwitchesLocked":
    "Voor het lezen van de levenscyclusschakelaars is het recht op systeeminstellingen nodig. Vraag een beheerder of levenscyclusregels aan staan en of acties gepauzeerd zijn.",
  "settings.lifecycleSwitchesUpdated": "Levenscyclusinstellingen bijgewerkt.",
  "settings.lifecycleUnpauseConfirmTitle": "Levenscyclusacties hervatten?",
  "settings.lifecycleUnpauseConfirmBody":
    "Ingeschakelde regels handelen naar hun kandidaten zodra elke wachttijd voorbij is, inclusief regels die bestanden verwijderen.",
  "settings.lifecycleUnpauseConfirmAction": "Acties hervatten",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Levenscyclusregels staan niet aan voor deze instantie, dus er worden geen kandidaten getoond.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Elke regel is uitgeschakeld, dus er wordt niets geëvalueerd. Zet eerst een regel op Proefrun.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} verwijdert bestanden. Eenmaal ingeschakeld handelt hij naar de kandidaten hieronder zodra elke wachttijd voorbij is, tenzij acties gepauzeerd zijn.",
  "settings.lifecycleArmDestructiveTitle":
    "Een regel inschakelen die bestanden verwijdert?",
  "settings.lifecycleArmDestructiveLoading":
    "De kandidaten die deze regel al heeft, worden geteld…",
  "settings.lifecycleArmDestructiveCount":
    "{{count}} kandidaten kunnen worden behandeld.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Deze regel heeft nu geen kandidaten die kunnen worden behandeld.",
  "settings.lifecycleArmDestructiveCountChanged":
    "Het aantal kandidaten is gewijzigd: deze regel heeft er nu {{count}}. Bevestig het huidige aantal om verder te gaan.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Bestandsverwijdering inschakelen voor {{count}} titels.",
  "settings.lifecycleArmDestructiveConfirm": "Inschakelen",
  "settings.lifecycleCandidatesTitle": "Binnenkort weg",
  "settings.lifecycleCandidatesSubtitle":
    "Titels die een regel heeft gematcht, eerstvolgende eerst. Hier is nog niets mee gedaan.",
  "settings.lifecycleCandidatesFilterRule": "Regel",
  "settings.lifecycleCandidatesFilterState": "Status",
  "settings.lifecycleCandidatesFilterLibrary": "Bibliotheek",
  "settings.lifecycleCandidatesAllRules": "Alle regels",
  "settings.lifecycleCandidatesAllStates": "Alle statussen",
  "settings.lifecycleCandidatesAllLibraries": "Alle bibliotheken",
  "settings.lifecycleCandidatesColRule": "Regel",
  "settings.lifecycleCandidatesColState": "Status",
  "settings.lifecycleCandidatesColFirstMatched": "Eerst gematcht",
  "settings.lifecycleCandidatesColDue": "Aan de beurt",
  "settings.lifecycleCandidatesHeldSince": "Aangehouden sinds {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Geen kandidaten voldoen aan deze filters.",
  "settings.lifecycleCandidateExclude": "Deze titel uitsluiten",
  "settings.lifecycleCandidateStateObserving": "Wordt geobserveerd",
  "settings.lifecycleCandidateStatePendingAction": "Actie in afwachting",
  "settings.lifecycleCandidateStateDue": "Aan de beurt",
  "settings.lifecycleCandidateStateExecuting": "Wordt uitgevoerd",
  "settings.lifecycleCandidateStateSucceeded": "Geslaagd",
  "settings.lifecycleCandidateStateFailed": "Mislukt",
  "settings.lifecycleCandidateStateCanceled": "Geannuleerd",
  "settings.lifecycleCandidateStateExcluded": "Uitgesloten",
  "settings.lifecycleCandidateStateBlocked": "Geblokkeerd",
  "settings.lifecycleCountdownDueNow": "Nu aan de beurt",
  "settings.lifecycleCountdownInMinutes": "over {{count}} min",
  "settings.lifecycleCountdownInHours": "over {{count}} u",
  "settings.lifecycleCountdownInDays": "over {{count}} d",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} min te laat",
  "settings.lifecycleCountdownOverdueHours": "{{count}} u te laat",
  "settings.lifecycleCountdownOverdueDays": "{{count}} d te laat",
  "settings.lifecycleRunScope": "Bereik",
  "settings.lifecycleRunScopeAll": "Elke regel",
  "settings.lifecycleRunEvaluationNow": "Nu evalueren",
  "settings.lifecycleRunEvaluationRunning": "Evalueren…",
  "settings.lifecycleRunActionsNow": "Acties nu uitvoeren",
  "settings.lifecycleRunActionsRunning": "Acties worden uitgevoerd…",
  "settings.lifecycleRunActionsNeedsRule":
    "Kies hierboven één regel om er nu naar te handelen.",
  "settings.lifecycleRunActionsHeldHelp":
    "Nu handelen evalueert eerst de regel, zoals elke geplande run doet, dus aangehouden titels worden opnieuw bekeken. Een titel die de evaluatie toevoegt en al aan de beurt is, bijvoorbeeld bij een regel zonder wachttijd, wordt in dezelfde run behandeld, verwijderingen inbegrepen.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Kies de regel waarnaar gehandeld moet worden. Regels handelen alleen voor zichzelf, dus nu handelen vereist één regel.",
  "settings.lifecycleRunStarted": "Run gestart.",
  "settings.lifecycleRunNotStarted": "Niets gestart: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Evaluatieruns",
  "settings.lifecycleEvaluationRunsEmpty": "Nog geen evaluatieruns vastgelegd.",
  "settings.lifecycleActionRunsTitle": "Actieruns",
  "settings.lifecycleActionRunsEmpty": "Nog geen actieruns vastgelegd.",
  "settings.lifecycleRunColStarted": "Gestart",
  "settings.lifecycleRunColStatus": "Status",
  "settings.lifecycleRunColCounts": "Aantallen",
  "settings.lifecycleRunColDuration": "Duur",
  "settings.lifecycleRunCounts":
    "{{evaluated}} geëvalueerd · {{matched}} gematcht · {{noMatch}} geen overeenkomst · {{unknown}} onbekend · {{errors}} fouten",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "rev {{revision}}",
  "settings.lifecycleRunStatusRunning": "Actief",
  "settings.lifecycleRunStatusSucceeded": "Geslaagd",
  "settings.lifecycleRunStatusFailed": "Mislukt",
  "settings.lifecycleRunStatusHeld": "Aangehouden",
  "settings.lifecycleRunStatusAlreadySatisfied": "Al voldaan",
  "settings.lifecycleRunStatusSkipped": "Overgeslagen",
  "settings.lifecycleActionRunColAttempt": "Poging",
  "settings.lifecycleExclusionsTitle": "Uitsluitingen",
  "settings.lifecycleExclusionsSubtitle":
    "Titels waarop een levenscyclusregel nooit mag handelen. Een globale uitsluiting geldt voor elke regel.",
  "settings.lifecycleExclusionsEmpty": "Geen uitsluitingen.",
  "settings.lifecycleExclusionColScope": "Bereik",
  "settings.lifecycleExclusionColReason": "Reden",
  "settings.lifecycleExclusionColCreated": "Toegevoegd",
  "settings.lifecycleExclusionScopeGlobal": "Elke regel",
  "settings.lifecycleExclusionRemove": "Uitsluiting verwijderen",
  "settings.lifecycleExclusionRemoved":
    "Uitsluiting voor {{title}} verwijderd.",
  "settings.lifecycleExclusionRemoving":
    "De uitsluiting voor {{title}} verwijderen?",
  "settings.lifecycleExcludeTitle": "Uitsluiten van levenscyclusregels",
  "settings.lifecycleExcludeBody":
    "{{title}} wordt vanaf de volgende evaluatie uitgesloten, en de kandidaat gaat naar uitgesloten.",
  "settings.lifecycleExcludeScope": "Bereik",
  "settings.lifecycleExcludeScopeGlobal": "Elke regel",
  "settings.lifecycleExcludeReason": "Reden",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Waarom deze titel is uitgesloten (optioneel)",
  "settings.lifecycleExcludeConfirm": "Uitsluiten",
  "settings.lifecycleExcluded": "{{title}} uitgesloten van levenscyclusregels.",
  "settings.refLifecycleTitle": "Naslag voor levenscyclusinvoer",
  "settings.refLifecycleIntro":
    "Elke levenscyclusregel krijgt per onderwerp één invoerobject: input.subject geeft aan wat wordt geëvalueerd, input.library zegt waar het staat, input.facts bevat de momentopname van feiten, en de evaluatie-envelop staat op input zelf. Een feit is een eenvoudige waarde, en de sleutel ontbreekt gewoon als er niets te melden is — schrijf dus input.facts.monitored, geen statuscontrole. Als een regel een feit leest dat Scryer voor dat onderwerp niet kon waarnemen, houdt Scryer het onderwerp voor je aan; die controle hoef je nooit zelf te schrijven.",
  "settings.refLifecycleOutputTitle": "Uitvoer van de regel",
  "settings.refLifecycleOutputIntro":
    "Een regel zegt wat er moet gebeuren door acties te definiëren, plus de optionele unknown en reasons. Een onderwerp komt overeen wanneer minstens één actie ervoor geldt. Een beslissing die niet precies deze vorm heeft, wordt afgewezen in plaats van omgezet.",
  "settings.refLifecycleOutputUnknown":
    "unknown — boolean. Stel dit in wanneer de regel zelf niet genoeg ziet om te beslissen; unknown wint altijd van een overeenkomst. Feiten die Scryer niet kon waarnemen, worden al voor je afgehandeld, dus dit is alleen voor je eigen afwegingen.",
  "settings.refLifecycleOutputReasons":
    "reasons — een lijst of set van maximaal 32 korte machinecodes van elk maximaal 120 tekens die de beslissing uitleggen. Ze worden bij de kandidaat opgeslagen en in het voorbeeld getoond.",
  "settings.refLifecycleOutputNoPackage":
    "Schrijf geen package- of importregel. Scryer voegt beide toe wanneer het de regel opslaat en haalt ze weer weg voor de editor.",
  "settings.refLifecycleSectionInput": "— De evaluatie-envelop",
  "settings.refLifecycleInputSchemaVersion":
    "Versie van het levenscyclusinvoerdocument waarvoor deze regel is geschreven",
  "settings.refLifecycleInputEvaluationTime":
    "RFC3339-tijdstip dat één keer per run wordt vastgelegd, zodat elk onderwerp met dezelfde klok vergelijkt. Gebruik het voor datumberekeningen — time.now_ns() bestaat, maar daarmee zou hetzelfde onderwerp bij een nieuwe poging anders kunnen uitvallen.",
  "settings.refLifecycleSectionSubject":
    "— De titel, het seizoen of de aflevering die wordt geëvalueerd",
  "settings.lifecycleFileSummary": "{{count}} bestanden · {{size}}",
  "settings.lifecycleTestTitle": "Kies een titel om te testen",
  "settings.lifecyclePreviewExcluded": "Uitgesloten van acties",
  "settings.lifecyclePreviewEstimatedDue": "Als het nu overeenkomt: {{time}}",
  "settings.lifecyclePreviewDue": "Einde wachttijd: {{time}}",
  "settings.lifecyclePreviewSubject": "Testonderwerp",
  "settings.lifecyclePreviewSample": "Steekproef uit bibliotheek",
  "settings.lifecycleRuleTemplate": "Sjabloon",
  "settings.lifecycleRuleTemplatePlaceholder": "Begin met een sjabloon",
  "settings.lifecycleFileDeleted": "Verwijderd",
  "settings.lifecycleFilePending": "In afwachting",
  "settings.lifecycleFileColPath": "Bestand",
  "settings.lifecycleFileResults": "Bestandsresultaten",
  "settings.lifecycleFileProgress":
    "{{completed}} verwijderd · {{remaining}} resterend",
  "settings.refLifecycleSubjectId":
    "Scryer-id van de titel, collectie of aflevering voor het gekozen bereik",
  "settings.refLifecycleCollectionId":
    "Id van de bijbehorende seizoenscollectie voor seizoen- en afleveringsonderwerpen, indien bekend",
  "settings.refLifecycleSubjectKind":
    "Niveau dat wordt geëvalueerd: title, season of episode",
  "settings.refLifecycleSubjectTitleId":
    "Scryer-id van de titel waartoe het onderwerp behoort",
  "settings.refLifecycleSubjectSeasonNumber":
    "Seizoensnummer voor seizoen- en afleveringsonderwerpen, indien bekend",
  "settings.refLifecycleSubjectEpisodeId":
    "Afleverings-id; alleen aanwezig voor afleveringsonderwerpen",
  "settings.refLifecycleSubjectFacet":
    "Mediafacet van de titel (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Weergavelabel van de titel, het seizoen of de aflevering",
  "settings.refLifecycleSubjectYear": "Releasejaar van de titel, indien bekend",
  "settings.refLifecycleSectionLibrary":
    "— De bibliotheek waarin het onderwerp staat",
  "settings.refLifecycleLibraryId": "Id van de bibliotheek met het onderwerp",
  "settings.refLifecycleLibraryName": "Weergavenaam van die bibliotheek",
  "settings.refLifecycleSectionQualityProfile":
    "— Het kwaliteitsprofiel waarvoor deze evaluatie geldt",
  "settings.refLifecycleQualityProfileId":
    "ID van het kwaliteitsprofiel, indien bekend",
  "settings.refLifecycleQualityProfileName":
    "Naam van het kwaliteitsprofiel, indien bekend",
  "settings.refLifecycleQualityProfileMain":
    "Of dit het hoofdkwaliteitsprofiel van de titel is",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" beslist over acties voor de hele titel over alle bestanden; "quality_profile" beslist over bestands-, zoek-, kwaliteitsprofiel- en ondertitelacties voor alleen de bestanden van dit profiel',
  "settings.refLifecycleSectionSeason": "Seizoen (alleen seizoens-heads)",
  "settings.refLifecycleSeasonId": "ID van het seizoen waarover wordt beslist.",
  "settings.refLifecycleSeasonFacts":
    "De eigen feiten van het seizoen, gelezen door seizoens-heads zoals delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Waarnemingsenveloppen voor de feiten van het seizoen.",
  "settings.refLifecycleSectionEpisode":
    "Aflevering (alleen afleverings-heads)",
  "settings.refLifecycleEpisodeId":
    "ID van de aflevering waarover wordt beslist.",
  "settings.refLifecycleEpisodeNumber":
    "Afleveringsnummer binnen het seizoen, indien bekend.",
  "settings.refLifecycleEpisodeFacts":
    "De eigen feiten van de aflevering, gelezen door afleverings-heads zoals delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Waarnemingsenveloppen voor de feiten van de aflevering.",
  "settings.refLifecycleFactsStorageRoots":
    "Eén item voor elke geconfigureerde hoofdmap waarop de bestanden van het onderwerp staan, met de vrije ruimte van die hoofdmap. Onbekend wanneer een van die hoofdmappen niet kan worden gelezen.",
  "settings.refLifecycleSectionStorageRoots": "Opslaghoofdmap",
  "settings.refLifecycleStorageRootId": "ID van de ingestelde hoofdmap.",
  "settings.refLifecycleStorageRootPath":
    "Pad van de geconfigureerde hoofdmap.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Vrije bytes op het volume van de hoofdmap.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Totaal aantal bytes op het volume van de hoofdmap.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Vrije ruimte op het volume van de hoofdmap, als percentage van het totaal.",
  "settings.refLifecycleFactsStorageRootsValue":
    "De hoofdmappen waarop de bestanden van het onderwerp staan, indien bekend.",
  "settings.refLifecycleSectionFacts":
    "— De momentopname van feiten; elk feit is een eenvoudige waarde, en de sleutel ontbreekt als het feit afwezig is of niet kon worden waargenomen",
  "settings.refLifecycleFactsMonitored": "Of het onderwerp wordt gemonitord",
  "settings.refLifecycleFactsTags":
    "Door gebruikers gedefinieerde tags, overgenomen van de bijbehorende titel, in kleine letters, uit het tagregister dat een beheerder in Instellingen bijhoudt; gereserveerde scryer:-instellingsitems zijn uitgesloten",
  "settings.refLifecycleFactsQualityProfileId":
    "Kwaliteitsprofiel, overgenomen van de bijbehorende titel",
  "settings.refLifecycleFactsAddedAt":
    "Wanneer het onderwerp aan de bibliotheek is toegevoegd",
  "settings.refLifecycleFactsAddedByUserId":
    "Welke gebruiker het onderwerp heeft toegevoegd; afwezig wanneer een scan of Ontdekken het heeft gemaakt",
  "settings.refLifecycleFactsAddedByUsername":
    "Naam van de gebruiker die het onderwerp heeft toegevoegd",
  "settings.refLifecycleFactsRequested":
    "Of een media-aanvraag het onderwerp heeft gemaakt",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Gebruikers die het onderwerp hebben aangevraagd: de indiener plus eventuele extra aanvragers",
  "settings.refLifecycleFactsRequestedByUsernames": "Namen van die aanvragers",
  "settings.refLifecycleFactsRequestedAt":
    "Wanneer de titel voor het eerst is aangevraagd",
  "settings.refLifecycleFactsFirstImportedAt":
    "Wanneer er voor het eerst een bestand voor het onderwerp is geïmporteerd",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Wanneer het onderwerp voor het laatst een upgrade kreeg. Wordt nog niet verzameld, dus altijd onbekend.",
  "settings.refLifecycleFactsHasFile":
    "Of het onderwerp minstens één bestand op schijf heeft",
  "settings.refLifecycleFactsFileCount":
    "Hoeveel bestanden het onderwerp op schijf heeft",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Gecombineerde grootte op schijf van de bestanden van het onderwerp",
  "settings.refLifecycleFactsFiles":
    "De bestanden van het onderwerp, met mediadetails per bestand",
  "settings.refLifecycleFactsEpisodeCount":
    "Hoeveel afleveringen het onderwerp omvat",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Hoeveel van die afleveringen een bestand hebben",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Hoeveel van die afleveringen worden gemonitord",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Hoeveel van die afleveringen niet worden gemonitord omdat het filler- of recapbeleid ze overslaat",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Rang van de aflevering op uitzenddatum binnen de serie",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Rang van het seizoen op basis van de nieuwste in aanmerking komende gedownloade aflevering",
  "settings.refLifecycleFactsActiveDownloads":
    "Of er voor het onderwerp een download loopt. Wordt nog niet verzameld, dus altijd onbekend.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Gebruikers die het onderwerp hebben bekeken. Voor een seizoen of een hele serie alleen gebruikers die elke uitgezonden aflevering daarin hebben bekeken, inclusief afleveringen met ontbrekende bestanden. Toekomstige afleveringen zijn uitgesloten; onbepaalde uitzenddatums of onvolledige signalen zijn onbekend. Een seizoen of serie zonder uitgezonden afleveringen is nooit voltooid.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Wanneer het onderwerp voor het laatst door iemand is afgespeeld",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Namen van de gebruikers die het onderwerp hebben bekeken",
  "settings.refLifecycleFactsWatchedByUsers":
    "Elke gebruiker die het onderwerp heeft bekeken, met de laatste weergave en hoe vaak hij of zij het heeft afgespeeld",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Of minstens één van de aanvragers van het onderwerp het heeft afgespeeld",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Of alle aanvragers van het onderwerp het hebben afgespeeld",
  "settings.refLifecycleFactsRequestLeaseState":
    "Samengevoegde status van de aanvraagleases van het onderwerp: none, dormant, active of expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Wanneer de laatste lopende lease op het onderwerp afloopt",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Hoeveel aanvraagleases het onderwerp nog vasthouden",
  "mediaFile.allInfo": "Info",
  "mediaFile.noAnalysis":
    "Er is nog geen eigen analyse vastgelegd voor dit bestand.",
  "mediaInfo.sectionFile": "Bestand",
  "mediaInfo.sectionVideo": "Video",
  "mediaInfo.sectionAudio": "Audiosporen",
  "mediaInfo.sectionSubtitles": "Ondertitelsporen",
  "mediaInfo.sectionCaptions": "Ondertitelingsdiensten",
  "mediaInfo.sectionRelease": "Release",
  "mediaInfo.sectionChapters": "Hoofdstukken",
  "mediaInfo.sectionAttachments": "Bijlagen",
  "mediaInfo.path": "Pad",
  "mediaInfo.size": "Grootte",
  "mediaInfo.container": "Container",
  "mediaInfo.duration": "Duur",
  "mediaInfo.chapterCount": "Hoofdstukken",
  "mediaInfo.scanStatus": "Scanstatus",
  "mediaInfo.role": "Rol",
  "mediaInfo.added": "Toegevoegd",
  "mediaInfo.originalPath": "Oorspronkelijk pad",
  "mediaInfo.releaseHash": "Releasehash",
  "mediaInfo.resolution": "Resolutie",
  "mediaInfo.videoCodec": "Codec",
  "mediaInfo.profile": "Profiel",
  "mediaInfo.bitDepth": "Bitdiepte",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Framerate",
  "mediaInfo.videoBitrate": "Videobitrate",
  "mediaInfo.pixelFormat": "Pixelformaat",
  "mediaInfo.fieldOrder": "Veldvolgorde",
  "mediaInfo.aspectRatio": "Beeldverhouding",
  "mediaInfo.rotation": "Rotatie",
  "mediaInfo.color": "Kleurprimaries / overdracht / matrix",
  "mediaInfo.contentLight": "Lichtniveau van content MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Luminantie van masteringdisplay",
  "mediaInfo.dolbyVision": "Dolby Vision-profiel",
  "mediaInfo.sceneName": "Scènenaam",
  "mediaInfo.releaseGroup": "Releasegroep",
  "mediaInfo.sourceType": "Bron",
  "mediaInfo.parsedResolution": "Geparste resolutie",
  "mediaInfo.parsedVideoCodec": "Geparste videocodec",
  "mediaInfo.parsedAudioCodec": "Geparste audiocodec",
  "mediaInfo.edition": "Editie",
  "mediaInfo.indexer": "Indexer",
  "mediaInfo.grabbedTitle": "Opgehaalde release",
  "mediaInfo.grabbedAt": "Opgehaald op",
  "mediaInfo.acquisitionScore": "Acquisitiescore",
  "mediaInfo.sectionReleaseListing": "Releaselisting",
  "mediaInfo.listingPublishedAt": "Gepubliceerd",
  "mediaInfo.listingAgeAtGrab": "Leeftijd bij ophalen",
  "mediaInfo.listingAgeDay": "{{count}} dag",
  "mediaInfo.listingAgeDays": "{{count}} dagen",
  "mediaInfo.listingThumbsUp": "Stemmen omhoog",
  "mediaInfo.listingThumbsDown": "Stemmen omlaag",
  "mediaInfo.listingPasswordProtected": "Met wachtwoord beveiligd",
  "mediaInfo.listingIndexerLanguages": "Indexertalen",
  "mediaInfo.listingCapturedAt": "Vastgelegd op",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Taal",
  "mediaInfo.colCodec": "Codec",
  "mediaInfo.colProfile": "Profiel",
  "mediaInfo.colChannels": "Kanalen",
  "mediaInfo.colBitrate": "Bitrate",
  "mediaInfo.colSampleRate": "Samplefrequentie",
  "mediaInfo.colSampleDepth": "Bitdiepte van samples",
  "mediaInfo.colRoles": "Rollen",
  "mediaInfo.colName": "Naam",
  "mediaInfo.inferredLanguageFootnote":
    "Afgeleid van de tracknaam omdat de track geen taalveld heeft.",
  "mediaInfo.colForced": "Geforceerd",
  "mediaInfo.colDefault": "Standaard",
  "mediaInfo.colStart": "Begin",
  "mediaInfo.colEnd": "Einde",
  "mediaInfo.colTitle": "Titel",
  "mediaInfo.colType": "Type",
  "mediaInfo.colSize": "Grootte",
  "mediaInfo.roleDefault": "Standaard",
  "mediaInfo.roleForced": "Geforceerd",
  "mediaInfo.roleOriginal": "Origineel",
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
  "lists.catalog.followed": "Gevolgd",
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
  "lists.syncState.waiting": "Wacht op synchronisatie",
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
  "lists.reason.mediaTypeNotIncluded":
    "Deze lijst is niet ingesteld om dit soort titel te behouden.",
  "lists.reason.noRoute":
    "Er is geen bibliotheek gekozen voor dit soort titel.",
  "lists.reason.duplicateTarget":
    "Een ander item op deze lijst is dezelfde titel.",
  "lists.reason.specials": "Specials uit deze lijst worden niet behouden.",
  "lists.reason.filler": "Weggelaten door de filler-instelling.",
  "lists.reason.recap": "Weggelaten door de recap-instelling.",
  "lists.reason.rating": "De beoordeling ligt onder het minimum.",
  "lists.reason.missingRating":
    "Er is geen beoordeling om met het minimum te vergelijken.",
  "lists.reason.genre": "Het heeft een genre of thema dat deze lijst weglaat.",
  "lists.reason.missingGenre":
    "De genres zijn nog niet bekend, dus het genrefilter kan het niet doorlaten.",
  "lists.reason.adult":
    "Het is een titel voor volwassenen, en die laat deze lijst weg.",
  "lists.reason.missingAdult":
    "Nog niet bekend of het een titel voor volwassenen is, dus het filter voor volwassenen kan het niet doorlaten.",
  "lists.reason.releaseYear": "Het releasejaar valt buiten het bereik.",
  "lists.reason.missingReleaseYear": "Het releasejaar is niet bekend.",
  "lists.reason.format": "Het formaat is er niet een dat deze lijst behoudt.",
  "lists.reason.language":
    "De oorspronkelijke taal is er niet een die deze lijst behoudt.",
  "lists.reason.missingLanguage": "De oorspronkelijke taal is niet bekend.",
  "lists.reason.streamingService": "Het staat op een van je streamingdiensten.",
  "lists.reason.unreleased": "Het is nog niet uitgebracht.",
  "lists.reason.missingReleaseDate": "De releasedatum is niet bekend.",
  "lists.reason.directorCredit": "Het is geen regiecredit.",
  "lists.reason.sequelWithoutBase":
    "Het is een vervolg op een titel die niet in de bibliotheek staat.",
  "lists.reason.ambiguousSeriesMovie":
    "Het kan meer dan één film van een serie zijn, dus het is niet gematcht.",
  "lists.reason.notPermitted":
    "De eigenaar van de lijst mag het niet toevoegen of aanvragen.",
  "lists.reason.refused": "Toevoegen werd geweigerd.",
  "lists.reason.notFound":
    "Het kon niet worden gevonden toen het werd toegevoegd.",
  "lists.reason.actionFailed":
    "Toevoegen is mislukt. De volgende synchronisatie probeert het opnieuw.",
  "lists.reason.requestRejected": "De aanvraag ervoor is afgewezen.",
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
  "lists.filter.ratings": "Beoordelingen",
  "lists.filter.all": "Alle",
  "lists.filter.any": "Minstens één",
  "lists.filter.match": "Moet voldoen aan minimale beoordelingen",
  "lists.filter.canonical": "Uitgesloten genres/thema's",
  "lists.filter.searchCanonical": "Genres en thema's zoeken…",
  "lists.filter.vocabularyError":
    "Canonieke genres en thema's zijn niet beschikbaar.",
  "lists.filter.retry": "Opnieuw proberen",
  "lists.filter.unavailable": "Niet beschikbaar: {{label}}",
  "lists.filter.unresolved": "Moet worden gecorrigeerd: {{label}}",
  "lists.filter.excludeAdult": "Titels voor volwassenen uitsluiten",
  "lists.filter.excludeAdultHelp":
    "Laat titels weg die als voor volwassenen zijn gemarkeerd. Een titel waarvan de details nog niet bekend zijn, wordt weggelaten tot ze bekend zijn.",
  "title.tagsCreateSelect": "“{{label}}” maken en selecteren",
  "title.tagsSearch": "Een tag zoeken of maken…",
  "lists.filter.ratingScale": "Bron van beoordeling",
  "lists.filter.ratingPlaceholder": "Alle",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Jaar van uitgave",
  "lists.filter.yearFrom": "Van",
  "lists.filter.yearTo": "Tot",
  "lists.filter.excludeGenres": "Genres overslaan",
  "lists.filter.excludeGenresPlaceholder": "horror, documentaire",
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
  "lists.detail.olderRuns": "Oudere synchronisaties tonen",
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
  "lists.refusal.alreadyFollowed": "Deze lijst wordt al gevolgd.",
  "lists.refusal.sourceRequired":
    "Kies een provider en een lijst, of plak een link.",
  "lists.refusal.linkNotRecognized":
    "Die link is geen lijst die Scryer kan volgen.",
  "lists.refusal.providerNotInstalled":
    "Die lijstprovider is niet geïnstalleerd.",
  "lists.refusal.providerUnavailable":
    "Die lijstprovider is nu niet beschikbaar.",
  "lists.refusal.sourceNotOffered": "Die provider biedt deze lijst niet aan.",
  "lists.refusal.chartUnavailable": "Die ranglijst is niet meer beschikbaar.",
  "lists.refusal.memberAccountOnly":
    "Voor die lijst is het eigen account van een lid nodig; hij kan niet voor iedereen worden gevolgd.",
  "lists.refusal.modeNotAllowed":
    "Die actie is niet beschikbaar voor dit soort lijst.",
  "lists.refusal.kindsRequired": "Kies minstens één soort titel.",
  "lists.refusal.routeLibraryRequired":
    "Kies voor elk soort titel een bibliotheek.",
  "lists.refusal.routeLibraryNotFound":
    "Een gekozen bibliotheek bestaat niet meer.",
  "lists.exclusions.addHeading": "Een titel uitsluiten",
  "lists.exclusions.titleLabel": "Titel",
  "lists.exclusions.titlePlaceholder": "Zoek een titel",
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
  "lists.exclusions.bulkDeleteNoIds":
    "{{count}} van de verwijderde titels hebben geen externe id's om van lijsten uit te sluiten.",
  "lists.exclusions.bulkDeleteFailed":
    "Het uitsluiten van {{count}} van de verwijderde titels van lijsten is mislukt. Voeg die uitsluitingen toe op de pagina Lijsten.",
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
  "settings.refLifecycleFactsListsEnabledIds":
    "Id's van de ingeschakelde lijsten, openbaar of persoonlijk, die het onderwerp nog bevatten",
  "settings.refLifecycleFactsListsPublicCount":
    "Hoeveel openbare lijsten het onderwerp nog bevatten",
  "settings.refLifecycleFactsListsPersonalCount":
    "Hoeveel persoonlijke lijsten het onderwerp nog bevatten",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Wanneer een lijst die het onderwerp nog bevat, het voor het eerst vermeldde",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Wanneer een lijst die het onderwerp nog bevat, het voor het laatst vermeldde",
  "settings.refLifecycleFactsListsDaysOnList":
    "Hele dagen sinds een lijst die het onderwerp nog bevat, het voor het eerst vermeldde",
  "settings.refLifecycleFactsListsBestRank":
    "De beste (laagste) positie die een lijst die het onderwerp nog bevat, het geeft",
  "settings.refLifecycleFactsListsOnLeave":
    "Wat de ingeschakelde lijsten met het onderwerp doen wanneer ze het laten vallen",
  "settings.refLifecycleFactsListsLeftHandled":
    "Of bij elk vertrek van een lijst de bijbehorende actie is toegepast",
  "settings.refLifecycleFactsListsMembershipStates":
    "Statussen van het onderwerp op de lijsten die het nog bevatten",
  "settings.refLifecycleFactsRequestOrigin":
    "Waar de aanvraag vandaan kwam die de titel heeft gemaakt",
  "settings.refLifecycleFactsRequestListName":
    "De openbare lijst die de titel heeft aangevraagd",
  "settings.refLifecycleObsStatus":
    "known, absent of unknown. absent betekent dat de bron antwoordde en er geen waarde is; unknown betekent dat Scryer het niet kon achterhalen. Test dit voordat je value leest — een onbekend feit wordt nooit omgezet naar false, 0 of een lege string.",
  "settings.refLifecycleSectionObservations":
    "— Dezelfde feiten als volledige enveloppen, voor regels die absent van unknown moeten onderscheiden of de reden moeten lezen. Door een feit hier te lezen, valt dat feit buiten het automatische aanhouden: je neemt zelf de verantwoordelijkheid voor het driewaardige antwoord.",
  "settings.refLifecycleSectionObsFiles":
    "— Eén item per bestand in input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Wanneer de waarde is waargenomen, als de bron een tijdstip heeft vastgelegd",
  "settings.refLifecycleObsReason":
    "Vaste machinecode die uitlegt waarom het feit onbekend is, of waarom een afwezig feit geen waarde heeft",
  "settings.refLifecycleFactsMonitoredValue":
    "True wanneer het onderwerp wordt gemonitord",
  "settings.refLifecycleFactsTagsValue":
    "Namen van door gebruikers gedefinieerde tags in kleine letters uit het tagregister van de beheerder; nooit gereserveerde scryer:-instellingsitems",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Id van het toegewezen kwaliteitsprofiel",
  "settings.refLifecycleFactsAddedAtValue":
    "RFC3339-tijdstempel waarop het onderwerp is toegevoegd",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Id van de gebruiker die het onderwerp heeft toegevoegd; de reden is title_added_by_system als niemand dat deed",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Gebruikersnaam van die gebruiker; unknown met reden user_not_found als het account niet meer bestaat",
  "settings.refLifecycleFactsRequestedValue":
    "True wanneer minstens één media-aanvraag het onderwerp heeft gemaakt; anders een bevestigde false",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Id's van aanvragers, ontdubbeld; een lege lijst als het onderwerp niet is aangevraagd",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Gebruikersnamen van aanvragers; unknown met reden user_not_found als een van die accounts niet meer bestaat",
  "settings.refLifecycleFactsRequestedAtValue":
    "RFC 3339-tijd van de oudste aanvraag die de titel heeft gemaakt; absent met reden title_not_requested als geen aanvraag de titel heeft gemaakt",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "RFC3339-tijdstempel van de eerste import",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Altijd unknown met reden not_yet_collected: Scryer legt upgrades nog niet vast, dus een regel die dit leest, wordt aangehouden",
  "settings.refLifecycleFactsHasFileValue":
    "True wanneer er minstens één bestand op schijf staat",
  "settings.refLifecycleFactsFileCountValue": "Aantal bestanden op schijf",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Gecombineerde grootte van die bestanden in bytes",
  "settings.refLifecycleFactsFilesValue":
    "Eén item per bestand; zie input.observations.files.value[] hieronder",
  "settings.refLifecycleFactsEpisodeCountValue":
    "Aantal afleveringen binnen het bereik",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Aantal van die afleveringen met een bestand",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Aantal van die afleveringen dat wordt gemonitord",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Aantal van die afleveringen dat door het filler- of recapbeleid niet wordt gemonitord; altijd 0 voor een titel die geen anime is",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "Rang 1 is de nieuwste in aanmerking komende gedownloade, uitgezonden aflevering die geen special is. Bij gelijke uitzenddatums gelden seizoens- en afleveringsnummers, daarna vaste id's.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "Rang 1 is het seizoen met de nieuwste in aanmerking komende gedownloade, uitgezonden aflevering die geen special is. Beschermde bestanden nemen nog steeds een rang in.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Altijd unknown met reden not_yet_collected: de downloadstatus wordt nog niet gelezen, dus een regel die dit leest, wordt aangehouden",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Id's van iedereen die het heeft afgespeeld, gesorteerd en ontdubbeld; een lege lijst betekent dat niemand dat heeft gedaan. Voor een seizoen of serie telt iemand pas mee na het bekijken van elke uitgezonden aflevering daarin, inclusief ontbrekende bestanden. Toekomstige afleveringen zijn uitgesloten; ontbrekende afleveringsgeschiedenis of onbepaalde uitzenddatums zijn onbekend. Kijkfeiten zijn onbekend wanneer er geen mediaserver is verbonden (no_media_server_connection), wanneer een verbinding nooit foutloos heeft gesynchroniseerd (signal_sync_never_succeeded), wanneer de laatste foutloze synchronisatie meer dan 48 uur oud is (signals_stale), wanneer niemand een geverifieerd gekoppeld mediaserveraccount heeft (no_linked_participants), wanneer gekoppelde accounts bestaan maar nog door geen synchronisatie zijn gelezen (participants_not_yet_swept), en wanneer een weergave niet aan een Scryer-gebruiker kan worden toegeschreven (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Gebruikersnamen van watched_by_user_ids, in dezelfde volgorde; unknown wanneer die id's dat zijn, en unknown met reden user_not_found als een van die accounts niet meer bestaat",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Eén item per gebruiker in watched_by_user_ids, in dezelfde volgorde, samengevoegd over elke waargenomen mediaserver; unknown wanneer watched_by_usernames dat is",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "RFC3339-tijdstempel van de meest recente weergave; absent met reden never_watched als niemand het heeft afgespeeld, en unknown met reden play_time_missing als een weergave geen vastgelegd tijdstip heeft",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "True wanneer minstens één aanvrager het heeft afgespeeld; bekend false voor een seizoen of serie zonder uitgezonden afleveringen; absent met reden title_not_requested als niemand het onderwerp heeft aangevraagd, en unknown met reden requester_not_linked als een aanvrager geen gekoppeld mediaserveraccount heeft, of requester_not_yet_swept als het gekoppelde account van een aanvrager nog niet door een synchronisatie is gelezen",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "True wanneer elke aanvrager het heeft afgespeeld; bekend false voor een seizoen of serie zonder uitgezonden afleveringen; absent met reden title_not_requested als niemand het onderwerp heeft aangevraagd, en unknown met reden requester_not_linked als een aanvrager geen gekoppeld mediaserveraccount heeft, of requester_not_yet_swept als het gekoppelde account van een aanvrager nog niet door een synchronisatie is gelezen",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none wanneer er nooit een aanvraaglease voor het onderwerp is geschreven, dormant wanneer een lease op de eerste import wacht, active zolang een lease loopt, en expired zodra elke lease is afgelopen. Een lease die is vrijgegeven of omgezet, wordt ingetrokken in plaats van opgebruikt, dus die maakt de status niet expired. Het aflopen wordt gemeten ten opzichte van het evaluatietijdstip, dus een lease telt als expired op het moment dat het venster sluit.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "RFC3339-tijdstempel van het laatste aflooptijdstip van de lopende leases; absent met reden no_live_lease als niets het onderwerp vasthoudt",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Aantal leases dat het onderwerp nog vasthoudt, slapende inbegrepen",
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
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Lijst-id's, gesorteerd; nooit een lijstnaam",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Aantal openbare lijsten, ingeschakeld of gepauzeerd",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Aantal persoonlijke lijsten, ingeschakeld of gepauzeerd",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339-tijdstempel; absent met reden not_on_a_list als geen lijst het onderwerp bevat",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339-tijdstempel; absent met reden not_on_a_list als geen lijst het onderwerp bevat",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Hele dagen tot het evaluatietijdstip; absent met reden not_on_a_list als geen lijst het onderwerp bevat",
  "settings.refLifecycleFactsListsBestRankValue":
    "Positienummer; absent met reden no_list_rank als geen lijst met het onderwerp het een positie geeft",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Gesorteerde waarden uit keep, log, unmonitor en tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "True zodra elk vertrek is afgehandeld; absent met reden no_list_left als geen lijst het onderwerp heeft laten vallen",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Gesorteerde statussen zoals in_library, added, requested of held",
  "settings.refLifecycleFactsRequestOriginValue":
    "Een van manual, public_list of personal_list; absent met reden title_not_requested als geen aanvraag de titel heeft gemaakt",
  "settings.refLifecycleFactsRequestListNameValue":
    "Naam van die openbare lijst; absent met reden no_public_request_list voor handmatige aanvragen en aanvragen via persoonlijke lijsten, omdat een persoonlijke lijst nooit bij naam wordt genoemd",
  "settings.refLifecycleSectionFiles":
    "— Eén item per bestand in input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Grootte van het bestand in bytes",
  "settings.refLifecycleFileQuality":
    "Gedetecteerde kwaliteit van het bestand (bijvoorbeeld 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Videocodec van het bestand (bijvoorbeeld H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "True wanneer de mediametadata 3D-video aangeven. False betekent niet gedetecteerd, inclusief bestanden die nog niet zijn geanalyseerd.",
  "settings.refLifecycleFileVideoWidth": "Videobreedte in pixels",
  "settings.refLifecycleFileVideoHeight": "Videohoogte in pixels",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Speelduur in minuten, zoals de metadataprovider die opgaf",
  "settings.refLifecycleFactsOriginalLanguage":
    "Oorspronkelijke taal van de titel",
  "settings.refLifecycleFactsSeriesStatus":
    "Status van een serie zoals de metadataprovider die opgaf, zoals continuing of ended",
  "settings.refLifecycleFactsFirstAired":
    "Datum waarop de serie voor het eerst werd uitgezonden (YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Zender die de serie uitzendt",
  "settings.refLifecycleFactsStudio": "Studio die de titel heeft gemaakt",
  "settings.refLifecycleFactsCountry": "Land van herkomst",
  "settings.refLifecycleFactsPopularity":
    "Populariteitsscore van de metadataprovider",
  "settings.refLifecycleFactsReleaseDate":
    "Releasedatum van een film (YYYY-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Hele dagen sinds het onderwerp is toegevoegd",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Hoogste videostream onder de bestanden van het onderwerp, in pixels",
  "settings.refLifecycleFactsSeasonCount":
    "Aantal seizoenen van de serie, specials niet meegerekend",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Aantal reguliere afleveringen van de serie dat is uitgezonden",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Aantal reguliere afleveringen van de serie dat nog niet is uitgezonden",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Aantal uitgezonden, gemonitorde afleveringen van de serie zonder bestand",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Uitgezonden afleveringen met een bestand, als percentage van de uitgezonden afleveringen",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Nummer van het nieuwste seizoen van de serie",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Uitzenddatum van de meest recent uitgezonden aflevering van de serie (YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Uitzenddatum van de volgende geplande aflevering van de serie (YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres":
    "Genrenamen uit de opgeslagen metadata van de titel",
  "settings.refLifecycleFactsRating":
    "De opgeslagen beoordelingssamenvatting van de titel",
  "settings.refLifecycleFactsRatings":
    "Elke externe beoordeling achter de beoordelingssamenvatting",
  "settings.refLifecycleFactsPlayCountTotal":
    "Weergaven van het onderwerp door elk account op elke ingeschakelde mediaserver, opgeteld; noemt niemand bij naam",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Gebruikers op wier watchlist de titel staat",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Gebruikersnamen van de gebruikers op wier watchlist de titel staat",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Of de titel op de watchlist van een gebruiker staat",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Of de titel op de watchlist van een van de aanvragers van de titel staat",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Wanneer Scryer de titel voor het eerst op een watchlist zag",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Providers op wier watchlists de titel nu staat",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Gebruikers die het onderwerp in Jellyfin of Emby als favoriet hebben gemarkeerd",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Gebruikersnamen van de gebruikers die het onderwerp in Jellyfin of Emby als favoriet hebben gemarkeerd",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Of een gebruiker het onderwerp in Jellyfin of Emby als favoriet heeft gemarkeerd",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Of een van de aanvragers van de titel het onderwerp in Jellyfin of Emby als favoriet heeft gemarkeerd",
  "settings.refLifecycleFactsSeasonProgress":
    "Eén item per seizoen binnen het bereik met hoe ver de kijkers zijn gekomen, specials niet meegerekend",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Seizoen van de verste aflevering die een van de aanvragers van de titel heeft afgespeeld of nu afspeelt",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Nummer van de verste aflevering die een van de aanvragers van de titel heeft afgespeeld of nu afspeelt, binnen het seizoen",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Aandeel van de uitgezonden afleveringen van dat verste seizoen dat de aanvrager heeft afgespeeld, van 0 tot 100; onbekend als het seizoen een aflevering heeft waarvan niet te zeggen is of die is uitgezonden",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Seizoen van de aflevering die een aanvrager het meest recent heeft afgespeeld of nu afspeelt",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Nummer van de aflevering die een aanvrager het meest recent heeft afgespeeld of nu afspeelt, binnen het seizoen",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Eén item per gekoppelde gebruiker die een aflevering binnen het bereik heeft afgespeeld, met hoe ver die is gekomen",
  "settings.refLifecycleFileAudioCodec":
    "Audiocodec van de hoofdaudiostream van het bestand",
  "settings.refLifecycleFileAudioChannels": "Aantal audiokanalen",
  "settings.refLifecycleFileAudioBitrateKbps": "Audiobitrate in kbps",
  "settings.refLifecycleFileVideoBitrateKbps": "Videobitrate in kbps",
  "settings.refLifecycleFileVideoBitDepth": "Bitdiepte van de video",
  "settings.refLifecycleFileVideoHdrFormat":
    "HDR-formaat van de video, zoals HDR10 of Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— Eén item per externe beoordeling in input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— Eén item per externe beoordeling in input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— Eén item per kijker in input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— Eén item per kijker in input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID van de Scryer-gebruiker.",
  "settings.refLifecycleWatcherUsername":
    "Gebruikersnaam van de Scryer-gebruiker",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Wanneer de gebruiker het onderwerp voor het laatst heeft afgespeeld; null als een van de weergaven geen tijdstip heeft",
  "settings.refLifecycleWatcherPlayCount":
    "Hoe vaak de gebruiker het onderwerp heeft afgespeeld, opgeteld over mediaservers",
  "settings.refLifecycleSectionSeasonProgress":
    "— Eén item per seizoen in input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— Eén item per seizoen in input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— Eén item per kijker in input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— Eén item per kijker in input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "Het seizoensnummer",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Uitgezonden afleveringen van het seizoen; null als een van de afleveringen een uitzending heeft die niet te bepalen is",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "Het hoogste aantal uitgezonden afleveringen van het seizoen dat één aanvrager heeft afgespeeld; null als niemand de titel heeft aangevraagd of het aantal uitgezonden afleveringen null is",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "De hoogste aflevering van het seizoen die één aanvrager heeft afgespeeld of nu afspeelt, ongeacht de uitzenddatum; null als geen aanvrager dat heeft gedaan",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Uitgezonden afleveringen van het seizoen die een gekoppelde gebruiker heeft afgespeeld; null als het aantal uitgezonden afleveringen null is",
  "settings.refLifecycleWatchProgressUserId": "ID van de Scryer-gebruiker.",
  "settings.refLifecycleWatchProgressUsername":
    "Gebruikersnaam van de Scryer-gebruiker",
  "settings.refLifecycleWatchProgressIsRequester":
    "Of de gebruiker de titel heeft aangevraagd",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Afleveringen binnen het bereik die de gebruiker heeft afgespeeld, uitgezonden of niet",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Seizoen van de verste aflevering die de gebruiker heeft afgespeeld of nu afspeelt",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Nummer van de verste aflevering die de gebruiker heeft afgespeeld of nu afspeelt, binnen het seizoen",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Seizoen van de meest recente weergave van de gebruiker, inclusief een aflevering die nu wordt afgespeeld; null als een van de weergaven geen tijdstip heeft",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Afleveringsnummer van de meest recente weergave van de gebruiker, inclusief een aflevering die nu wordt afgespeeld; null als een van de weergaven geen tijdstip heeft",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Wanneer de gebruiker voor het laatst een aflevering binnen het bereik heeft afgespeeld, of voor het laatst werd gezien terwijl die er een afspeelde; null als een van de weergaven geen tijdstip heeft",
  "settings.refLifecycleRatingSource": "Bron van de beoordeling",
  "settings.refLifecycleRatingValue":
    "De beoordeling op de eigen schaal van de bron, als de bron er een geeft",
  "settings.refLifecycleRatingNormalized":
    "De beoordeling op de gemeenschappelijke schaal van Scryer, vergelijkbaar tussen bronnen",
  "settings.refLifecycleRatingVotes":
    "Aantal stemmen achter de beoordeling, als de bron dat geeft",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Speelduur in minuten; absent als de metadataprovider geen waarde gaf",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Oorspronkelijke taal; absent als de metadataprovider geen waarde gaf",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Status van de serie zoals de provider die gaf; absent voor een film, of als de provider geen waarde gaf",
  "settings.refLifecycleFactsFirstAiredValue":
    "Eerste uitzenddatum (YYYY-MM-DD), een datum en geen tijdstempel; absent voor een film, of als de provider geen waarde gaf",
  "settings.refLifecycleFactsNetworkValue":
    "Naam van de zender; absent als de provider geen waarde gaf",
  "settings.refLifecycleFactsStudioValue":
    "Naam van de studio; absent als de provider geen waarde gaf",
  "settings.refLifecycleFactsCountryValue":
    "Land van herkomst; absent als de provider geen waarde gaf",
  "settings.refLifecycleFactsPopularityValue":
    "Populariteitsscore; absent als de provider geen waarde gaf",
  "settings.refLifecycleFactsReleaseDateValue":
    "Releasedatum (YYYY-MM-DD): de vroegste releasedatum die Scryer voor de film kent, van welk soort en uit welke markt ook. Absent voor een serie, of als de opgehaalde releasedatums er geen bevatten; unknown met reden not_yet_collected zolang de film geen datum heeft en de releasedatums nog niet zijn opgehaald",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Hele dagen sinds het onderwerp is toegevoegd, geteld ten opzichte van de evaluatieklok",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Hoogte in pixels van de hoogste videostream onder de bestanden; absent als geen enkel bestand er een meldt. Unknown met reden not_yet_collected tot elk bestand van de titel een voltooide scan heeft, ook een bestand waarvan de scan mislukte of moet worden beoordeeld",
  "settings.refLifecycleFactsSeasonCountValue":
    "Seizoenen in de volledige afleveringslijst van de serie, specials niet meegerekend, ongeacht het onderwerp; absent voor films, unknown met reden episode_store_unreadable als de afleveringsopslag niet kon worden gelezen, en met reden episode_list_empty als de serie nog geen reguliere aflevering heeft opgeslagen",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Reguliere afleveringen met een uitzenddatum op of vóór de evaluatiedag; een aflevering zonder uitzenddatum telt als niet uitgezonden. Absent voor films, unknown met reden episode_store_unreadable als de afleveringsopslag niet kon worden gelezen, en met reden episode_list_empty als de serie nog geen reguliere aflevering heeft opgeslagen",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Reguliere afleveringen zonder uitzenddatum of met een uitzenddatum na de evaluatiedag; absent voor films, unknown met reden episode_store_unreadable als de afleveringsopslag niet kon worden gelezen, en met reden episode_list_empty als de serie nog geen reguliere aflevering heeft opgeslagen",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Reguliere afleveringen die zijn uitgezonden, worden gemonitord en geen bestand hebben; absent voor films, unknown met reden episode_store_unreadable als de afleveringsopslag niet kon worden gelezen, en met reden episode_list_empty als de serie nog geen reguliere aflevering heeft opgeslagen",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Percentage uitgezonden afleveringen met een bestand; absent met reden no_aired_episode als er niets is uitgezonden, unknown met reden episode_store_unreadable als de afleveringsopslag niet kon worden gelezen, en met reden episode_list_empty als de serie nog geen reguliere aflevering heeft opgeslagen",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Hoogste reguliere seizoensnummer; absent voor films of een serie zonder seizoenen, unknown met reden episode_store_unreadable als de afleveringsopslag niet kon worden gelezen, en met reden episode_list_empty als de serie nog geen reguliere aflevering heeft opgeslagen",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Uitzenddatum (YYYY-MM-DD) van de meest recent uitgezonden reguliere aflevering; absent met reden no_aired_episode als er niets is uitgezonden, unknown met reden episode_store_unreadable als de afleveringsopslag niet kon worden gelezen, en met reden episode_list_empty als de serie nog geen reguliere aflevering heeft opgeslagen",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Vroegste uitzenddatum (YYYY-MM-DD) na de evaluatiedag; absent met reden no_scheduled_episode als er geen is gepland, unknown met reden episode_store_unreadable als de afleveringsopslag niet kon worden gelezen, en met reden episode_list_empty als de serie nog geen reguliere aflevering heeft opgeslagen",
  "settings.refLifecycleFactsGenresValue":
    "Genrenamen; unknown met reden metadata_unreadable als de opgeslagen metadata niet konden worden gelezen",
  "settings.refLifecycleFactsRatingValue":
    "Beoordelingssamenvatting; absent als geen enkele bron de titel heeft beoordeeld, unknown met reden metadata_unreadable als de beoordelingsopslag niet kon worden gelezen",
  "settings.refLifecycleFactsRatingsValue":
    "Eén item per externe beoordeling; unknown met reden metadata_unreadable als de beoordelingsopslag niet kon worden gelezen",
  "settings.refLifecycleFactsAgeRating":
    "Minimumleeftijd uit de opgeslagen leeftijdsclassificaties van de titel",
  "settings.refLifecycleFactsCertifications":
    "Elke classificatie in de opgeslagen leeftijdsclassificaties van de titel; zie input.facts.certifications[] hieronder",
  "settings.refLifecycleFactsCertificationLabel":
    "Amerikaans classificatielabel (bijvoorbeeld G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Dat label als getal, laagste eerst, zodat regels kunnen vergelijken in plaats van labels op te sommen",
  "settings.refLifecycleFactsAwardCount":
    "Hoeveel prijzen de titel heeft gewonnen, volgens de opgeslagen metadata",
  "settings.refLifecycleFactsAwards":
    "Elke prijs die de titel heeft gewonnen; zie input.facts.awards[] hieronder",
  "settings.refLifecycleFactsAgeRatingValue":
    "Minimumleeftijd volgens de opgeslagen leeftijdsclassificaties, de Amerikaanse eerst; absent met reden no_age_rating als geen enkele er een geeft, unknown met reden metadata_not_stored tot de metadata van de titel zijn opgeslagen sinds Scryer die begon te bewaren, of opnieuw na een rematch, en met reden metadata_unreadable als de opslag niet kon worden gelezen",
  "settings.refLifecycleFactsCertificationsValue":
    "Eén item per classificatie; absent met reden no_certifications als er geen zijn, unknown met reden metadata_not_stored tot de metadata van de titel zijn opgeslagen sinds Scryer die begon te bewaren, of opnieuw na een rematch, en met reden metadata_unreadable als de opslag niet kon worden gelezen",
  "settings.refLifecycleFactsCertificationLabelValue":
    "Het Amerikaanse classificatielabel; absent met reden no_us_certification als er geen is, unknown met reden metadata_not_stored tot de metadata van de titel zijn opgeslagen sinds Scryer die begon te bewaren, of opnieuw na een rematch, en met reden metadata_unreadable als de opslag niet kon worden gelezen",
  "settings.refLifecycleFactsCertificationRankValue":
    "Dat label als getal, laagste eerst; absent met reden no_us_certification als er geen Amerikaans label is en unrankable_certification als Scryer het niet rangschikt, unknown met reden metadata_not_stored tot de metadata van de titel zijn opgeslagen sinds Scryer die begon te bewaren, of opnieuw na een rematch, en met reden metadata_unreadable als de opslag niet kon worden gelezen",
  "settings.refLifecycleFactsAwardCountValue":
    "Aantal gewonnen prijzen; een bekende nul als er geen zijn gewonnen, unknown met reden metadata_not_stored tot de metadata van de titel zijn opgeslagen sinds Scryer die begon te bewaren, of opnieuw na een rematch, en met reden metadata_unreadable als de opslag niet kon worden gelezen",
  "settings.refLifecycleFactsAwardsValue":
    "Eén item per gewonnen prijs; een bekende lege lijst als er geen zijn gewonnen, unknown met reden metadata_not_stored tot de metadata van de titel zijn opgeslagen sinds Scryer die begon te bewaren, of opnieuw na een rematch, en met reden metadata_unreadable als de opslag niet kon worden gelezen",
  "settings.refLifecycleSectionCertifications":
    "— Eén item per classificatie in input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— Eén item per classificatie in input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— Eén item per gewonnen prijs in input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— Eén item per gewonnen prijs in input.observations.awards.value",
  "settings.refLifecycleCertCountry":
    "Land waarin de classificatie is toegekend",
  "settings.refLifecycleCertValue":
    "De classificatie zelf (bijvoorbeeld PG-13)",
  "settings.refLifecycleCertSource": "Waar de classificatie vandaan komt",
  "settings.refLifecycleAwardName": "Naam van de prijs",
  "settings.refLifecycleAwardId":
    "Wikidata-id van de prijs (bijvoorbeeld Q102427)",
  "settings.refLifecycleAwardYear":
    "Jaar waarin de prijs is gewonnen, indien bekend",
  "settings.refLifecycleAwardRecipient":
    "Wie hem heeft gewonnen: de titel zelf, of de persoon die hem voor de titel heeft gewonnen",
  "settings.refLifecycleAwardRecipientId": "Wikidata-id van de ontvanger",
  "settings.refLifecycleAwardGivenTo":
    "work als de titel hem heeft gewonnen, person als een persoon hem voor de titel heeft gewonnen",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Weergaven door elk account op elke ingeschakelde mediaserver, al dan niet gekoppeld aan een Scryer-gebruiker, opgeteld. Unknown met reden audience_not_read tot elk account recent is gelezen, en met de gebruikelijke redenen voor kijkfeiten wanneer kijkfeiten onbekend zijn.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "Id's van de gebruikers op wier watchlist de titel staat. Een watchlist is een eigen ingeschakelde, aangemelde watchlist van Plex, Trakt, TMDb of MDBList, een plan-to-watch-lijst van Simkl of MyAnimeList, of een planninglijst van AniList. Unknown met reden watchlist_not_synced zolang een watchlist nog nooit is gesynchroniseerd, de laatste keer mislukte, is uitgeschakeld, is ingesteld om niet te synchroniseren of zijn account kwijt is, en met reden watchlist_stale zolang een watchlist niet recent is gesynchroniseerd.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Gebruikersnamen van de gebruikers op wier watchlist de titel staat; unknown met reden user_not_found als een van hen niet meer bestaat, en met reden watchlist_not_synced of watchlist_stale zolang een watchlist niet recent is gesynchroniseerd",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "True als de titel op de watchlist van een gebruiker staat; unknown met reden watchlist_not_synced of watchlist_stale zolang een watchlist niet recent is gesynchroniseerd",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "True als de titel op de watchlist van een aanvrager staat; absent met reden title_not_requested als niemand de titel heeft aangevraagd, unknown met reden watchlist_not_synced of watchlist_stale zolang een watchlist niet recent is gesynchroniseerd",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "RFC3339-tijdstempel van het moment waarop Scryer de titel voor het eerst op een watchlist zag; absent met reden not_on_a_watchlist als geen watchlist de titel bevat, unknown met reden watchlist_not_synced of watchlist_stale zolang een watchlist niet recent is gesynchroniseerd",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Providers op wier watchlists de titel nu staat; unknown met reden watchlist_not_synced of watchlist_stale zolang een watchlist niet recent is gesynchroniseerd",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "Id's van de gebruikers die het onderwerp op een ingeschakelde Jellyfin- of Emby-server als favoriet hebben gemarkeerd. Een titel telt elke favoriet ervan mee; een serie- of seizoensfavoriet telt mee voor elk seizoen en elke aflevering van de serie; een afleveringsfavoriet telt mee voor die aflevering, het seizoen en de serie. Scryer kan Plex-favorieten niet lezen: unknown met reden favorites_unsupported als elke ingeschakelde server Plex is, en met reden favorite_member_unobservable zolang een gekoppelde gebruiker alleen via Plex zichtbaar is. Unknown met reden favorites_member_not_read zolang de favorieten van een gekoppelde gebruiker niet recent volledig zijn gelezen, en met reden favorites_unreadable als de opgeslagen favorieten niet konden worden gelezen. Na een upgrade blijven de favorietenfeiten onbekend tot de eerste ronde de favorieten heeft gelezen.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Gebruikersnamen van de gebruikers die het onderwerp als favoriet hebben gemarkeerd, geteld zoals bij favorited_by_user_ids; unknown met reden user_not_found als een van hen niet meer bestaat, en om dezelfde redenen als favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "True als een favoriet die uit Jellyfin of Emby is gelezen het onderwerp dekt, geteld zoals bij favorited_by_user_ids, ongeacht of het account aan een Scryer-gebruiker is gekoppeld. False zodra van elk account op elke ingeschakelde Jellyfin- en Emby-server de favorieten recent volledig zijn gelezen en geen enkele het onderwerp dekt. Unknown met reden audience_favorites_not_read zolang een account op zo'n server niet recent volledig is gelezen, met reden audience_favorites_unsupported zolang er een Plex-server is ingeschakeld, omdat Plex-accounts favorieten kunnen hebben die Scryer niet kan lezen, en met reden favorites_unsupported, favorite_member_unobservable of favorites_unreadable zoals bij favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "True als een aanvrager het onderwerp als favoriet heeft gemarkeerd, geteld zoals bij favorited_by_user_ids; absent met reden title_not_requested als niemand het heeft aangevraagd, unknown met reden requester_not_linked als een aanvrager geen gekoppeld mediaserveraccount heeft, met reden favorites_member_not_read als de favorieten van een aanvrager niet recent volledig zijn gelezen, en met reden favorites_unsupported, favorite_member_unobservable of favorites_unreadable zoals bij favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Eén item per seizoen binnen het bereik, op seizoensnummer. Een afgespeelde aflevering telt mee voor hoe ver een kijker is gekomen, wat de uitzenddatum ook zegt; een seizoen met een aflevering waarvan niet te bepalen is of die is uitgezonden, heeft null als aantal uitgezonden en bekeken afleveringen. De cijfers voor aanvragers zijn die van de beste afzonderlijke aanvrager, en null als niemand de titel heeft aangevraagd. Unknown met reden requester_not_linked of requester_not_yet_swept als een aanvrager niet kan worden waargenomen. Unknown zolang kijksignalen onvolledig of verouderd zijn, of zolang een afgespeeld item geen gekoppelde gebruiker heeft; absent met reden not_a_series voor een film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "Het hoogste seizoen en de hoogste aflevering die een aanvrager heeft afgespeeld of nu afspeelt; het opnieuw bekijken van een eerdere aflevering verlaagt dit nooit. Absent met reden title_not_requested als niemand de titel heeft aangevraagd, en met reden never_watched als geen aanvrager een aflevering binnen het bereik heeft afgespeeld of afspeelt; unknown met reden requester_not_linked of requester_not_yet_swept als een aanvrager niet kan worden waargenomen. Unknown zolang kijksignalen onvolledig of verouderd zijn, of zolang een afgespeeld item geen gekoppelde gebruiker heeft; absent met reden not_a_series voor een film.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "Het afleveringsnummer van de verste aflevering van requester_furthest_season_number, binnen het seizoen. Absent met reden title_not_requested als niemand de titel heeft aangevraagd, en met reden never_watched als geen aanvrager een aflevering binnen het bereik heeft afgespeeld of afspeelt; unknown met reden requester_not_linked of requester_not_yet_swept als een aanvrager niet kan worden waargenomen. Unknown zolang kijksignalen onvolledig of verouderd zijn, of zolang een afgespeeld item geen gekoppelde gebruiker heeft; absent met reden not_a_series voor een film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "De uitgezonden afleveringen van het verste seizoen die de aanvrager daar heeft afgespeeld, als percentage van de uitgezonden afleveringen van het seizoen. Een aflevering die nu wordt afgespeeld, verschuift het verste seizoen, maar telt pas als afgespeeld zodra een ronde de weergave heeft vastgelegd. Unknown met reden episode_air_date_unresolved als dat seizoen een aflevering heeft waarvan niet te bepalen is of die is uitgezonden. Absent met reden title_not_requested als niemand de titel heeft aangevraagd, en met reden never_watched als geen aanvrager een aflevering binnen het bereik heeft afgespeeld of afspeelt; unknown met reden requester_not_linked of requester_not_yet_swept als een aanvrager niet kan worden waargenomen. Unknown zolang kijksignalen onvolledig of verouderd zijn, of zolang een afgespeeld item geen gekoppelde gebruiker heeft; absent met reden not_a_series voor een film.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "Het seizoen van de meest recente weergave van een aanvrager, inclusief een aflevering die nu wordt afgespeeld. Unknown met reden episode_play_time_missing als een van de weergaven geen tijdstip heeft. Absent met reden title_not_requested als niemand de titel heeft aangevraagd, en met reden never_watched als geen aanvrager een aflevering binnen het bereik heeft afgespeeld of afspeelt; unknown met reden requester_not_linked of requester_not_yet_swept als een aanvrager niet kan worden waargenomen. Unknown zolang kijksignalen onvolledig of verouderd zijn, of zolang een afgespeeld item geen gekoppelde gebruiker heeft; absent met reden not_a_series voor een film.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "Het afleveringsnummer van de meest recente weergave van een aanvrager, inclusief een aflevering die nu wordt afgespeeld, binnen het seizoen. Unknown met reden episode_play_time_missing als een van de weergaven geen tijdstip heeft. Absent met reden title_not_requested als niemand de titel heeft aangevraagd, en met reden never_watched als geen aanvrager een aflevering binnen het bereik heeft afgespeeld of afspeelt; unknown met reden requester_not_linked of requester_not_yet_swept als een aanvrager niet kan worden waargenomen. Unknown zolang kijksignalen onvolledig of verouderd zijn, of zolang een afgespeeld item geen gekoppelde gebruiker heeft; absent met reden not_a_series voor een film.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Eén item per gekoppelde gebruiker die een aflevering binnen het bereik heeft afgespeeld, op gebruikers-id. Unknown met reden user_not_found als een van hen niet meer bestaat. Unknown zolang kijksignalen onvolledig of verouderd zijn, of zolang een afgespeeld item geen gekoppelde gebruiker heeft; absent met reden not_a_series voor een film.",
  "settings.refLifecycleFileAudioLanguages": "Audiotalen in het bestand",
  "settings.refLifecycleFileSubtitleLanguages":
    "Ondertiteltalen in het bestand",
  "settings.refLifecycleFileAddedAt":
    "RFC3339-tijdstempel waarop het bestand is toegevoegd",
  "settings.refLifecycleFactsSeriesMovies":
    "Films die in de tijdlijn van deze serie zijn gekoppeld, elk met hun eigen tags. Alleen aanwezig voor series: de sleutel ontbreekt helemaal voor een filmonderwerp, en is bekend-leeg voor een serie zonder gekoppelde films. add_tags en remove_tags schrijven deze nooit; ze werken op de titel van het onderwerp.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Eén item per gekoppelde film; zie input.observations.series_movies.value[] hieronder",
  "settings.refLifecycleSectionSeriesMovies":
    "— Eén item per gekoppelde film in input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— Eén item per gekoppelde film in input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId":
    "Id van de koppeling tussen serie en film",
  "settings.refLifecycleSeriesMovieName": "Titel van de gekoppelde film",
  "settings.refLifecycleSeriesMovieYear":
    "Releasejaar van de gekoppelde film, indien bekend",
  "settings.refLifecycleSeriesMovieMonitored":
    "Of acquisitie voor deze gekoppelde film is ingeschakeld",
  "settings.refLifecycleSeriesMovieHasFile":
    "Of deze gekoppelde film een bestand op schijf heeft",
  "settings.refLifecycleSeriesMovieTags":
    "Door gebruikers gedefinieerde tags op deze gekoppelde film, uit hetzelfde register als titeltags. Een seriefilm heeft zijn eigen tags; hij neemt die van de serie niet over.",
  "settings.ruleBuilderModeLabel": "Editor",
  "settings.ruleBuilderModeSimple": "Eenvoudig",
  "settings.ruleBuilderUnavailable":
    "De bron van deze regel is met de hand bewerkt of kwam niet uit de eenvoudige builder, dus hij kan alleen als Rego worden bewerkt.",
  "settings.ruleBuilderEditAsRego": "Bewerken als Rego",
  "settings.ruleBuilderEditAsRegoTitle": "Deze regel bewerken als Rego?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Zodra je de code bewerkt, blijft het een geavanceerde regel en kan hij niet meer in Eenvoudig worden geopend, ook niet nadat je hem hebt opgeslagen.",
  "settings.ruleBuilderIncomplete":
    "Sommige keuzes zijn niet afgemaakt. Los de gemarkeerde items in de builder op en sla dan op.",
  "settings.ruleBuilderConditions": "Voorwaarden",
  "settings.ruleBuilderJoinAll": "Alle voorwaarden komen overeen",
  "settings.ruleBuilderJoinAny": "Een van de voorwaarden komt overeen",
  "settings.ruleBuilderAddCondition": "Voorwaarde toevoegen",
  "settings.ruleBuilderActionSubject": "Werkt op",
  "settings.ruleBuilderAction": "Actie",
  "settings.ruleBuilderActionPlaceholder": "Kies een actie",
  "settings.ruleBuilderActionConditions": "Alleen als",
  "settings.ruleBuilderActionConditionsHelp":
    "Deze actie wordt alleen uitgevoerd als ook deze overeenkomen, naast de voorwaarden van de regel. Andere acties worden niet beïnvloed.",
  "settings.ruleBuilderAddActionCondition":
    "Voorwaarde alleen voor deze actie toevoegen",
  "settings.ruleBuilderAddAction": "Actie toevoegen",
  "settings.ruleBuilderProblemActionRequired": "Kies een actie.",
  "settings.ruleBuilderFact": "Feit",
  "settings.ruleBuilderFactPlaceholder": "Kies een feit",
  "settings.ruleBuilderOperator": "Vergelijking",
  "settings.ruleBuilderValue": "Waarde",
  "settings.ruleBuilderDays": "Dagen",
  "settings.lifecycleBuilderActionsHelp":
    "Acties worden uitgevoerd in de getoonde volgorde. Acties die niet kunnen worden gecombineerd, worden uitgeschakeld zodra een conflicterende actie is gekozen.",
  "settings.ruleBuilderOutputConflict":
    "Kan niet worden gecombineerd met {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Kies een kwaliteitsprofiel",
  "settings.ruleBuilderUserPlaceholder": "Kies een gebruiker",
  "settings.ruleBuilderListPlaceholder": "Kies een lijst",
  "settings.lifecycleBuilderLibraryPlaceholder": "Kies een bibliotheek",
  "settings.lifecycleBuilderRootPlaceholder": "Kies een hoofdmap",
  "settings.ruleBuilderTagsPlaceholder": "Kies tags",
  "settings.ruleBuilderNoTags": "Er zijn nog geen tags gemaakt.",
  "settings.ruleBuilderOpIsTrue": "is waar",
  "settings.ruleBuilderOpIsFalse": "is onwaar",
  "settings.ruleBuilderOpEquals": "is gelijk aan",
  "settings.ruleBuilderOpNotEquals": "is niet gelijk aan",
  "settings.ruleBuilderOpGreaterThan": "is groter dan",
  "settings.ruleBuilderOpGreaterOrEqual": "is minstens",
  "settings.ruleBuilderOpLessThan": "is kleiner dan",
  "settings.ruleBuilderOpLessOrEqual": "is hoogstens",
  "settings.ruleBuilderOpContains": "bevat",
  "settings.ruleBuilderOpNotContains": "bevat niet",
  "settings.ruleBuilderOpIsEmpty": "is leeg",
  "settings.ruleBuilderOpIsNotEmpty": "is niet leeg",
  "settings.ruleBuilderOpMoreThanDaysAgo": "is meer dan N dagen geleden",
  "settings.ruleBuilderOpLessThanDaysAgo": "is minder dan N dagen geleden",
  "settings.ruleBuilderOpHasValue": "heeft een waarde",
  "settings.ruleBuilderOpHasNoValue": "heeft geen waarde",
  "settings.ruleBuilderProblemNoConditions":
    "Voeg minstens één voorwaarde toe.",
  "settings.ruleBuilderOpIsOneOf": "is een van",
  "settings.ruleBuilderOpIsNotOneOf": "is geen van",
  "settings.ruleBuilderOpContainsAny": "bevat een van",
  "settings.ruleBuilderOpContainsNone": "bevat geen van",
  "settings.ruleBuilderValues": "Waarden",
  "settings.ruleBuilderValuesPerLine": "Eén waarde per regel",
  "settings.ruleBuilderProblemNoOutputs": "Kies minstens één uitkomst.",
  "settings.ruleBuilderProblemFactRequired": "Kies een feit.",
  "settings.ruleBuilderProblemFactUnknown":
    "Dit feit is niet beschikbaar voor deze regel.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Kies een vergelijking voor dit feit.",
  "settings.ruleBuilderProblemValueRequired": "Voer een waarde in.",
  "settings.ruleBuilderProblemValueNotNumber": "Voer een getal in.",
  "settings.ruleBuilderProblemValueNotDays":
    "Voer een geheel aantal dagen in, tot 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Deze waarde bevat tekens die een regel niet kan bevatten.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Elk item mag maar één keer voorkomen.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Deze optie is niet beschikbaar voor deze regel.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Deze optie kan niet worden gecombineerd met een andere gekozen optie.",
  "settings.ruleBuilderProblemOutputRequired": "Kies een van: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Voer een geheel getal in.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Dit getal valt buiten het toegestane bereik.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Kies een van de aangeboden waarden.",
  "settings.ruleBuilderProblemValueInvalid":
    "Deze waarde bevat tekens die hier niet zijn toegestaan.",
  "settings.ruleBuilderProblemValueTooLong": "Deze waarde is te lang.",
  "settings.ruleBuilderProblemValueTooMany": "Deze lijst heeft te veel items.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Deze regel noemt een optie die deze versie niet kent.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Deze optie vereist ook {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Niet meer aangeboden: {{values}}. De regel behoudt het tot je iets anders kiest.",
  "settings.ruleBuilderSchemaLoading":
    "De eenvoudige editor wordt geladen. De Rego-editor werkt intussen.",
  "settings.ruleBuilderSchemaFailed":
    "De eenvoudige editor kon niet worden geladen. Bewerk de regel als Rego, of open de pagina opnieuw om het nog eens te proberen.",
  "settings.scoringBuilderOutputs": "Score",
  "settings.scoringBuilderOutputsHelp":
    "Kies er één: punten aan de score van de release toevoegen, of de release blokkeren. De code benoemt het score-item in beslissingstraces.",
  "settings.scoringBuilderAdjustScore": "Score aanpassen",
  "settings.scoringBuilderBlock": "Release blokkeren",
  "settings.scoringBuilderCode": "Code",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Punten",
  "settings.requestBuilderOutputs": "Beslissing en wijzigingen",
  "settings.requestBuilderOutputsHelp":
    "Kies maximaal één stem: goedkeuren, afwijzen of aanhouden voor beoordeling. Een regel kan ook wijzigen wat een goedkeuring vastlegt, tags toevoegen of een melding sturen, met of zonder stem. Redencodes kunnen bij elk hiervan horen.",
  "settings.requestBuilderMonitorPlaceholder": "Kies monitoring",
  "settings.requestBuilderLanguagesPlaceholder": "Kies talen",
  "settings.requestDeclaredActionsTitle": "Wat deze regel kan doen",
  "settings.requestDeclaredActionsNone": "Niets gedeclareerd",
  "settings.requestRuleWarningsTitle": "Waarschuwingen",
  "settings.requestRuleWarningLocation": "Regel {{line}}, kolom {{column}}:",
  "settings.requestBuilderOriginManual": "Handmatig aangevraagd",
  "settings.requestBuilderOriginPublicList": "Uit een openbare lijst",
  "settings.requestBuilderOriginPersonalList": "Uit een persoonlijke lijst",
  "settings.lifecycleDeclaredActionsNone": "Geen acties",
  "settings.lifecycleDecidedActionsNone": "Geen acties",
  "settings.lifecycleRuleWarningsTitle": "Waarschuwingen",
  "settings.lifecycleRuleWarningLocation": "Regel {{line}}, kolom {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Acties zonder waarde zijn booleans: definieer ze met if, en de actie geldt wanneer de body klopt. Voor de titel: unmonitor, monitor, search, fetch_subtitles, delete_files en delete_title. Voor één seizoen van een serie: monitor_season, unmonitor_season, delete_season_files en fetch_season_subtitles. Voor één aflevering: monitor_episode, unmonitor_episode, delete_episode_files en fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Acties met een waarde wijzen een literal toe met :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season en notify_episode nemen een string; add_tags en remove_tags nemen een lijst met strings. Een else-keten mag tussen literals kiezen; een berekende waarde wordt afgewezen.",
  "settings.refLifecycleOutputHelpers":
    "Elke andere regelnaam is een eigen hulpregel. Die heeft alleen effect wanneer een actie, unknown of reasons hem gebruikt.",
  "settings.refLifecycleActionsTitle": "Acties",
  "settings.refLifecycleActionsOrder":
    "Scryer past de acties van een onderwerp in deze volgorde toe, ongeacht de volgorde in de bron: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) geeft het aantal hele dagen tussen een RFC3339-tijdstempel en het evaluatietijdstip, dus days_since(input.facts.added_at) > 180 betekent meer dan 180 dagen geleden toegevoegd.",
  "settings.refLifecycleActionsNotify":
    "notify verstuurt zijn bericht één keer, nadat de andere acties van de regel daadwerkelijk iets hebben gewijzigd, of direct wanneer notify de enige actie van de regel is. Er wordt niets verstuurd als elke actie al was doorgevoerd. Voorbeelden en proefruns versturen het nooit.",
  "settings.refLifecycleActionsConflicts":
    "Tegenstrijdige acties worden aangehouden met een reden in plaats van dat een van beide wordt toegepast. Dat geldt voor één onderwerp, zoals monitor met unmonitor of dezelfde tag die zowel wordt toegevoegd als verwijderd, en ook voor een titel tegenover zijn seizoenen of afleveringen en een seizoen tegenover zijn afleveringen, zoals een serie monitoren terwijl de bestanden van een van de seizoenen worden verwijderd.",
  "settings.refLifecycleTagActionsTitle": "Tagacties",
  "settings.refLifecycleTagActionsNote":
    "add_tags en remove_tags schrijven gebruikerstags op de gematchte titel. Elk label moet bestaan in het tagregister dat een beheerder in Instellingen bijhoudt, en labels worden in kleine letters opgeslagen — een regel die een later verwijderde tag noemt, wordt aangehouden met tag_not_defined in plaats van die te schrijven.",
  "settings.refLifecycleTagOscillationNote":
    "Twee regels die voor hetzelfde label op dezelfde titel de tegengestelde wijziging schrijven, houden beide kandidaten aan met tag_patch_conflict in plaats van de laatst uitgevoerde te laten winnen. Een regel die een label toevoegt en een andere die het in een latere run verwijdert, wordt zo niet opgemerkt: dat is een schrijffout die de tag eindeloos heen en weer laat springen, dus beperk de twee zodat ze niet allebei kunnen overeenkomen.",
  "settings.lifecycleTemplateGallery": "Startsjablonen",
  "settings.lifecycleTemplateApply": "Sjabloon gebruiken",
  "settings.lifecycleTemplateFacetMovie": "Films",
  "settings.lifecycleTemplateFacetShow": "Series",
  "settings.lifecycleTemplateGraceBadge": "{{count}} dagen wachttijd",
  "settings.lifecycleTemplateNoGraceBadge": "Geen wachttijd",
  "settings.lifecycleTemplateNeedsProfileBadge": "Geef een doelprofiel op",
  "settings.lifecycleTemplateDeadWantedTitle": "Dode gezochte items",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Titels die je nog monitort maar waarvoor nooit een bestand is binnengekomen. Feiten zijn eenvoudige waarden, dus een titel waarvan Scryer de monitoring- of bestandsstatus niet kan zien, wordt aangehouden in plaats van gematcht. Na een wachttijd van 30 dagen wordt het monitoren van het bereik gestopt en blijft alles wat al op schijf staat ongemoeid.",
  "settings.lifecycleTemplateLibraryAgingTitle":
    "Veroudering van de bibliotheek",
  "settings.lifecycleTemplateLibraryAgingDescription":
    'Let op: dit sjabloon verwijdert de titel en de bestanden ervan. Alles met een bestand veroudert en verdwijnt, tenzij het de tag "keep" heeft. Eerst loopt een wachttijd van 180 dagen, en de instantieschakelaars en de eigen inschakeling van deze regel moeten het eens zijn voordat er iets wordt verwijderd.',
  "settings.lifecycleTemplateAddedLongAgoTitle":
    "Meer dan 180 dagen geleden toegevoegd",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Matcht titels die meer dan 180 dagen geleden zijn toegevoegd. Het monitoren van het bereik wordt gestopt en de bestanden blijven. Een titel zonder vastgelegde toevoegdatum matcht niet.",
  "settings.lifecycleTemplateOversizedTitle": "Te grote releases",
  "settings.lifecycleTemplateOversizedDescription":
    'Titels waarvan de bestanden samen meer dan 40 GB zijn. Zet de titel over naar een benoemd kwaliteitsprofiel en zoekt opnieuw. Vervang de plaatshouder "Compact 1080p" door een van je profielen voordat je opslaat.',
  "settings.lifecycleTemplateFourKPurgeTitle": "4K opruimen",
  "settings.lifecycleTemplateFourKPurgeDescription":
    'Elke titel met een 2160p-bestand. Na een wachttijd van 7 dagen gaat hij over naar een benoemd kwaliteitsprofiel en wordt opnieuw gezocht. Vervang de plaatshouder "Compact 1080p" in de bron door een van je profielen voordat je opslaat.',
  "settings.lifecycleTemplateRequestedExpiryTitle":
    "Verlopen van aangevraagde media",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    'Let op: dit sjabloon verwijdert de titel en de bestanden ervan. Titels die via een aanvraag zijn binnengekomen, verlopen na 120 dagen, tenzij ze de tag "keep" hebben.',
  "settings.lifecycleTemplateDepartedRequesterTitle": "Vertrokken aanvrager",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    'Let op: dit sjabloon verwijdert de titel en de bestanden ervan. Het matcht titels die door één benoemde gebruiker zijn aangevraagd — wijzig de plaatshouder "departed-user" in de bedoelde gebruikersnaam voordat je opslaat, anders matcht het niets.',
  "settings.lifecycleTemplateSystemAddedTitle":
    "Opruimen van door het systeem toegevoegde titels",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Titels die een scan heeft ontdekt in plaats van dat iemand ze toevoegde, en die een bestand hebben. Na 60 dagen wordt het monitoren van het bereik gestopt en blijven de bestanden waar ze zijn.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Bekeken door iedereen die erom vroeg",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Let op: dit sjabloon verwijdert de titel en de bestanden ervan. Het matcht aangevraagde films die al hun aanvragers inmiddels hebben afgespeeld, na een wachttijd van 30 dagen. Alleen films: Scryer legt weergaven per film en per aflevering vast, nooit per serie, dus een serie wordt aangehouden in plaats van gematcht. Het wordt ook aangehouden wanneer een aanvrager geen gekoppeld mediaserveraccount heeft, of de laatste signaalsynchronisatie meer dan 48 uur oud is — een gedeeltelijk kijkbeeld is geen bewijs om op te verwijderen.",
  "settings.lifecycleTemplateExpiredLeasesTitle": "Verlopen aanvraagleases",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Let op: dit sjabloon verwijdert de titel en de bestanden ervan. Het matcht titels waarvan alle aanvraagleases zijn afgelopen, na een wachttijd van 7 dagen. Een lease die nog niet is begonnen — de titel is nog niet geïmporteerd — blijft ongemoeid, net als een titel die nooit een lease had.",
  "settings.lifecycleTemplateNoProfileTitle": "Geen kwaliteitsprofiel",
  "settings.lifecycleTemplateNoProfileDescription":
    "Titels zonder toegewezen kwaliteitsprofiel. Voegt de tag needs-review toe zodat iemand een profiel kan kiezen; verder verandert er niets.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Nieuwste 3 gedownloade afleveringen behouden",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Let op: dit sjabloon op afleveringsniveau stopt met monitoren en verwijdert gedownloade afleveringen die op uitzenddatum ouder zijn dan de nieuwste drie. Specials, toekomstige afleveringen, ontbrekende bestanden en onbepaalde datums krijgen geen rang en matchen dus niet. Beschermde afleveringen nemen nog steeds plaatsen in bij de nieuwste drie.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Nieuwste 2 gedownloade seizoenen behouden",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Let op: dit sjabloon op seizoensniveau stopt met monitoren en verwijdert bestanden van seizoenen die ouder zijn dan de nieuwste twee, op basis van de nieuwste in aanmerking komende gedownloade aflevering van elk seizoen. Specials, toekomstige afleveringen, ontbrekende bestanden en onbepaalde datums krijgen geen rang; beschermde seizoenen nemen nog steeds plaatsen in.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Van elke lijst verdwenen",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Titels die elke lijst, openbaar of persoonlijk, heeft laten vallen, zodra elk vertrek is afgehandeld en het laatste meer dan 30 dagen geleden is. Het monitoren van het bereik wordt gestopt en de bestanden blijven waar ze zijn.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Door een lijst toegevoegd en nooit bekeken",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Voegt de tag needs-review toe aan titels die een lijst meer dan 90 dagen geleden heeft toegevoegd en die niemand heeft afgespeeld. Wordt aangehouden zolang het kijkbeeld onvolledig is. Er wordt niets verwijderd.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Volgend seizoen zodra een aanvrager 80% verder is",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Monitort een seizoen zodra een aanvrager 80% van de uitgezonden afleveringen van het vorige seizoen heeft bereikt, zoals aflevering 8 van 10, waarmee er ook naar wordt gezocht. Dit gebeurt binnen ongeveer 15 minuten nadat de aanvrager die aflevering begint. Vraag alleen het eerste seizoen aan, en elk volgend seizoen volgt naarmate er wordt gekeken. Een seizoen dat de aanvrager al heeft uitgekeken, blijft ongemoeid. Wordt aangehouden zolang het kijkbeeld onvolledig is. Er wordt niets verwijderd.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Voor series die zijn toegevoegd met het monitortype Pilotaflevering. Zodra een kijker de pilot start, wordt de rest van seizoen 1 gemonitord, en elk later seizoen wordt gemonitord zodra een kijker twee afleveringen van het einde van het voorgaande seizoen is. Een seizoen monitoren zoekt er ook naar. Dit gebeurt binnen ongeveer 15 minuten nadat die aflevering start. Een seizoen dat iemand al heeft uitgekeken, blijft ongemoeid. Wordt aangehouden zolang het kijkbeeld onvolledig is. Er wordt niets verwijderd.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "Voor series die zijn toegevoegd met het monitortype Eerste seizoen. Elk later seizoen wordt gemonitord zodra een kijker twee afleveringen van het einde van het voorgaande seizoen is, waarmee er ook naar wordt gezocht. Dit gebeurt binnen ongeveer 15 minuten nadat die aflevering start. Een seizoen dat al volledig wordt gemonitord, of dat iemand al heeft uitgekeken, blijft ongemoeid. Wordt aangehouden zolang het kijkbeeld onvolledig is. Er wordt niets verwijderd.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Voor series die zijn toegevoegd met het monitortype Eerste aflevering van elk seizoen. Zodra een kijker de eerste aflevering van een seizoen start, wordt de rest van dat seizoen gemonitord, waarmee er ook naar wordt gezocht. Dit gebeurt binnen ongeveer 15 minuten nadat die aflevering start. Een seizoen dat iemand al heeft uitgekeken, blijft ongemoeid. Wordt aangehouden zolang het kijkbeeld onvolledig is. Er wordt niets verwijderd.",
  "settings.requestRules": "Aanvraagregels",
  "settings.noRequestRulesFound": "Nog geen aanvraagregels.",
  "settings.requestRulesDefault":
    "Zonder ingeschakelde regel worden aanvragen van leden met Automatisch goedkeuren goedgekeurd en wacht elke andere aanvraag op beoordeling.",
  "settings.requestRuleEnabledUpdated": "{{name}} bijgewerkt.",
  "settings.requestRuleRequesterFieldsHint":
    "Deze regel leest aanvragervelden en heeft het recht Rechten beheren nodig om op te slaan.",
  "settings.requestRuleLibraries": "Toegepaste bibliotheken",
  "settings.requestRuleLibrariesAll": "Alle bibliotheken",
  "settings.requestRuleLibrariesHelp":
    "Laat leeg om op alle bibliotheken toe te passen.",
  "settings.requestRuleCopy": "Regel kopiëren",
  "settings.requestRuleCreate": "Regel maken",
  "settings.requestRuleUpdate": "Regel bijwerken",
  "settings.requestRuleCreateNew": "Nieuwe aanvraagregel",
  "settings.requestRuleCreated":
    "Aanvraagregel gemaakt. Hij blijft uitgeschakeld tot je hem inschakelt.",
  "settings.requestRuleUpdated": "Aanvraagregel bijgewerkt.",
  "settings.requestRuleDeleted": "Aanvraagregel {{name}} verwijderd.",
  "settings.requestRuleDeleting":
    "Aanvraagregel {{name}} verwijderen? De vastgelegde beslissingen blijven bewaard.",
  "settings.requestRuleValidationRequired":
    "Een aanvraagregel heeft een naam en een matcher nodig.",
  "settings.requestRuleConfirmDiscardTitle":
    "Niet-opgeslagen wijzigingen verwerpen?",
  "settings.requestRuleConfirmDiscardDescription":
    "De matcher in de editor is niet opgeslagen. Als je doorgaat, wordt hij vervangen.",
  "settings.requestPreviewTitle": "Deze regel testen op een aanvraag",
  "settings.requestPreviewSubtitle":
    "Voert één matcher uit op een aanvraag die je beschrijft. Er wordt niets ingediend en niets vastgelegd.",
  "settings.requestPreviewRuleSelect": "Regel",
  "settings.requestPreviewRuleSelectPlaceholder": "Kies een regel",
  "settings.requestPreviewUser": "Aanvrager",
  "settings.requestPreviewUserPlaceholder": "Kies een account",
  "settings.requestPreviewLibrary": "Bibliotheek",
  "settings.requestPreviewLibraryPlaceholder": "Kies een bibliotheek",
  "settings.requestPreviewProfile": "Kwaliteitsprofiel",
  "settings.requestPreviewProfilePlaceholder": "Kies een profiel",
  "settings.requestPreviewMonitor": "Monitoring",
  "settings.requestPreviewLease": "Bewaren voor",
  "settings.requestPreviewLeaseDays": "Dagen",
  "settings.requestPreviewMedia": "Media",
  "settings.requestPreviewMediaPlaceholder": "Zoek een titel",
  "settings.requestPreviewMediaSelected": "{{title}} wordt gebruikt.",
  "settings.requestPreviewRun": "Voorbeeld uitvoeren",
  "settings.requestPreviewRunning": "Bezig…",
  "settings.requestPreviewMetadataPartial": "Metadata onvolledig",
  "settings.requestPreviewShowInput": "Invoer tonen die de matcher zag",
  "settings.requestPreviewHideInput": "Invoer verbergen",
  "settings.requestPreviewInputUnavailable":
    "Het invoerdocument kon niet worden teruggelezen.",
  "settings.requestPreviewUndefinedTags":
    "Definieer deze in Instellingen › Tags voordat ze kunnen worden toegepast.",
  "settings.requestDecisionsTitle": "Recente beslissingen",
  "settings.requestNavRules": "Regels",
  "settings.requestNavTry": "Aanvraag testen",
  "settings.requestNavDecisions": "Beslissingen",
  "settings.requestDecisionsOutcomeFilter": "Uitkomst",
  "settings.requestDecisionsOutcomeAll": "Elke uitkomst",
  "settings.requestDecisionsColTime": "Geëvalueerd",
  "settings.requestDecisionsColOutcome": "Uitkomst",
  "settings.requestDecisionsColVotes": "Stemmen",
  "settings.requestDecisionsColReasons": "Redenen",
  "settings.requestDecisionsEmpty": "Nog geen beslissingen vastgelegd.",
  "settings.requestDecisionsPolicySaid": "De regels zeiden {{outcome}}.",
  "settings.requestDecisionNoVotes": "Geen enkele regel heeft gestemd.",
  "settings.requestDecisionOtherRules": "Andere geëvalueerde regels: {{count}}",
  "settings.requestDecisionHeld": "aangehouden",
  "settings.requestTemplateGallery": "Startregels",
  "settings.requestTemplateGalleryTagNote":
    "Een sjabloon dat een tag uitgeeft, heeft die tag nodig in Instellingen › Tags; niet-gedefinieerde tags vervallen wanneer over een aanvraag wordt beslist.",
  "settings.requestTemplateApply": "In de editor laden",
  "settings.requestTemplatePersonTargetedBadge": "Noemt personen",
  "settings.requestTemplateNamedRequestersTitle":
    "Benoemde aanvragers, gezinsvriendelijke media",
  "settings.requestTemplateNamedRequestersDescription":
    "Keurt aanvragen van drie benoemde personen goed als de classificatie gezinsvriendelijk is, en tagt de meest gezinsvriendelijke daarvan. De namen zijn plaatshouders: vervang ze met de accountkiezer voordat je opslaat.",
  "settings.requestTemplateShortLeaseTitle": "Korte leases van één persoon",
  "settings.requestTemplateShortLeaseDescription":
    "Keurt aanvragen van één benoemde persoon goed als die de media twee weken of korter wil bewaren. Een aanvraag om iets voor altijd te bewaren heeft geen aantal dagen en wordt hier dus niet goedgekeurd.",
  "settings.requestTemplateLowResolutionTitle": "Aanvragen in lage resolutie",
  "settings.requestTemplateLowResolutionDescription":
    "Keurt aanvragen van één benoemde persoon goed als het gekozen kwaliteitsprofiel maximaal 720p of lager is.",
  "settings.requestTemplateDenyAdultTitle": "Content voor volwassenen afwijzen",
  "settings.requestTemplateDenyAdultDescription":
    "Wijst elke aanvraag af voor media die de metadata als voor volwassenen markeren, en legt vast waarom. Noemt niemand, dus geldt voor elke aanvrager.",
  "settings.requestTemplateMonthlyQuotaTitle": "Maandelijks goedkeuringsquotum",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Stuurt een aanvraag ter beoordeling zodra de aanvrager er in de afgelopen dertig dagen vijf goedgekeurd heeft gekregen. Wijst nooit af; vraagt een persoon om te kijken.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Lijstaanvragen aanhouden van leden met het beleid Goedkeuring",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Stuurt een lijstaanvraag ter beoordeling als de eigenaar van de lijst het lijstbeleid Goedkeuring heeft. Handmatige aanvragen blijven ongemoeid.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Aanvragen uit persoonlijke lijsten boven 1080p afwijzen",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Wijst een aanvraag uit de persoonlijke lijst van een lid af als het kwaliteitsprofiel boven 1080p gaat. Openbare lijsten en handmatige aanvragen blijven ongemoeid.",
  "settings.refReqTitle": "Referentie voor aanvraaginvoer",
  "settings.refReqIntro":
    "Een aanvraagregel leest één document dat de aanvraag beschrijft, de persoon die hem deed, de bibliotheek waarop hij is gericht en wat Scryer van de media weet. Feiten zijn eenvoudige waarden. Een feit dat Scryer niet kon waarnemen ontbreekt gewoon, en een regel die een ontbrekend feit leest, houdt de aanvraag aan voor een persoon in plaats van te gokken — die controle hoef je nooit zelf te schrijven.",
  "settings.refReqOutputTitle": "Wat een aanvraagregel definieert",
  "settings.refReqOutputIntro":
    "Een regel moet een stem, een waarde die de goedkeuring vormgeeft, of add_tags definiëren; een regel die geen van deze definieert, wordt bij het opslaan geweigerd. Heads met een waarde nemen eenvoudige literals met :=.",
  "settings.refReqOutputApprove":
    "approve — de aanvraag mag worden toegekend zonder dat een persoon hem ziet.",
  "settings.refReqOutputDeny":
    "deny — de aanvraag wordt geweigerd. Tussen regels wint een afwijzing van elke andere stem; binnen één regel gaat manual boven deny.",
  "settings.refReqOutputManual":
    "manual — de aanvraag gaat naar een persoon, tenzij een andere regel hem afwijst. Een regel die een fout geeft of wordt aangehouden, telt als manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — tags voor de titel, alleen toegepast bij een goedkeuring.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" — goedkeuren met dit kwaliteitsprofiel in plaats van het aangevraagde.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — goedkeuren met deze lease. 0 bewaart de titel voor altijd; anders 1 tot 3650 dagen.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — goedkeuren met deze monitoring: MONITORED of UNMONITORED voor films; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS of NONE voor series en anime.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — goedkeuren met monitoring van alleen deze seizoenen, voor series en anime. Vervangt de aangevraagde monitoring en kan niet worden gecombineerd met set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] en set_preferred_audio_languages := ["jpn", "eng"] — vervangen de aangevraagde lijsten met audiotalen.',
  "settings.refReqOutputNotify": 'notify := "…" — deze melding versturen.',
  "settings.refReqOutputShapingOutcome":
    "Een automatisch goedgekeurde aanvraag krijgt deze waarden. Bij een aanvraag die ter beoordeling wordt aangehouden, ziet de goedkeurder ze als suggesties, en bij een afgewezen aanvraag staan ze alleen in de trace. Als twee regels voor hetzelfde verschillende waarden instellen, wordt de aanvraag ter beoordeling aangehouden.",
  "settings.refReqOutputNoSchedule":
    "Aanvraagregels hebben geen schema: ze worden uitgevoerd bij elke aanvraag en bij de voorafgaande controle van de aanvrager.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — stabiele codes die de aanvrager te zien krijgt.',
  "settings.refReqOutputNoPackage":
    "Schrijf geen package- of import-regel. Scryer genereert beide en haalt ze weer weg wanneer de matcher aan deze editor wordt doorgegeven.",
  "search.keepFor": "Bewaren voor",
  "search.keepForForever": "Altijd",
  "search.keepForDays": "{{count}} dagen",
  "search.keepForCustom": "Een aantal dagen…",
  "search.keepForCustomLabel": "Dagen bewaren",
  "search.keepForHelp":
    "Hoe lang Scryer deze media voor je vasthoudt. Als de tijd om is, kan een levenscyclusregel ze verwijderen; voor altijd bewaren verloopt nooit.",
  "requests.preflightAutoApprove": "Dit wordt automatisch goedgekeurd",
  "requests.preflightManualReview": "Dit heeft goedkeuring nodig",
  "requests.preflightDeny": "Dit zou worden afgewezen: {{reasons}}",
  "requests.preflightTags": "Het krijgt de tags {{tags}}.",
  "requests.shapingTitle": "Een goedkeuring zou worden gewijzigd in",
  "requests.shapingSetBy": "ingesteld door {{rule}}",
  "requests.shapingConflict":
    "{{head}}: regels stellen verschillende waarden in, dus een persoon beslist",
  "requests.shapingSuggested": "Voorgesteld door regel {{rule}}",
  "requests.shapingLeaseDays": "{{count}} dagen",
  "requests.shapingSeasons": "Seizoenen {{seasons}}",
  "requests.fallbackShapingConflict":
    "Regels stellen verschillende waarden in voor hetzelfde, dus een persoon beslist.",
  "requests.fallbackShapingInvalid":
    "Regels zouden goedkeuren, maar een waarde die ze instellen kan niet op deze aanvraag worden toegepast, dus een persoon beslist.",
  "requests.fallbackReportConflict":
    "Meldingsregels zijn het oneens over deze melding, dus een persoon beslist.",
  "settings.refReqSectionReport":
    "— De melding van een slecht bestand waarover een meldingsregel beslist; afwezig bij een media-aanvraag",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality of other",
  "settings.refReqReportRemediation":
    "Waar de melder om vroeg: mark_bad of recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed als het bestand van een bekende ophaalactie kwam, anders unknown",
  "settings.refReqReportHasDetails":
    "Of de melder het probleem heeft beschreven",
  "settings.refReqReportTitleId": "De titel van het gemelde bestand",
  "settings.refReqReportMediaFileId":
    "Het gemelde bestand; paden worden niet getoond",
  "settings.refReqReportAffectedEpisodeIds":
    "Afleveringen in het gemelde bestand",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Koppelingen tussen serie en film die het gemelde bestand bedient",
  "settings.refReqSectionReportFacts":
    "— Wat Scryer weet over de melder en de media",
  "settings.refReqSectionReportObservations": "— Of elk meldingsfeit bekend is",
  "settings.refReqReportFactsReporterRequestedMedia":
    "True als een goedgekeurde aanvraag van de melder de titel heeft gemaakt en de gemelde media dekte",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "De waarde van het feit, indien bekend",
  "settings.requestPreviewReportReview":
    "Als deze voorbeeldmelding wordt ingediend, blijft ze ter beoordeling liggen.",
  "settings.requestPreviewReportReject":
    "Als deze voorbeeldmelding wordt ingediend, wordt ze afgewezen.",
  "settings.requestPreviewReportMarkBad":
    "Als deze voorbeeldmelding wordt ingediend, wordt het bestand als slecht gemarkeerd. Een gevraagde verwijdering en zoekactie wacht nog op een beheerder.",
  "requests.preflightReason": "Reden: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer kon niet alles over deze titel lezen, dus een persoon beslist.",
  "requests.leaseForever": "Voor altijd bewaard",
  "requests.leaseRequested": "{{count}} dagen gevraagd",
  "requests.leaseDormant": "{{count}} dagen vanaf de eerste import",
  "requests.leaseActive": "Bewaard tot {{date}}",
  "requests.leaseExpired": "Lease verlopen",
  "requests.leaseReleased": "Lease vrijgegeven",
  "requests.decisionTitle": "Hoe hierover is beslist",
  "requests.decisionPolicySaid":
    "De regels zeiden {{outcome}}; iets anders heeft over de aanvraag beslist.",
  "requests.decisionVotes": "Stemmen van regels",
  "requests.decisionNothingToShow":
    "Geen enkele regel had iets te zeggen over deze aanvraag.",
  "requests.decisionOutcomeAutoApprove": "Goedgekeurd door regel",
  "requests.decisionOutcomeManualReview": "Ter beoordeling gestuurd",
  "requests.decisionOutcomeDeny": "Afgewezen door regel",
  "requests.denyReason": "Afgewezen omdat: {{reasons}}",
  "requests.policyTagsLabel": "Zou worden getagd",
  "requests.voteApprove": "goedkeuren",
  "requests.voteDeny": "afwijzen",
  "requests.voteManual": "beoordelen",
  "requests.voteAbstain": "geen mening",
  "requests.voteNone": "geen stem",
  "requests.voteFailed": "uitvoeren mislukt",
  "requests.fallbackRuleManual":
    "Een regel vroeg om een persoon die hiernaar kijkt.",
  "requests.fallbackHeld":
    "Een regel kon niet beslissen, omdat iets wat hij leest onbekend was.",
  "requests.fallbackError":
    "Een regel kon niet worden uitgevoerd, dus de aanvraag ging naar een persoon.",
  "requests.fallbackErrorRules":
    "{{rules}} konden niet worden uitgevoerd, dus de aanvraag ging naar een persoon.",
  "requests.fallbackNoRuleMatched":
    "Geen enkele regel kwam overeen met deze aanvraag.",
  "requests.fallbackLibraryPermission":
    "Goedgekeurd door het recht Aanvragen automatisch goedkeuren van de aanvrager.",
  "requests.approvedLease": "Bewaren voor",
  "requests.approvedLeaseKeepForever": "Altijd, zoals gevraagd",
  "requests.approvedLeaseKeepRequested": "{{count}} dagen, zoals gevraagd",
  "requests.approvedAudioLanguages": "Audiotalen",
  "requests.approvedTags": "Tags",
  "requests.approvedTagsHelp":
    "Wordt bij goedkeuring op de titel toegepast. Vooraf ingevuld met wat de regels uitgaven; voeg tags toe of verwijder ze, zolang een beheerder ze in Instellingen > Tags heeft gedefinieerd.",
  "requests.approvedTagsNone": "Er worden geen tags toegepast.",
  "requests.claimsShow": "Bewaring",
  "requests.claimsHide": "Bewaring verbergen",
  "requests.claimsEmpty": "Niets houdt deze titel vast.",
  "requests.claimExpiresAt": "Vastgehouden tot {{date}}",
  "requests.claimDurationDays": "{{count}} dagen, vanaf de eerste import",
  "requests.claimReleasedReason": "Vrijgegeven: {{reason}}",
  "requests.claimStateDormant": "Wacht op import",
  "requests.claimStateActive": "Houdt vast",
  "requests.claimStateExpired": "Verlopen",
  "requests.claimStateReleased": "Vrijgegeven",
  "requests.claimStateConverted": "Vervangen",
  "requests.claimExtend": "Verlengen",
  "requests.claimExtendTitle": "Deze bewaring verlengen",
  "requests.claimExtendUntil": "Vasthouden tot",
  "requests.claimMakePermanent": "Permanent bewaren",
  "requests.claimRelease": "Vrijgeven",
  "requests.claimReleaseTitle": "Deze bewaring vrijgeven",
  "requests.claimReleaseReason": "Reden",
  "requests.claimReleaseReasonPlaceholder":
    "Waarom deze bewaring wordt opgeheven",
  "requests.claimReleaseReasonHelp":
    "Een reden is verplicht; die wordt bij de bewaring vastgelegd.",
  "status.requestApprovedClaimFailed":
    "{{name}} goedgekeurd, maar niets houdt het vast: {{error}}",
  "status.claimExtended": "Bewaring verlengd.",
  "status.claimMadePermanent": "De titel wordt nu permanent vastgehouden.",
  "status.claimReleased": "Bewaring vrijgegeven.",
  "settings.refReqSectionInput": "— De aanvraag waarover wordt beslist",
  "settings.refReqInputSchemaVersion":
    "Versie van de vorm van dit document; verandert alleen als er velden worden toegevoegd",
  "settings.refReqInputEvaluationTime":
    "RFC3339-tijdstempel waarop de aanvraag is geëvalueerd",
  "settings.refReqSectionNow":
    "— De klok op het evaluatietijdstip, voor regels die afhangen van wanneer een aanvraag binnenkomt",
  "settings.refReqNowWeekday":
    "Dag van de week in UTC, in kleine letters en in het Engels (monday … sunday)",
  "settings.refReqNowHourUtc": "Uur van de dag in UTC, 0 tot 23",
  "settings.refReqSectionRequester":
    "— De persoon die de aanvraag deed. Een matcher die een van deze leest, heeft het recht om rechten te beheren nodig om te kunnen opslaan",
  "settings.refReqRequesterUserId": "Id van het aanvragende account",
  "settings.refReqRequesterUsername":
    "Gebruikersnaam van het aanvragende account",
  "settings.refReqRequesterAccountKind":
    "Hoe het account is gemaakt: local, of external_auto_provisioned voor een account dat bij de eerste aanmelding via een identiteitsprovider is gemaakt",
  "settings.refReqRequesterAppPermissions":
    "Rechten voor de hele applicatie die het account heeft",
  "settings.refReqRequesterLibraryPermissions":
    "Rechten die het account heeft op de bibliotheek waaruit wordt aangevraagd",
  "settings.refReqRequesterLinkedProviders":
    "Mediaserver- en identiteitsproviders die het account heeft gekoppeld",
  "settings.refReqRequesterCreatedAt":
    "Wanneer het account is gemaakt; afwezig voor een account dat is gemaakt voordat Scryer dit vastlegde",
  "settings.refReqRequesterLastLoginAt":
    "Wanneer het account voor het laatst is aangemeld; afwezig als Scryer geen aanmelding heeft vastgelegd",
  "settings.refReqRequesterAccountAgeDays":
    "Hele dagen sinds het account is gemaakt; afwezig als het aanmaaktijdstip dat is",
  "settings.refReqSectionLibrary":
    "— De bibliotheek waarop de aanvraag is gericht",
  "settings.refReqLibraryId": "Id van de bibliotheek",
  "settings.refReqLibraryName": "Naam van de bibliotheek",
  "settings.refReqLibraryFacet":
    "Soort media in de bibliotheek (movie, series of anime)",
  "settings.refReqLibraryIsDefault":
    "True als dit de standaardbibliotheek voor dat soort is",
  "settings.refReqSectionRequest": "— Wat er werd gevraagd",
  "settings.refReqRequestOrigin":
    "Waar de aanvraag vandaan kwam: manual, public_list of personal_list",
  "settings.refReqRequestTitle":
    "Titel zoals die luidde op het moment van de aanvraag",
  "settings.refReqRequestYear": "Releasejaar, als de provider er een kende",
  "settings.refReqRequestExternalIds":
    "Provider-id's; zie input.request.external_ids hieronder",
  "settings.refReqRequestQualityProfileId":
    "Id van het kwaliteitsprofiel dat de aanvrager koos",
  "settings.refReqRequestQualityProfileName": "Naam van dat profiel",
  "settings.refReqRequestMonitorType":
    "Monitoring waarom de aanvrager vroeg, in kleine letters zonder spaties, streepjes en underscores (bijvoorbeeld allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Hoeveel seizoenen een geavanceerde monitoringselectie noemde",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Seizoensnummers die een geavanceerde monitoringselectie noemde, laagste eerst; null als er geen selectie is",
  "settings.refReqRequestLeaseForever":
    "True als de aanvrager vroeg om de media voor altijd te bewaren",
  "settings.refReqRequestLeaseDays":
    "Hoeveel dagen de aanvrager het wilde bewaren; null als om altijd werd gevraagd",
  "settings.refReqRequestRequiredAudioLanguages":
    "Audiotalen die de titel volgens de aanvrager moet hebben. null laat het aan de bibliotheek over; een lege lijst vraagt om geen vereiste",
  "settings.refReqRequestPreferredAudioLanguages":
    "Audiotalen die de aanvrager verkiest, op volgorde. null laat het aan de bibliotheek over",
  "settings.refReqRequestList":
    "De lijst die de aanvraag indiende; zie input.request.list hieronder. Afwezig bij een handmatige aanvraag",
  "settings.refReqSectionExternalIds":
    "— Provider-id's in input.request.external_ids",
  "settings.refReqSectionRequestList":
    "— De lijst achter een lijstaanvraag, in input.request.list. Afwezig bij een handmatige aanvraag en als de lijst niet kon worden gelezen",
  "settings.refReqRequestListSubscriptionId": "Id van de lijst",
  "settings.refReqRequestListName":
    "Naam van de lijst; afwezig bij een persoonlijke lijst, die nooit een naam krijgt",
  "settings.refReqRequestListScope": "public of personal",
  "settings.refReqRequestListMode":
    "Wat de lijst met zijn items doet: add, hold, request of discover",
  "settings.refReqRequestListProvider": "De lijstprovider",
  "settings.refReqRequestListOwnerIsRequester":
    "True als de eigenaar van de lijst de aanvrager is",
  "settings.refReqRequestListOwnerListPolicy":
    "Het lijstbeleid van de eigenaar: auto, approval of none; approval als er niets is opgeslagen",
  "settings.refReqRequestListRank":
    "De positie van het item op de lijst; afwezig als de lijst het niet rangschikt",
  "settings.refReqRequestListIsWatchlist":
    "True als de lijst de eigen later-kijken-lijst van de eigenaar op een gekoppeld account is",
  "settings.refReqRequestListSourceType":
    "Het soort lijst bij de provider, in kleine letters (bijvoorbeeld watchlist, plantowatch of list)",
  "settings.refReqExternalIdsTmdb": "TMDB-id, als de provider er een had",
  "settings.refReqExternalIdsImdb": "IMDb-id, als de provider er een had",
  "settings.refReqExternalIdsTvdb": "TVDB-id, als de provider er een had",
  "settings.refReqSectionFacts":
    "— Wat Scryer weet over de media en over de geschiedenis van deze aanvrager. Een feit dat Scryer niet kon waarnemen ontbreekt, en het lezen van een ontbrekend feit houdt de aanvraag aan voor een persoon",
  "settings.refReqFactsAgeRating":
    "Minimumleeftijd die de classificatie inhoudt",
  "settings.refReqFactsCertifications":
    "Elke classificatie in de metadata; zie input.facts.certifications[] hieronder",
  "settings.refReqFactsCertificationLabel":
    "Amerikaans classificatielabel (bijvoorbeeld G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Dat label als getal, laagste eerst, zodat regels kunnen vergelijken in plaats van labels op te sommen",
  "settings.refReqFactsCommonsenseRecommended":
    "Of Common Sense Media de titel aanbeveelt voor zijn leeftijdsgroep",
  "settings.refReqFactsGenres": "Genrenamen van de titel",
  "settings.refReqFactsCanonicalTagKeys":
    "De canonieke tagsleutels van Scryer voor de titel",
  "settings.refReqFactsThemes": "Themanamen van de titel",
  "settings.refReqFactsIsAdult":
    "Of de metadata de titel als voor volwassenen markeren",
  "settings.refReqFactsRating": "Gecombineerde metadatabeoordeling",
  "settings.refReqFactsRatingsBySource":
    "Dezelfde beoordelingen, per bron die ze gaf",
  "settings.refReqFactsTmdbVoteAverage": "Gemiddelde stem op TMDB",
  "settings.refReqFactsTmdbVoteCount":
    "Uit hoeveel stemmen dat gemiddelde bestaat",
  "settings.refReqFactsPopularity": "Populariteitsscore van de provider",
  "settings.refReqFactsRuntimeMinutes": "Speelduur in minuten",
  "settings.refReqFactsOriginalLanguage": "Code van de oorspronkelijke taal",
  "settings.refReqFactsCountry": "Land van herkomst",
  "settings.refReqFactsNetwork": "Zender die het uitzond",
  "settings.refReqFactsStudio": "Studio die het maakte",
  "settings.refReqFactsContentStatus":
    "Contentstatus van de provider (bijvoorbeeld Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Releasedatum, voor films",
  "settings.refReqFactsFirstAired": "Eerste uitzenddatum, voor series",
  "settings.refReqFactsReleaseAgeDays":
    "Hoeveel dagen geleden het is uitgebracht of voor het eerst uitgezonden",
  "settings.refReqFactsAwardCount": "Hoeveel prijzen de metadata vermelden",
  "settings.refReqFactsQualityProfileTiers":
    "Namen van de niveaus in het kwaliteitsprofiel dat de aanvrager koos",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Hoogste verticale resolutie die dat profiel toestaat, in pixels",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Of dat profiel blijft upgraden na een eerste ophaalactie",
  "settings.refReqFactsExistsInLibraryIds":
    "Bibliotheken die deze titel al bevatten",
  "settings.refReqFactsPreviousRequestCount":
    "Hoe vaak iemand eerder om deze titel heeft gevraagd",
  "settings.refReqFactsPreviouslyDenied":
    "Of een van die eerdere aanvragen is afgewezen",
  "settings.refReqFactsPreviouslyApproved":
    "Of een van die eerdere aanvragen is goedgekeurd",
  "settings.refReqFactsPendingRequestCount":
    "Hoeveel aanvragen van deze aanvrager nog wachten",
  "settings.refReqFactsApprovedLast30d":
    "Hoeveel aanvragen van deze aanvrager in de afgelopen dertig dagen zijn goedgekeurd",
  "settings.refReqFactsDeniedLast30d":
    "Hoeveel er in de afgelopen dertig dagen zijn afgewezen",
  "settings.refReqFactsTotalApproved":
    "Hoeveel aanvragen van deze aanvrager ooit zijn goedgekeurd",
  "settings.refReqFactsActiveLeaseCount":
    "Op hoeveel titels deze aanvrager nu een lease heeft",
  "settings.refReqFactsDaysSinceLastRequest":
    "Dagen sinds deze aanvrager voor het laatst iets aanvroeg",
  "settings.refReqFactsLibraryTitleCount":
    "Hoeveel titels de doelbibliotheek bevat",
  "settings.refReqFactsSeasonCount":
    "Hoeveel seizoenen de serie heeft, voor series",
  "settings.refReqFactsEpisodeCount":
    "Hoeveel reguliere afleveringen de serie heeft, voor series",
  "settings.refReqFactsAiredEpisodeCount":
    "Hoeveel van die afleveringen op de evaluatiedag zijn uitgezonden",
  "settings.refReqFactsUnairedEpisodeCount":
    "Hoeveel van die afleveringen nog niet zijn uitgezonden",
  "settings.refReqFactsNextEpisodeAirDate":
    "Wanneer de volgende aflevering wordt uitgezonden",
  "settings.refReqFactsTheatricalReleaseDate": "Bioscooprelease, voor films",
  "settings.refReqFactsDigitalReleaseDate": "Digitale releasedatum, voor films",
  "settings.refReqFactsPhysicalReleaseDate":
    "Fysieke releasedatum (disc), voor films",
  "settings.refReqFactsHomeReleaseAvailable":
    "Of de film digitaal of op disc uit is",
  "settings.refReqFactsDaysUntilRelease":
    "Dagen tot de eerste release van de film",
  "settings.refReqFactsOtherRequesterCount":
    "Hoeveel andere leden om deze titel hebben gevraagd",
  "settings.refReqFactsPendingByOtherRequester":
    "Of de aanvraag van een ander lid voor deze titel nog wacht",
  "settings.refReqFactsOnRequesterWatchlist":
    "Of de titel op de eigen watchlist van de aanvrager staat",
  "settings.refReqFactsRequesterWatchlistDays":
    "Hoe lang de titel al op de watchlist van de aanvrager staat",
  "settings.refReqFactsListExcluded": "Of een lijstuitsluiting deze titel dekt",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Hoeveel titels de aanvragen van deze aanvrager aan de doelbibliotheek hebben toegevoegd",
  "settings.refReqFactsStorageRootId":
    "De hoofdmap waarin de titel zou worden opgeslagen",
  "settings.refReqFactsStorageAvailableBytes":
    "Vrije ruimte op die hoofdmap, in bytes",
  "settings.refReqFactsStorageTotalBytes":
    "Totale grootte van het bestandssysteem van die hoofdmap, in bytes",
  "settings.refReqFactsStorageAvailablePercent":
    "Vrije ruimte op die hoofdmap, als percentage",
  "settings.refReqSectionCertifications":
    "— Eén item per classificatie in input.facts.certifications",
  "settings.refReqCertCountry": "Land waarin de classificatie is toegekend",
  "settings.refReqCertValue": "De classificatie zelf (bijvoorbeeld PG-13)",
  "settings.refReqCertSource": "Waar de classificatie vandaan komt",
  "settings.refReqSectionObservations":
    "— Dezelfde feiten als volledige enveloppen, voor regels die afwezig van onbekend moeten onderscheiden of de reden willen lezen. Door een feit hier te lezen, valt dat feit buiten het automatisch aanhouden: je neemt zelf de verantwoordelijkheid voor het driewaardige antwoord.",
  "settings.refReqObsStatus":
    "known, absent of unknown. absent betekent dat de bron heeft geantwoord en er geen waarde is; unknown betekent dat Scryer het niet kon achterhalen. Controleer dit voordat je value leest — een onbekend feit wordt nooit omgezet naar false, 0 of een lege string.",
  "settings.refReqObsObservedAt":
    "Wanneer de waarde is waargenomen, als de bron een tijdstip vastlegde",
  "settings.refReqObsReason":
    "Stabiele machinecode die uitlegt waarom het feit onbekend is, of waarom een afwezig feit geen waarde heeft",
  "settings.refReqSectionObsCertifications":
    "— Eén item per classificatie in input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Minimumleeftijd die de classificatie inhoudt; absent met reden no_age_rating als de metadata er geen geven",
  "settings.refReqFactsCertificationsValue":
    "Eén item per classificatie; zie input.observations.certifications.value[] hieronder",
  "settings.refReqFactsCertificationLabelValue":
    "Het Amerikaanse classificatielabel; absent als de metadata geen Amerikaanse classificatie bevatten",
  "settings.refReqFactsCertificationRankValue":
    "Dat label als getal, laagste eerst; absent als Scryer het label niet rangschikt",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "True als Common Sense Media de titel aanbeveelt voor zijn leeftijdsgroep",
  "settings.refReqFactsGenresValue":
    "Genrenamen, ontdubbeld; een lege lijst als de metadata er geen noemen",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Canonieke tagsleutels, ontdubbeld",
  "settings.refReqFactsThemesValue": "Themanamen, ontdubbeld",
  "settings.refReqFactsIsAdultValue":
    "True als de metadata de titel als voor volwassenen markeren",
  "settings.refReqFactsRatingValue": "De gecombineerde beoordeling als getal",
  "settings.refReqFactsRatingsBySourceValue":
    "Een object met bronnamen als sleutel, met als waarde de beoordeling van die bron",
  "settings.refReqFactsTmdbVoteAverageValue":
    "De gemiddelde stem op TMDB als getal",
  "settings.refReqFactsTmdbVoteCountValue":
    "Uit hoeveel stemmen dat gemiddelde bestaat",
  "settings.refReqFactsPopularityValue": "De populariteitsscore als getal",
  "settings.refReqFactsRuntimeMinutesValue": "Speelduur in hele minuten",
  "settings.refReqFactsOriginalLanguageValue": "Oorspronkelijke taal als code",
  "settings.refReqFactsCountryValue": "Land van herkomst",
  "settings.refReqFactsNetworkValue": "Naam van de zender",
  "settings.refReqFactsStudioValue": "Naam van de studio",
  "settings.refReqFactsContentStatusValue":
    "De contentstatusstring van de provider",
  "settings.refReqFactsReleaseDateValue":
    "Releasedatum zoals de bron die meldt, RFC3339 of YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Eerste uitzenddatum zoals de bron die meldt, RFC3339 of YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Hele dagen sinds de release of de eerste uitzending",
  "settings.refReqFactsAwardCountValue":
    "Aantal vastgelegde prijzen; een bevestigde nul als er geen zijn",
  "settings.refReqFactsAwards":
    "Elke prijs die de titel heeft gewonnen; zie input.facts.awards[] hieronder",
  "settings.refReqFactsAwardsValue":
    "Eén item per gewonnen prijs; een bekende lege lijst als er geen is gewonnen. Zie input.observations.awards.value[] hieronder",
  "settings.refReqSectionAwards":
    "— Eén item per gewonnen prijs in input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— Eén item per gewonnen prijs in input.observations.awards.value",
  "settings.refReqAwardName": "Naam van de prijs",
  "settings.refReqAwardId": "Wikidata-id van de prijs (bijvoorbeeld Q102427)",
  "settings.refReqAwardYear": "Jaar waarin de prijs is gewonnen, indien bekend",
  "settings.refReqAwardRecipient":
    "Wie hem heeft gewonnen: de titel zelf, of de persoon die hem voor de titel heeft gewonnen",
  "settings.refReqAwardRecipientId": "Wikidata-id van de ontvanger",
  "settings.refReqAwardGivenTo":
    "work als de titel hem heeft gewonnen, person als een persoon hem voor de titel heeft gewonnen",
  "settings.refReqFactsQualityProfileTiersValue":
    "Namen van de niveaus in het gekozen profiel, in profielvolgorde",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Hoogste verticale resolutie die het profiel toestaat, in pixels",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "True als het profiel blijft upgraden na een eerste ophaalactie",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Id's van bibliotheken die de titel al bevatten; een lege lijst als geen enkele dat doet",
  "settings.refReqFactsPreviousRequestCountValue":
    "Aantal eerdere aanvragen voor deze titel, door welke aanvrager ook",
  "settings.refReqFactsPreviouslyDeniedValue":
    "True als een van die eerdere aanvragen is afgewezen",
  "settings.refReqFactsPreviouslyApprovedValue":
    "True als een van die eerdere aanvragen is goedgekeurd",
  "settings.refReqFactsPendingRequestCountValue":
    "Aantal aanvragen van deze aanvrager dat nog op een beslissing wacht",
  "settings.refReqFactsApprovedLast30dValue":
    "Aantal goedgekeurd in de afgelopen dertig dagen, gemeten ten opzichte van het evaluatietijdstip",
  "settings.refReqFactsDeniedLast30dValue":
    "Aantal afgewezen in de afgelopen dertig dagen, gemeten ten opzichte van het evaluatietijdstip",
  "settings.refReqFactsTotalApprovedValue":
    "Aantal aanvragen van deze aanvrager dat ooit is goedgekeurd",
  "settings.refReqFactsActiveLeaseCountValue":
    "Aantal titels waarop deze aanvrager nu een lease heeft, sluimerende leases inbegrepen",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Hele dagen sinds de vorige aanvraag van de aanvrager; absent met reden no_previous_request als dit de eerste is",
  "settings.refReqFactsLibraryTitleCountValue":
    "Aantal titels in de doelbibliotheek",
  "settings.refReqFactsSeasonCountValue":
    "Aantal seizoenen; absent met reden not_a_series voor een film, unknown met reden metadata_unavailable als de aanvraag geen seriestructuur bevat",
  "settings.refReqFactsEpisodeCountValue":
    "Aantal reguliere afleveringen; absent en unknown zoals bij season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Afleveringen die waren uitgezonden toen de aanvraag werd gedaan, plus de afleveringen die op of vóór de evaluatiedag gepland staan",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count min aired_episode_count, nooit onder nul",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "YYYY-MM-DD van de eerste aflevering na de evaluatiedag; absent met reden no_scheduled_episode als er geen is gepland",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD; absent met reden no_theatrical_release_date als er geen is, met reden not_a_movie voor een serie; unknown met reden not_yet_collected of metadata_unavailable als de datums niet zijn verzameld",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD; absent met reden no_digital_release_date als er geen is; verder zoals theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD; absent met reden no_physical_release_date als er geen is; verder zoals theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "True als een digitale of fysieke datum op of vóór de evaluatiedag valt",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Hele dagen tot de vroegst bekende datum; absent met reden already_released zodra hij uit is, of no_release_date als er geen datum bekend is",
  "settings.refReqFactsOtherRequesterCountValue":
    "Aantal verschillende andere aanvragers; unknown met reden catalog_unavailable als Scryer de aanvragen niet kon lezen",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "True als de aanvraag van een ander lid nog op een beslissing wacht; unknown zoals bij other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "True als een gesynchroniseerde watchlist die de aanvrager heeft gekoppeld de titel bevat; absent met reden no_watchlist_linked als er geen is gekoppeld; unknown met reden watchlist_not_synced, watchlist_stale of list_store_unreadable als de lijsten niet te vertrouwen zijn",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Hele dagen sinds de titel daar voor het eerst verscheen; absent met reden not_on_a_watchlist als hij er niet op staat; verder zoals on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "True als een uitsluiting voor elke lijst, of voor de lijst achter deze aanvraag, de titel noemt; unknown met reden list_exclusions_unavailable als die niet konden worden gelezen",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Aantal titels in de doelbibliotheek dat uit aanvragen van deze aanvrager is ontstaan; unknown met reden requester_titles_unavailable als die niet konden worden geteld",
  "settings.refReqFactsStorageRootIdValue":
    "Id van de standaardhoofdmap van de bibliotheek, of de eerste hoofdmap; unknown met reden storage_root_unavailable als de bibliotheek er geen heeft",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Vrije bytes toen Scryer de hoofdmap voor het laatst bemonsterde, hoogstens tien minuten eerder; observed_at zegt wanneer. Unknown, nooit nul, met reden storage_not_sampled, storage_sample_stale of storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Totaal aantal bytes uit dezelfde meting; unknown zoals bij storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Beschikbare bytes maal 100 gedeeld door het totaal aantal bytes, uit dezelfde meting; unknown zoals bij storage_available_bytes",
  "move.dialogTitle": "Titels verplaatsen",
  "move.destinationLibrary": "Doelbibliotheek",
  "move.destinationRoot": "Doelhoofdmap",
  "move.destinationRootPlaceholder": "Kies een hoofdmap",
  "move.actionHeading": "Verplaatsen naar…",
  "move.actionDescription":
    "Verplaats de bestanden van deze titel naar een andere hoofdmap of naar een andere bibliotheek.",
  "move.actionButton": "Verplaatsen naar…",
  "move.kindRootHeading": "Naar een andere hoofdmap verplaatsen",
  "move.kindLibraryHeading": "Naar een andere bibliotheek verplaatsen",
  "move.noOtherRoots":
    "Deze bibliotheek heeft geen andere hoofdmap om naartoe te verplaatsen. Voeg er een toe aan de bibliotheek, of verplaats de titel naar een andere bibliotheek.",
  "move.back": "Terug",
  "move.next": "Volgende",
  "move.destinationNoSelection": "Er zijn geen titels geselecteerd.",
  "move.destinationMixedSourceLibraries":
    "De selectie beslaat meerdere bibliotheken; verplaats één bibliotheek tegelijk.",
  "move.destinationCrossLibraryNotice":
    "Deze titels verlaten hun huidige bibliotheek en worden onderdeel van {{library}}.",
  "move.transferIntoLibrary": "Wordt overgezet naar {{library}}.",
  "move.sameNameWarning":
    "{{library}} heeft al een titel met de naam “{{title}}”. Scryer voegt nooit samen op naam, dus na deze overzetting zijn er twee titels met die naam.",
  "move.ambiguousDestinationHelp":
    "Meerdere titels in de doelbibliotheek delen de identiteit van deze titel, en Scryer gaat niet raden welke het is. Los eerst de identiteit op in de doelbibliotheek en verplaats deze titel daarna opnieuw.",
  "move.ambiguousCandidateShared": "Deelt {{identities}}",
  "move.mergeStatement":
    "Wordt samengevoegd met “{{title}}”. De twee worden één titel: de identiteit van deze titel gaat erin op en de instellingen van “{{title}}” winnen.",
  "move.mergeSummaryHeading": "Wat deze samenvoeging doet",
  "move.mergeNoDetails": "Deze samenvoeging neemt verder niets mee.",
  "move.mergeBlockedHeading":
    "Deze samenvoeging kan niet worden uitgevoerd: deze records kunnen niet worden meegenomen.",
  "move.mergeCarried":
    "{{files}} mediabestand(en) en {{history}} geschiedenisitems gaan mee.",
  "move.mergeDropped":
    "{{count}} ander(e) record(s) van deze titel (tags, aanvragen, acquisitiestatus) vervallen ermee.",
  "move.mergeRoleChangesHeading":
    "{{demotions}} bestand(en) worden extra kopieën",
  "move.mergeRoleChangesHeadingPlain": "Bestandsrollen",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "“{{title}}” heeft al een primair bestand voor deze afleveringen. De binnenkomende bestanden worden als extra kopieën bewaard en er wordt niets vervangen wat er al is.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "“{{title}}” heeft al een primair bestand. Het binnenkomende bestand wordt als extra kopie bewaard en er wordt niets vervangen wat er al is.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Een ander bestand in deze verplaatsing is al het primaire bestand voor deze afleveringen, dus deze worden als extra kopieën bewaard.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Een ander bestand in deze verplaatsing is al het primaire bestand, dus dit bestand wordt als extra kopie bewaard.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Deze bestanden staan hier onder twee afleveringen die op de bestemming één aflevering zijn. Daar staat elk bestand één keer.",
  "move.mergeRoleUnnamedFile": "bestand {{id}}",
  "move.catalogOnlyFastPath":
    "Deze titels hebben geen bestanden op schijf, dus dit is een herindeling alleen in de catalogus: er wordt niets verplaatst en er is geen modus nodig.",
  "move.selectDestinationPrompt": "Kies een doelhoofdmap om het plan te zien.",
  "move.previewLoading": "Alle informatie verzamelen...",
  "move.gatheringInfo": "Alle informatie verzamelen...",
  "move.methodManaged": "Scryer verplaatst de bestanden",
  "move.methodManual": "Ik verplaats de bestanden zelf",
  "move.manualLoading": "Mapinstructies laden...",
  "move.manualInstructions":
    "Verplaats de bestanden, kom dan terug en klik op Volgende.",
  "move.changeDestination": "Bestemming wijzigen",
  "move.manualMappingChanged":
    "Cataloguslocaties zijn gewijzigd. Bekijk de bijgewerkte mappen voordat je opnieuw op Volgende klikt.",
  "move.manualStructure":
    "Gebruik de doelmappen hieronder en behoud de bestandsnamen en relatieve mappen. Volgende werkt de catalogus bij en gaat ervan uit dat je de bestanden hebt verplaatst; Scryer controleert of wijzigt ze niet.",
  "move.manualSource": "Huidige map",
  "move.manualDestination": "Verplaatsen naar map",
  "move.retryInstructions": "Instructies opnieuw laden",
  "move.previewFailed": "Voorbeeld van de verplaatsing mislukt.",
  "move.planChanged":
    "Het plan is gewijzigd sinds je het voorbeeld bekeek. Bekijk het nieuwe plan voordat je bevestigt.",
  "move.rePreview": "Opnieuw voorbeeld bekijken",
  "move.summaryTitles": "Titels",
  "move.summaryFiles": "Bestanden",
  "move.summarySize": "Totale grootte",
  "move.sampledItems": "steekproef",
  "move.blockedHeading": "{{count}} titel(s) kunnen nog niet worden verplaatst",
  "move.blockedHelp":
    "Deselecteer ze om de rest te verplaatsen, of wacht tot hun werk klaar is.",
  "move.deselect": "Deselecteren",
  "move.deselectedCount":
    "{{count}} titel(s) uit deze verplaatsing verwijderd.",
  "move.restoreSelection": "Selectie herstellen",
  "move.titleFileSummary": "{{files}} bestand(en) · {{size}}",
  "move.freeSpaceRequired":
    "Heeft {{required}} nodig op de bestemming; {{available}} vrij.",
  "move.freeSpaceUnknown": "onbekend",
  "move.freeSpaceInsufficient": "De bestemming heeft niet genoeg vrije ruimte.",
  "move.startRefusedNoSpace":
    "De bestemming heeft niet genoeg vrije ruimte voor deze verplaatsing. Maak ruimte vrij of verplaats minder titels en probeer het opnieuw.",
  "move.freeSpaceNotProbed": "Het doelvolume kon niet worden gemeten.",
  "move.freeSpaceRecycleOtherVolume":
    "De prullenbak staat op een ander volume en heeft {{required}} nodig.",
  "move.typedConfirmationPrompt": "Typ de zin om te bevestigen",
  "move.confirm": "Verplaatsing starten",
  "move.startFailed": "Starten van de verplaatsing mislukt.",
  "move.operationLoading": "Bewerking laden…",
  "move.operationLoadFailed": "Laden van de bewerking mislukt.",
  "move.operationMissing": "Die bewerking bestaat niet meer.",
  "move.operationProgress":
    "Titels {{titles}} · Bestanden {{files}} · {{bytes}}",
  "move.transferShowMore": "Meer tonen",
  "move.groupShowing": "{{shown}} van {{total}} getoond",
  "move.groupShowMore": "Nog {{count}} tonen",
  "move.transferFilesForTitle": "Bestanden voor {{title}} tonen",
  "move.transferFilePath": "Bestand",
  "move.transferCopyProgress": "Plaatsing",
  "move.transferPlacementAwaitingComparison": "Wacht op vergelijking",
  "move.transferVerifyProgress": "Verificatie",
  "move.transferNoFiles": "Geen bestandsoverdrachten voor deze titel.",
  "move.transferFileState.QUEUED": "In wachtrij",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Wacht op opslag · controle elke 2 min",
  "move.transferFileState.DUPLICATE": "Duplicaat (geen kopie)",
  "move.transferFileState.MOVING": "Verplaatsen",
  "move.transferFileState.VERIFYING": "Verifiëren",
  "move.transferFileState.COMPARING": "Bestanden vergelijken",
  "move.transferFileState.RECORDING": "Resultaat vastleggen",
  "move.transferFileState.DONE": "Klaar",
  "move.transferFileState.FAILED": "Fout",
  "move.transferFileState.BLOCKED": "Geblokkeerd",
  "move.transferFileState.CANCELED": "Geannuleerd",
  "move.transferFileState.NOT_PROCESSED": "Niet verwerkt",
  "move.transferShowLess": "Minder tonen",
  "move.transferOverallProgress": "Totale voortgang",
  "move.transferEstimating": "Schatten…",
  "move.transferDisconnected": "Opnieuw verbinden…",
  "move.transferEta": "Nog ongeveer {{minutes}} min",
  "move.transferColumnTitle": "Titel",
  "move.transferColumnStatus": "Status",
  "move.transferColumnFiles": "Bestanden klaar/totaal",
  "move.transferColumnCurrentFile": "Huidig bestand",
  "move.transferColumnProgress": "Voortgang",
  "move.transferRange": "{{from}}–{{to}} van {{total}}",
  "move.transferPrevious": "Vorige",
  "move.transferNext": "Volgende",
  "move.transferActive": "{{copying}} verplaatsen · {{verifying}} verifiëren",
  "move.transferActiveRecording":
    "{{copying}} verplaatsen · {{verifying}} verifiëren · {{recording}} vastleggen",
  "move.transferTitleRecording": "Resultaten vastleggen",
  "move.transferDetailPending": "Geen verdere details beschikbaar.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} ontdubbeld tegen {{to}}",
  "move.cancelAction": "Bewerking annuleren",
  "move.cancelRequested":
    "Annulering aangevraagd; lopend werk wordt veilig afgerond.",
  "move.cancelNotPossible": "Deze bewerking is al voltooid.",
  "move.cancelFailed": "Annulering aanvragen mislukt.",
  "move.cancelDraining": "Lopend werk afronden",
  "move.resumeAction": "Hervatten",
  "move.resumeRequested":
    "Hervatten vanaf het laatste geverifieerde controlepunt.",
  "move.resumeNotPossible": "Deze bewerking kan niet worden hervat.",
  "move.resumeFailed": "Hervatten van de bewerking mislukt.",
  "move.retryAction": "Opnieuw proberen",
  "move.retryRequested":
    "Nieuwe poging vanaf het laatste geverifieerde controlepunt.",
  "move.retryNotPossible": "Deze bewerking kan niet opnieuw worden geprobeerd.",
  "move.retryFailed": "Nieuwe poging voor de bewerking mislukt.",
  "move.abandonAction": "Opgeven",
  "move.abandonRequested":
    "Opgegeven. De titels en hoofdmappen zijn vrijgegeven; voltooide titels blijven ongewijzigd, en Opnieuw proberen verplaatst de rest zodra de opslag terug is.",
  "move.abandonNotPossible": "Deze bewerking is al gestopt.",
  "move.abandonFailed": "Opgeven van de bewerking mislukt.",
  "move.stalledNoRunner": "Geen uitvoerder",
  "move.stalledGuidance":
    "Geen uitvoerder werkt aan deze bewerking. Als de opslag terug is, druk dan op Hervatten. Komt die niet terug, druk dan op Opgeven om de titels en hoofdmappen vrij te geven; daarna is Opnieuw proberen beschikbaar.",
  "move.planAgainAction": "Opnieuw plannen",
  "move.planAgainTitleAction": "Deze titel opnieuw plannen",
  "move.planAgainFailed": "Kon het verplaatsdialoogvenster niet openen.",
  "move.planAgainCatalogBlocked":
    "{{count}} titel(s) blijven buiten Opnieuw plannen omdat hun catalogusupdate niet is voltooid nadat de bestanden waren geverifieerd; Opnieuw proberen maakt ze af.",
  "move.reason.ownership_conflict":
    "Een andere bewerking is nog eigenaar van enkele van deze titels of hoofdmappen. Wacht tot die klaar is (of annuleer die) en probeer het dan opnieuw.",
  "move.reason.storage_error":
    "Een bestand kon niet worden gelezen of geschreven. Er is niets uit de bron verwijderd. Los het opslagprobleem op (vrije ruimte, rechten, de mount) en probeer het opnieuw; al geverifieerde bestanden worden niet opnieuw gekopieerd.",
  "move.reason.verification_mismatch":
    "Een gekopieerd bestand kwam niet overeen met de bron. De bron is onaangeroerd en de kopie wordt niet vertrouwd. Probeer het opnieuw; als hetzelfde bestand weer mislukt, controleer dan de doelschijf.",
  "move.reason.stale_plan":
    "Er is iets veranderd onder het plan nadat het voorbeeld was gemaakt. Voltooide titels zijn consistent. Plan de verplaatsing opnieuw om verder te gaan met een nieuw voorbeeld.",
  "move.reason.merge_unavailable":
    "Deze titel kan niet meer worden samengevoegd met de bestemming. Herstel de doeltitel (of deselecteer hem) en plan de verplaatsing opnieuw.",
  "move.reason.catalog_write_failed":
    "De bestanden zijn gekopieerd en geverifieerd, maar de catalogusupdate is mislukt. Er is niets uit de bron verwijderd. Probeer het opnieuw om de catalogusupdate af te maken; plan geen nieuwe verplaatsing voor deze titel tot dat gelukt is.",
  "move.reason.source_cleanup_failed":
    "De verplaatsing is voltooid, maar de oude kopie kon niet worden verwijderd. Probeer het opnieuw om die te verwijderen, of controleer of de titel vanaf de nieuwe locatie afspeelt en verwijder de oude map zelf.",
  "move.reason.stranded":
    "Deze bewerking is geaccepteerd maar nooit uitgevoerd. Probeer het opnieuw, of plan de verplaatsing opnieuw.",
  "move.reason.canceled":
    "Geannuleerd op een titelgrens. Voltooide titels zijn ongewijzigd; probeer het opnieuw om de rest te verplaatsen.",
  "move.reason.abandoned":
    "Opgegeven. Voltooide titels zijn ongewijzigd. Probeer het opnieuw zodra de opslag terug is.",
  "move.reason.root_unavailable":
    "Een hoofdmap die deze bewerking nodig heeft, is niet beschikbaar. Hervat zodra die weer is gemount, of geef de bewerking op om de titels vrij te geven.",
  "move.class.ROOT_MOVE": "Naar de doelhoofdmap verplaatsen",
  "move.class.CROSS_LIBRARY_TRANSFER": "Naar een andere bibliotheek overzetten",
  "move.class.CATALOG_ONLY": "Alleen catalogus (geen bestanden op schijf)",
  "move.class.NO_OP": "Al op de bestemming",
  "move.class.NEEDS_RESOLUTION": "Vereist een beslissing",
  "move.class.INCOMPATIBLE": "Kan daar niet heen",
  "move.planKind.MOVE": "Verplaatsingen",
  "move.planKind.RENAME": "Hernoemingen",
  "move.planKind.MERGE": "Samenvoegingen",
  "move.planKind.DEDUP": "Kan worden samengevoegd met identieke bestanden",
  "move.planKind.CATALOG_CHANGE": "Cataloguswijzigingen",
  "move.planKind.ROLE_CHANGE": "Rolwijzigingen",
  "move.planKind.NO_OP": "Geen wijziging",
  "move.planKind.BLOCKED": "Geblokkeerd",
  "move.planKind.UNMANAGED_CONTENT": "Onbeheerde content",
  "move.planKind.WARNING": "Waarschuwingen",
  "move.operationState.QUEUED": "In wachtrij",
  "move.operationState.PREPARING": "Voorbereiden",
  "move.operationState.MOVING": "Verplaatsen",
  "move.operationState.VERIFYING": "Verifiëren",
  "move.transferDismiss": "Sluiten",
  "move.operationState.RECONCILING": "Afronden",
  "move.operationState.CLEANING_UP": "Afronden",
  "move.operationState.COMPLETED": "Voltooid",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Voltooid met waarschuwingen",
  "move.operationState.CANCELED": "Geannuleerd",
  "move.operationState.FAILED": "Mislukt",
  "move.checkpointState.PENDING": "In afwachting",
  "move.checkpointState.MOVING": "Verplaatsen",
  "move.checkpointState.VERIFYING": "Verifiëren",
  "move.checkpointState.RECONCILING": "Afronden",
  "move.checkpointState.CLEANING_UP": "Afronden",
  "move.checkpointState.COMPLETED": "Voltooid",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Voltooid met waarschuwingen",
  "move.checkpointState.SKIPPED": "Overgeslagen",
  "move.checkpointState.BLOCKED": "Geblokkeerd",
  "move.checkpointState.FAILED": "Mislukt",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Herstel van titelmap (originelen behouden)",
  "move.operationType.FOLDER_REASSIGNMENT": "Map opnieuw toewijzen",
  "move.operationType.ROOT_MOVE": "Hoofdmap verplaatsen",
  "move.operationType.ROOT_CHANGE": "Hoofdmap wijzigen",
  "move.operationType.ROOT_CONSOLIDATION": "Hoofdmappen samenvoegen",
  "move.operationType.CROSS_LIBRARY_TRANSFER":
    "Overzetting tussen bibliotheken",
  "move.toastPreparing": "Voorbereiden…",
  "move.toastTitlesProgress": "{{current}} / {{total}} titels",
  "move.toastDoneSubtitle": "Verplaatsing voltooid · {{count}} titels",
  "move.toastWarningsSubtitle":
    "Voltooid met waarschuwingen · {{count}} titels",
  "move.toastWarningsChip":
    "Sommige titels moeten in Activiteit worden bekeken.",
  "move.toastFailedSubtitle": "Verplaatsing mislukt",
  "move.toastCanceledSubtitle": "Verplaatsing geannuleerd",
  "move.startedHeading": "De verplaatsing is gestart. Volg haar in Activiteit.",
  "move.viewInActivity": "Bekijken in Activiteit",
  "rootChange.rowAction": "Hoofdmap wijzigen",
  "rootChange.unavailableWhileUnsaved":
    "Sla de openstaande wijzigingen aan hoofdmappen eerst op of verwerp ze.",
  "rootChange.dialogTitle": "Hoofdmap wijzigen",
  "rootChange.dialogDescription":
    "Alles op {path} wordt verplaatst. Een bewerking op de hele hoofdmap kan geen titel achterlaten.",
  "rootChange.destinationHeading": "Waar deze hoofdmap heen gaat",
  "rootChange.destinationNewPath": "Een nieuw pad",
  "rootChange.destinationNewPathHelp":
    "De hoofdmap behoudt haar identiteit en haar titeltoewijzingen; alleen het pad verandert.",
  "rootChange.destinationExistingRoot":
    "Een andere hoofdmap van deze bibliotheek",
  "rootChange.destinationExistingRootHelp":
    "Deze hoofdmap wordt opgenomen in de hoofdmap die je kiest, en haar configuratie vervalt.",
  "rootChange.destinationNoOtherRoots":
    "Deze bibliotheek heeft geen andere hoofdmap om in op te gaan.",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged":
    "Het plan is gewijzigd sinds je het voorbeeld bekeek. Bekijk opnieuw een voorbeeld voordat je bevestigt.",
  "rootChange.previewFailed": "Voorbeeld van deze hoofdmapwijziging mislukt.",
  "rootChange.previewing": "De hele hoofdmap wordt gelezen.",
  "rootChange.preview": "Voorbeeld",
  "rootChange.confirm": "Starten",
  "rootChange.startFailed": "Starten van deze hoofdmapwijziging mislukt.",
  "rootChange.startedHeading":
    "De hoofdmapwijziging is gestart. Volg haar in Activiteit.",
  "rootChange.viewInActivity": "Bekijken in Activiteit",
  "rootChange.identityKeepsRoot":
    "Deze hoofdmap behoudt haar identiteit en alle {titles} titeltoewijzingen.",
  "rootChange.identityKeepsDefault":
    "Ze blijft de standaardhoofdmap van deze bibliotheek.",
  "rootChange.identityLosesDefault":
    "Ze is niet langer de standaardhoofdmap van deze bibliotheek.",
  "rootChange.consolidationStatement":
    "Alle {titles} titels op deze hoofdmap gaan naar de hoofdmap die je hebt gekozen.",
  "rootChange.consolidationRetiresConfiguration":
    "De configuratie van de bronhoofdmap vervalt zodra alles is aangekomen en al het recyclen klaar is.",
  "rootChange.defaultTransfers":
    "De doelhoofdmap wordt de standaard van deze bibliotheek, dus nieuwe content komt daar terecht.",
  "rootChange.defaultStays":
    "De standaardhoofdmap van deze bibliotheek verandert niet.",
  "rootChange.accountingHeading": "Elke titel op deze hoofdmap",
  "rootChange.accountingAssigned": "Toegewezen",
  "rootChange.accountingRelocating": "Wordt verplaatst",
  "rootChange.accountingCatalogOnly": "Alleen catalogus",
  "rootChange.accountingBlocked": "Geblokkeerd",
  "rootChange.accountingDoesNotClose":
    "De aantallen tellen niet op tot het totaal. Bevestig dit plan niet.",
  "rootChange.blockedTitlesHeading":
    "{count} titels kunnen niet aan deze bewerking deelnemen.",
  "rootChange.blockedTitlesNoExclude":
    "Herstel deze voordat je start. Een bewerking op de hele hoofdmap kan geen titel achterlaten.",
  "rootChange.groupsHeading": "Wat deze samenvoeging doet",
  "rootChange.group.movingIntoUnusedFolders": "Naar vrije mappen",
  "rootChange.group.mergingWithDestinationTitles": "Samenvoegen",
  "rootChange.group.folderNameCollisions": "Mapnaam bezet",
  "rootChange.group.mediaCollisions": "Medianaam bezet",
  "rootChange.group.dedupEligibleFiles": "Mogelijk identiek",
  "rootChange.group.companionCollisions": "Naam van begeleidend bestand bezet",
  "rootChange.group.untrackedSourceEntries": "Niet gevolgd in de bron",
  "rootChange.renamedFoldersHeading": "Mappen die van naam veranderen",
  "rootChange.renamedFoldersSampled": "Hier staan alleen de eerste mappen.",
  "rootChange.contentHeading": "Wat er op deze hoofdmap staat",
  "rootChange.contentManaged": "Gevolgde media",
  "rootChange.contentCompanions": "Begeleidende bestanden",
  "rootChange.contentUnknown": "Onverklaard",
  "rootChange.contentSampled": "Hier staan alleen de eerste items.",
  "rootChange.unknownContentHelp":
    "{bytes} aan content die door niets wordt gevolgd. Die wordt nooit verplaatst of verwijderd, en houdt de oude locatie in stand.",
  "rootChange.retirementHeading": "De oude locatie daarna",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Alleen lege mappen worden verwijderd: {count} stuks.",
  "rootChange.retirementVerificationFirst":
    "Niets in de bron wordt verwijderd voordat de kopie op de bestemming is geverifieerd.",
  "rootChange.retirementRetainedHeading": "Blijven met hun inhoud staan:",
  "rootChange.retirementBlockedHeading":
    "De oude locatie blijft bestaan tot deze zijn opgelost:",
  "rootChange.retirementPermitted":
    "Niets verhindert dat de oude locatie wordt opgeheven.",
  "rootChange.verificationStatement":
    "{files} bestanden ({bytes}) worden volledig geverifieerd op de bestemming voordat een bron wordt gerecycled.",
  "rootChange.insufficientSpace":
    "De bestemming heeft niet de {required} die hiervoor nodig is.",
  "rootChange.typedConfirmationPrompt": "Typ de zin om te bevestigen",
  "rootChange.reason.root_identity_retained":
    "De hoofdmap behoudt haar identiteit; alleen het pad verandert.",
  "rootChange.reason.catalog_only_root_change":
    "Geen gevolgde bestanden, dus dit is een hertoewijzing in de catalogus.",
  "rootChange.reason.title_blocked_for_root_change":
    "Deze titel kan nog niet aan de hoofdmapwijziging deelnemen.",
  "rootChange.reason.unknown_root_content":
    "Content in de hoofdmap die bij geen enkele titel hoort.",
  "rootChange.reason.source_retirement_blocked":
    "De oude locatie kan nog niet worden opgeheven.",
  "rootChange.reason.file_outside_title_folder":
    "Een gevolgd bestand dat buiten de map van zijn titel staat.",
  "rootChange.reason.hardlinked_source":
    "Het bronbestand heeft andere hardlinks, en die gaan niet mee met de verplaatsing.",
  "rootChange.reason.roots_consolidated":
    "Elke titel op deze hoofdmap gaat naar de doelhoofdmap.",
  "rootChange.reason.default_root_transferred":
    "De doelhoofdmap wordt de standaard van deze bibliotheek.",
  "rootChange.reason.moves_into_unused_folder":
    "Gaat naar een map die door niets wordt gebruikt.",
  "rootChange.reason.merges_with_destination_title":
    "Wordt samengevoegd met een doeltitel waarmee hij een identiteit deelt.",
  "rootChange.reason.folder_name_uniqued":
    "De mapnaam is op de bestemming al bezet, dus deze map wordt hernoemd.",
  "rootChange.reason.catalog_only_consolidation":
    "Geen gevolgde bestanden, dus dit is een hertoewijzing in de catalogus.",
  "rootChange.reason.destination_folder_exists": "De doelmap bestaat al.",
  "rootChange.retirementBlocker.blocked_titles":
    "Sommige titels kunnen niet aan de bewerking deelnemen.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Content in de bron die bij niets hoort.",
  "rootChange.refusal.root_change_path_not_absolute":
    "Geef een absoluut pad op.",
  "rootChange.refusal.root_change_paths_overlap":
    "Het nieuwe pad ligt binnen het oude, of andersom.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Deze hoofdmap is een symlink. Laat hem eerst naar de echte map wijzen.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Deze hoofdmap is nu niet leesbaar, dus de inhoud kan niet worden gepland.",
  "rootChange.refusal.root_change_destination_not_empty":
    "Het nieuwe pad bevat al content. Kies een lege of nieuwe map.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "De bovenliggende map van het nieuwe pad bestaat niet.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Dat pad is al ingesteld als hoofdmap van een andere bibliotheek.",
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
  "script.editor.jobNamePlaceholder": "bijv. Nachtelijke opschoning",
  "script.editor.inline": "Inline",
  "script.editor.interpreter": "Interpreter",
  "script.editor.interpreterHelp":
    "De interpreter die het script uitvoert. Stel interpreterpaden in bij Instellingen > Scripts.",
  "script.editor.format": "Inspringing opmaken",
  "script.editor.formatHelp":
    "Het script opnieuw laten inspringen volgens de geselecteerde taal (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Spatie: suggesties · Tab: inspringen · Shift+Alt+F: inspringing opmaken",
  "script.editor.injectedVariable": "Omgevingsvariabele van Scryer",
  "script.editor.snippet": "Taalfragment",
  "script.editor.env.SCRYER_METADATA":
    "JSON-metadata die deze import of geplande taak beschrijven. Lees ze uit de omgeving en parseer ze als JSON.",
  "script.editor.env.SCRYER_EVENT":
    "De gebeurtenis die het script startte: post_import of scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Volledig pad naar het geïmporteerde mediabestand.",
  "script.editor.env.SCRYER_FACET":
    "De mediacategorie van de geïmporteerde titel: movie, series of anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Naam van de geïmporteerde titel.",
  "script.editor.env.SCRYER_TITLE_ID": "Scryer-id van de geïmporteerde titel.",
  "script.editor.env.SCRYER_JOB_ID": "Scryer-id van de geplande taak.",
  "script.editor.env.SCRYER_JOB_NAME": "Naam van de geplande taak.",
  "script.editor.env.SCRYER_RUN_ID": "Id van deze run van de geplande taak.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Hoe deze taakrun is gestart, zoals manual, startup of schedule.",
  "script.editor.inlineHelp":
    "Het script wordt uitgevoerd met de taal die hierboven is geselecteerd.",
  "script.editor.filePathHelp":
    "Absoluut pad naar een script op de Scryer-host.",
  "script.editor.selectFile": "Scriptbestand selecteren",
  "script.editor.fileRequired":
    "Selecteer een scriptbestand voordat je opslaat.",
  "script.editor.required": "Een naam en een script zijn verplicht.",
  "script.editor.schedule": "Schema",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Uitvoerstroom",
  "script.output.filter.combined": "Gecombineerd",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Uitvoeren",
  "script.schedule.kind.manual": "Handmatig",
  "script.schedule.kind.interval": "Interval",
  "script.schedule.kind.daily": "Dagelijks",
  "script.schedule.kind.weekly": "Wekelijks",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Ook uitvoeren wanneer Scryer start",
  "script.schedule.manualHelp":
    "De taak wordt alleen uitgevoerd als je Nu uitvoeren kiest.",
  "script.schedule.every": "Elke",
  "script.schedule.unit": "Eenheid",
  "script.schedule.unit.minutes": "Minuten",
  "script.schedule.unit.hours": "Uren",
  "script.schedule.unit.days": "Dagen",
  "script.schedule.minimumInterval": "Het kortste interval is één minuut.",
  "script.schedule.time": "Tijd",
  "script.schedule.days": "Dagen",
  "script.schedule.day.monday": "ma",
  "script.schedule.day.tuesday": "di",
  "script.schedule.day.wednesday": "wo",
  "script.schedule.day.thursday": "do",
  "script.schedule.day.friday": "vr",
  "script.schedule.day.saturday": "za",
  "script.schedule.day.sunday": "zo",
  "script.schedule.cronExpression": "Cron-expressie",
  "script.schedule.cronHelp":
    "Vijf velden: minuut, uur, dag van de maand, maand, dag van de week.",
  "script.schedule.cronUnreadable":
    "Deze expressie kan niet worden beschreven.",
  "script.schedule.invalid": "Ongeldig schema",
  "script.schedule.nextRuns": "Volgende runs",
  "script.schedule.describe.everySeconds": "Elke {{count}} seconden",
  "script.schedule.describe.everyMinute": "Elke minuut",
  "script.schedule.describe.everyMinutes": "Elke {{count}} minuten",
  "script.schedule.describe.everyHour": "Elk uur",
  "script.schedule.describe.everyHours": "Elke {{count}} uur",
  "script.schedule.describe.everyDay": "Elke dag",
  "script.schedule.describe.everyDays": "Elke {{count}} dagen",
  "script.schedule.describe.daily": "Elke dag om {{time}}",
  "script.schedule.describe.weekly": "{{days}} om {{time}}",
  "settings.scriptInterpreters.title": "Scriptinterpreters",
  "settings.scriptInterpreters.description":
    "Programma's die Scryer gebruikt om scripts in elke taal uit te voeren. Laat een veld leeg om het programma te gebruiken dat op het PATH staat.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "De containerimage van Scryer bevat geen interpreters. Installeer de interpreters die je nodig hebt en laat deze paden ernaar wijzen.",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell-scripts worden uitgevoerd met pwsh, oftewel PowerShell 7.",
  "settings.scriptInterpreters.saved": "Interpreterpaden opgeslagen",
  "grabDialog.error.additionalScope":
    "{{name}} omvat meer dan één aflevering en kan daarom niet als extra bestand in de wachtrij worden gezet. Dat kan alleen met een film of één aflevering.",
  "settings.titleTags": "Tags",
  "settings.titleTagsExisting": "Gedefinieerde tags",
  "settings.titleTagsHelp":
    "Alleen de tags die hier zijn gedefinieerd, kunnen op een titel worden toegepast. Een tag hernoemen herschrijft elke titel en elk vertragingsprofiel met die tag; een tag verwijderen haalt hem van elke titel af.",
  "settings.titleTagsNone": "Er zijn nog geen tags gedefinieerd.",
  "settings.titleTagsLoadError": "Tags konden niet worden geladen.",
  "settings.titleTagLabelLabel": "Label",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Opgeslagen in kleine letters, zonder extra spaties. Maximaal 64 tekens.",
  "settings.titleTagDescriptionLabel": "Beschrijving",
  "settings.titleTagDescriptionPlaceholder":
    "Waar deze tag voor is (optioneel)",
  "settings.titleTagTitleCount": "Titels",
  "settings.titleTagCreate": "Tag definiëren",
  "settings.titleTagCreateNew": "Een nieuwe tag definiëren",
  "settings.titleTagEdit": "Tag bewerken",
  "settings.titleTagSaved": "Tag opgeslagen.",
  "settings.titleTagSaveError": "De tag kon niet worden opgeslagen.",
  "settings.titleTagDeleteError": "De tag kon niet worden verwijderd.",
  "settings.titleTagDeleted": "{{label}} verwijderd van {{count}} titels.",
  "settings.titleTagDeleteConfirmTitle": "Tag verwijderen",
  "settings.titleTagDeleteConfirm":
    "{{label}} staat op {{count}} titels. Verwijderen haalt de tag van al die titels af en uit elk vertragingsprofiel dat erop filtert. Regels die de tag noemen, komen niet meer overeen.",
  "settings.titleTagLabelRequired": "Voer een label in voor de tag.",
  "settings.titleTagLabelReserved":
    "Labels mogen niet beginnen met scryer:, dat is gereserveerd voor instellingen die Scryer zelf schrijft.",
  "settings.titleTagLabelTooLong":
    "Een label mag maximaal 64 tekens lang zijn.",
  "settings.titleTagLabelInvalid":
    "Een label mag geen besturingstekens bevatten.",
  "settings.titleTagRenameSummary":
    "Hernoemd naar {{label}}. {{titles}} titels, {{seriesMovies}} seriefilms en {{delayProfiles}} vertragingsprofielen herschreven.",
  "settings.titleTagRenameWarning":
    "Regelbronnen worden nooit herschreven, dus {{count}} regelverwijzingen noemen nog het oude label {{label}} en komen niet meer overeen: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} levenscyclusregelsets",
  "settings.titleTagReferenceReleaseRuleSets": "{{count}} releaseregelsets",
  "settings.titleTagReferenceManagedTagFilters":
    "{{count}} beheerde tagfilters",
  "settings.titleTagReferenceRequestRuleSets": "{{count}} aanvraagregelsets",
  "title.tagsLabel": "Tags",
  "title.tagsNone": "Geen tags",
  "title.tagsAdd": "Een tag toevoegen…",
  "title.tagsRemove": "{{label}} verwijderen",
  "title.tagsEmptyRegistry":
    "Er zijn nog geen tags gedefinieerd. Een beheerder definieert ze in Instellingen > Tags.",
  "title.bulkAddTags": "Tags toevoegen",
  "title.bulkAddedQualityProfiles":
    "Toegevoegde kwaliteitsprofielen",
  "title.bulkQualityProfileSkipped":
    "{{count}} titels ongewijzigd: {{reason}}",
  "title.bulkQualityProfileSkippedOther":
    "De wijziging is niet op hen van toepassing.",
  "title.bulkRemoveTags": "Tags verwijderen",
  "title.catalogFilters.themes": "Thema's",
  "title.catalogFilters.selectThemes": "Thema's selecteren...",
  "title.catalogFilters.userTags": "Tags",
  "title.catalogFilters.selectUserTags": "Tags selecteren...",
  "title.catalogFilters.incompleteFiles": "Ontbrekend of gedeeltelijk",
  "title.catalogFilters.onDiskFiles": "Compleet of aandacht nodig",
  "title.catalogFilters.presenceMissing": "Ontbrekend",
  "title.catalogFilters.presenceMissingHint": "Helemaal niets op schijf.",
  "title.catalogFilters.presencePartial": "Gedeeltelijk",
  "title.catalogFilters.presencePartialHint":
    "Enkele bestanden op schijf en enkele gemonitorde afleveringen die zonder bestand zijn uitgezonden. Films hebben één bestand en zijn dus nooit gedeeltelijk.",
  "title.catalogFilters.presenceComplete": "Compleet",
  "title.catalogFilters.presenceCompleteHint":
    "Alles wat wordt gemonitord staat op schijf: elke gemonitorde aflevering die is uitgezonden heeft een bestand, of het eigen bestand van de film is aanwezig.",
  "title.catalogFilters.needsAttention": "Aandacht nodig",
  "title.catalogFilters.needsAttentionHint":
    "Bevat een bestand waarvan de scan mislukte of dat moet worden beoordeeld, dus er moet iets worden bekeken voordat het bruikbaar is.",
  "settings.titleTagSeriesMovieCount": "Seriefilms",
  "settings.lifecycleActionAddTags": "Tags toevoegen",
  "settings.lifecycleActionRemoveTags": "Tags verwijderen",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Getagd voor verwijdering",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Let op: dit sjabloon verwijdert de titel en de bestanden ervan. Het matcht alles met de tag "remove", na een week wachttijd, dus een titel met de hand taggen is de hele trigger en de tag binnen die week weghalen blaast de verwijdering af. Definieer "remove" eerst in Instellingen > Tags.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Markeren voor beoordeling",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Voegt de tag needs-review toe aan alles wat meer dan een jaar geleden is geïmporteerd, zodat een persoon kan beslissen wat ermee moet. Er wordt niets verwijderd.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Dat pad overlapt met de aangepaste prullenbak: het mag de prullenbak niet bevatten en er ook niet in liggen.",
  "rootChange.refusal.root_change_mode_not_supported":
    'Een hoofdmapwijziging verplaatst altijd de bestanden; "bestanden staan er al" wordt hier niet aangeboden.',
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Geef een absoluut pad op.",
  "rootChange.refusal.root_consolidation_same_root":
    "Een hoofdmap kan niet in zichzelf worden opgenomen.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "Een van deze hoofdmappen ligt binnen de andere.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Deze hoofdmap is een symlink. Laat hem eerst naar de echte map wijzen.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Deze hoofdmap is nu niet leesbaar, dus de inhoud kan niet worden gepland.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "De doelhoofdmap is nu niet leesbaar, dus er kan niet worden gepland tegen wat er al in staat.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    'Een samenvoeging verplaatst altijd de bestanden; "bestanden staan er al" wordt hier niet aangeboden.',
  "indexerSearch.queryPlaceholder": "Zoek op elke indexer naar een release…",
  "indexerSearch.scope.indexers": "Indexers",
  "indexerSearch.scope.indexersAll": "Alle ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} geselecteerd",
  "indexerSearch.scope.indexersAllOption": "Alle indexers",
  "indexerSearch.scope.categories": "Categorieën",
  "indexerSearch.advanced": "Geavanceerd",
  "indexerSearch.advanced.minSize": "Min. grootte",
  "indexerSearch.advanced.maxSize": "Max. grootte",
  "indexerSearch.advanced.minSeeders": "Min. seeders",
  "indexerSearch.advanced.maxAge": "Max. leeftijd",
  "indexerSearch.advanced.limit": "Paginagrootte upstream",
  "indexerSearch.page.next": "Volgende pagina",
  "indexerSearch.page.localSort":
    "Sortering en filters gelden voor deze pagina. Elke nieuwe pagina volgt de volgorde van de server, nieuwste eerst.",
  "indexerSearch.page.pending":
    "Sommige indexers zoeken nog. Ga verder om op meer resultaten te controleren.",
  "indexerSearch.error.capacity":
    "De zoekcache is vol. Start een nieuwe zoekopdracht nadat andere zoekopdrachten klaar zijn.",
  "indexerSearch.error.cursor":
    "Een indexer herhaalde zijn paginacursor en kan deze zoekopdracht niet voortzetten.",
  "indexerSearch.error.offset":
    "Deze voortzetting van de zoekopdracht is ongeldig. Start de zoekopdracht opnieuw.",
  "indexerSearch.error.cancelled": "Deze zoekopdracht is geannuleerd.",
  "indexerSearch.error.expired":
    "Deze pagina is verlopen. Start de zoekopdracht opnieuw.",
  "indexerSearch.error.limited":
    "Alle geselecteerde indexers koelen af. Probeer het later opnieuw.",
  "indexerSearch.error.unavailable":
    "Geen enkele geselecteerde indexer kon deze zoekopdracht beantwoorden.",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "dagen",
  "indexerSearch.unit.perIndexer": "per indexer",
  "indexerSearch.saveSearch": "Opgeslagen",
  "indexerSearch.saveCurrentSearch": "Huidige zoekopdracht opslaan",
  "indexerSearch.savedSearchesEmpty": "Nog geen opgeslagen zoekopdrachten.",
  "indexerSearch.health.releases": "{{count}} releases",
  "indexerSearch.health.indexers": "{{answered}}/{{total}} indexers",
  "indexerSearch.health.elapsed": "{{seconds}}s",
  "indexerSearch.health.stillSearching": "{{count}} van {{total}} zoeken nog",
  "indexerSearch.health.failed": "mislukt",
  "indexerSearch.health.coolingDown": "koelt af",
  "indexerSearch.health.partial": "{{count}} · gedeeltelijk",
  "indexerSearch.health.skipped": "overgeslagen",
  "indexerSearch.health.retryFailed": "Mislukte opnieuw proberen",
  "indexerSearch.skipReason.indexerDisabled": "Indexer is uitgeschakeld",
  "indexerSearch.skipReason.temporarilyDisabled": "Tijdelijk uitgeschakeld",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Tijdelijk uitgeschakeld tot {{time}}",
  "indexerSearch.skipReason.backedOff": "In backoff na recente fouten",
  "indexerSearch.skipReason.backedOffUntil": "In backoff tot {{time}}",
  "indexerSearch.skipReason.noTextSearch":
    "Ondersteunt geen tekstzoekopdrachten",
  "lists.tab.personal": "Persoonlijk",
  "lists.accounts.heading": "Je accounts",
  "lists.accounts.copy":
    "Verbind een account om je privélijsten en kijklijsten te volgen. Alleen jij kunt je accounts en persoonlijke lijsten zien.",
  "lists.accounts.connect": "Verbinden",
  "lists.accounts.installProviders":
    "Installeer en activeer hieronder een provider voor persoonlijke lijsten en koppel dan hier je account.",
  "lists.plugins.heading": "Plugins voor lijstproviders",
  "lists.accounts.askForProviders":
    "Vraag een beheerder om een plugin voor een lijstprovider te installeren en in te schakelen, zodat je je account kunt koppelen en privélijsten of watchlists kunt volgen.",
  "profile.listAccounts": "Accounts voor persoonlijke lijsten",
  "profile.mediaServerAccounts": "Mediaserveraccounts",
  "lists.accounts.connected": "Verbonden",
  "lists.accounts.reconnect": "Opnieuw verbinden",
  "lists.accounts.connectAnother": "Nog een account koppelen",
  "lists.accounts.connectAnotherHint":
    "De provider koppelt het account dat daar is aangemeld. Wil je een ander account toevoegen, meld je daar dan mee aan in het providervenster.",
  "lists.accounts.notConnected": "Niet gekoppeld",
  "lists.accounts.needsReconnect": "Moet opnieuw worden gekoppeld",
  "lists.accounts.waiting":
    "Voltooi de toestemming in het venster van de aanbieder. Goedkeuring wordt automatisch gecontroleerd.",
  "lists.accounts.key.checking": "Sleutel wordt gecontroleerd bij de provider…",
  "lists.accounts.key.where": "Waar je hem vindt",
  "lists.accounts.key.private":
    "Je sleutel wordt versleuteld op deze server opgeslagen, alleen voor je eigen lijsten gebruikt en nooit meer getoond.",
  "lists.accounts.key.replace":
    "Een nieuwe sleutel opslaan vervangt de sleutel die voor dit account is opgeslagen.",
  "lists.accounts.key.approval":
    "Nadat de sleutel is geaccepteerd, opent een providervenster waarin je de koppeling goedkeurt.",
  "lists.accounts.key.missing": "Voer eerst je sleutel in.",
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
  "pendingImports.reason.library_layout_choice_required":
    "Deze bestanden kunnen zowel de officiële als de communityseizoenen volgen",
  "pendingImports.layoutChoice.official":
    "Bestanden gebruiken officiële seizoenen",
  "pendingImports.layoutChoice.community":
    "Bestanden gebruiken communityseizoenen",
  "pendingImports.layoutChoice.failed":
    "Opslaan van de bibliotheeknummering mislukt.",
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
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Deze regel verwijdert, maar heeft geen limiet voor titels per run, dus de acties worden niet uitgevoerd. Hij wordt nog wel geëvalueerd en getoond in voorbeelden; stel een limiet in om hem te laten handelen.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Aangehouden: sinds de favorieten voor het laatst zijn gelezen, heeft een account op de mediaserver dit item, of de serie of een seizoen van de gecontroleerde afleveringen, als favoriet gemarkeerd.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Aangehouden: voordat de actie werd uitgevoerd, werd de regel uitgeschakeld, op proefrun gezet of ontwapend, of ging de veiligheidspoort dicht.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Niet uitgevoerd: bij een nieuwe controle vlak voor de actie kwam de titel niet meer overeen met de regel.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Aangehouden: bij een nieuwe controle vlak voor de actie kon de regel niet beslissen. Bij de volgende run wordt opnieuw gecontroleerd.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Aangehouden: voor de titel loopt een ophaalactie, download of import.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Aangehouden: Scryer kon niet vaststellen of voor de titel een ophaalactie, download of import loopt.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Aangehouden: een opschoning van opslagruimte verwijdert bestanden. De actie wacht tot die klaar is.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Aangehouden: deze actie kan niet op dit onderwerp worden uitgevoerd, zoals een actie voor de hele titel op een seizoen of aflevering.",
  "settings.lifecycleExecutionReason.titleMissing":
    "De titel staat niet meer in de bibliotheek, dus er is niets gedaan.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Aangehouden: de bestanden van de titel worden verplaatst of hernoemd. De actie wordt uitgevoerd zodra dat klaar is.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Aangehouden door een eerdere run waarvan de actiestappen op waren. Runs hebben die limiet niet meer; de actie wordt bij de volgende run uitgevoerd.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Aangehouden: verwijderingen zijn in deze run herhaaldelijk mislukt, dus de overige verwijderingen wachten op de volgende run.",
  "settings.lifecycleExecutionReason.actionSucceeded": "De actie is voltooid.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Niets te wijzigen: de titel was al zoals de actie hem zou achterlaten.",
  "settings.lifecycleExecutionReason.retryPending":
    "De actie is mislukt om een reden die kan overgaan. Er wordt een nieuwe poging gedaan.",
  "settings.lifecycleExecutionReason.actionFailed":
    "De actie is mislukt en wordt niet opnieuw geprobeerd. De actiegeschiedenis bevat de fout.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "De actie stopte voordat ze klaar was, bijvoorbeeld toen Scryer opnieuw opstartte. Ze is vrijgegeven om opnieuw te worden uitgevoerd.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Aangehouden: sommige bestanden kunnen niet aan afleveringen van dit seizoen of deze aflevering worden toegewezen, dus verwijderen is niet veilig.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Aangehouden: het kwaliteitsprofiel dat deze regel instelt, wijst niet meer naar precies één profiel. Het is hernoemd of verwijderd, of twee profielen delen de naam.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Aangehouden: de acties die voor dit onderwerp zijn besloten, kunnen niet samen worden uitgevoerd, zoals dezelfde tag toevoegen en verwijderen.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Aangehouden: bij een nieuwe controle vlak voor de actie besluit de regel nu andere acties. De volgende evaluatie vervangt deze kandidaat.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Aangehouden: deze kandidaat bevat een actie die de huidige bron van de regel niet meer declareert, dus hij wordt nooit uitgevoerd.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Titels per run",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "Het maximumaantal titels waarop deze regel in één run handelt. Een regel die bestanden of titels verwijdert, heeft deze limiet nodig.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Geen limiet",
  "settings.lifecycleRuleLoadRefused":
    "Deze regel kan niet worden uitgevoerd zoals hij is opgeslagen.",
  "settings.lifecycleSequenceStepMonitor": "Monitoren",
  "settings.lifecycleSequenceStepFetchSubtitles": "Ondertitels ophalen",
  "settings.lifecycleSequenceStepMoveToLibrary": "Naar bibliotheek verplaatsen",
  "settings.lifecycleSequenceStepMoveToRoot": "Naar hoofdmap verplaatsen",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Melding van levenscyclusregel",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Aangehouden: een tag die deze regel schrijft, is niet meer gedefinieerd in Instellingen › Tags.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Aangehouden: een andere regel zou een tag toevoegen die deze regel verwijdert, of er een verwijderen die deze regel toevoegt.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Aangehouden: een andere regel heeft onlangs het tegenovergestelde gedaan met de monitoring van deze titel.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Aangehouden: de regel besloot acties die niet samen kunnen worden uitgevoerd, dus er is niets toegepast.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Aangehouden: de bibliotheek die deze verplaatsing noemt, komt niet meer overeen met precies één bibliotheek.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Aangehouden: de bibliotheek die deze verplaatsing noemt, bevat een ander soort titel.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Aangehouden: de hoofdmap die deze verplaatsing noemt, is geen hoofdmap van de bibliotheek van de titel.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Aangehouden: de verplaatsing is geweigerd of het plan is verouderd. De bestanden blijven waar ze zijn en de verplaatsing wordt opnieuw geprobeerd.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Niet uitgevoerd: het kwaliteitsprofiel waarvoor dit werd besloten hoort niet meer bij de titel. Het is verwijderd of uitgeschakeld.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "De bestanden van een seizoen of aflevering kunnen niet worden verwijderd voor een toegevoegd kwaliteitsprofiel. Alleen de bestanden van de hele titel in dat profiel kunnen worden verwijderd.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "Het verplaatsingsplan is gewijzigd voordat het kon starten. Bij de volgende ronde wordt opnieuw gepland.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Voor sommige bestanden is een beslissing nodig voordat ze kunnen worden verplaatst.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "De bestemming heeft geen ruimte voor deze bestanden.",
  "error.ruleActionRequired":
    "Definieer minstens één actie, zoals unmonitor, delete_files of add_tags, zodat deze regel iets kan doen.",
  "error.ruleActionHeadFunction":
    "Een actie kan niet als functie worden geschreven. Schrijf hem als regel.",
  "error.ruleMixesReportAndRequestHeads":
    "Een regel beslist over media-aanvragen of meldingen van slechte bestanden, niet over beide. Verplaats de meldings-heads (mark_bad, reject_report) naar een eigen regel.",
  "error.ruleForeignDataReference":
    "Deze regel leest gegevens buiten zijn eigen package. Gebruik in plaats daarvan input.",
  "error.ruleWithTargetNotAllowed":
    'Deze regel kan {{path}} niet vervangen met "with". De beslissing moet berusten op wat Scryer heeft waargenomen.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} heeft een betekenis voor Scryer en kan geen functie zijn. Schrijf het als regel.",
  "error.ruleQualityProfileUnknown":
    "Er is geen kwaliteitsprofiel met deze naam, dus de regel kan het niet toepassen.",
  "error.ruleQualityProfileAmbiguous":
    "Meer dan één kwaliteitsprofiel heeft deze naam. Hernoem er een zodat de regel één profiel noemt.",
  "error.ruleAddedQualityProfileUnknown":
    "Geen bibliotheek waarop deze regel van toepassing is voegt een kwaliteitsprofiel met deze naam toe, dus de regel kan het niet uitschakelen.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Een bibliotheek waarop deze regel van toepassing is voegt meer dan één kwaliteitsprofiel met deze naam toe. Hernoem er een zodat de regel één profiel noemt.",
  "error.ruleMonitorUnsupported":
    "Geen enkele bibliotheek waarop deze regel van toepassing is, accepteert dit monitortype.",
  "error.ruleAudioLanguageUnknown": "Scryer kent deze audiotaal niet.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Stel titels per run in. Deze acties van de regel hebben dat nodig: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "De regel definieert geen actie, dus hij zou nooit iets kunnen doen.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "De bibliotheek die deze verplaatsing noemt, bevat een ander soort titel dan de bibliotheken van de regel.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "De bibliotheek die deze verplaatsing noemt, bestaat niet.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "De hoofdmap die deze verplaatsing noemt, is geen ingestelde bibliotheekhoofdmap.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "De regel gaf dit onderwerp geen beslissing en geen fout.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "Het kwaliteitsprofiel dat deze regel instelt, bestaat niet.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Titels per run moet minstens 1 zijn.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Stel titels per run in: deze regel kan verwijderen.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Een andere opslagactie heeft deze regel eerst gewijzigd. Er is niets opgeslagen; laad de regel opnieuw en probeer het nog eens.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Deze regel is opgeslagen voordat regels hun eigen acties declareerden, dus hij wordt nooit uitgevoerd. Vervang de bron om hem weer te laten werken.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Of iemand met een account op een verbonden mediaserver het heeft afgespeeld, gekoppeld aan Scryer of niet; noemt niemand",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Wanneer iemand met een account op een verbonden mediaserver het voor het laatst heeft afgespeeld",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True wanneer een willekeurig account op een ingeschakelde mediaserver het heeft afgespeeld, ongeacht of het account aan een Scryer-gebruiker is gekoppeld; bij seizoenen en series telt elke uitgezonden aflevering. Onbekend met reden audience_not_read totdat een synchronisatie in de afgelopen 48 uur elk account op elke ingeschakelde verbinding heeft gelezen, en met de gebruikelijke redenen wanneer kijkfeiten onbekend zijn.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "RFC3339-tijdstempel van de meest recente weergave door een willekeurig account; afwezig met reden never_watched wanneer niemand het heeft afgespeeld, en onbekend met reden play_time_missing (episode_play_time_missing bij seizoenen en series) wanneer een weergave geen vastgelegde tijd heeft, of audience_not_read wanneer niet alle accounts zijn gelezen",
  "settings.lifecyclePreviewFacts": "Feiten die de regel las",
  "uiText.tables": "Tabellen",
  "uiText.table": "Tabel",
  "uiText.rows": "Rijen",
  "uiText.restoreWarnings": "Herstelwaarschuwingen",
  "uiText.libraryTitle": "Bibliotheektitel",
  "uiText.sizeGiBOptional": "Grootte (GiB, optioneel)",
  "uiText.inputsChangedResultIsStale":
    "Invoer gewijzigd; resultaat is verouderd.",
  "uiText.incompleteScoringPreview": "Onvolledig scorevoorbeeld",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Dit resultaat bevat evaluatiefouten, dus het kan niet bepalen of de download wordt toegelaten.",
  "uiText.profile": "Profiel:",
  "uiText.context": "Context:",
  "uiText.tags": "Tags:",
  "uiText.evaluationErrors": "Evaluatiefouten",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Maak een integratie-API-sleutel aan in Weaver:",
  "uiText.openWeaverSecuritySettings":
    "open de beveiligingsinstellingen van Weaver",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "vul de Weaver-URL hierboven aan om de link te genereren.",
  "uiText.discoveringProwlarrIndexers": "Prowlarr-indexers ontdekken…",
  "uiText.sponsor": "Sponsor",
  "uiText.social": "Sociaal",
  "uiText.kbps": "kbps",
  "uiText.forced": "[Geforceerd]",
  "uiText.default": "[Standaard]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Bestanden koppelen aan afleveringen of seriefilms voor",
  "uiText.openDownloadClientsSettings":
    "Instellingen voor downloadclients openen",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Deze download bevat archieven. Pak ze uit voordat je mediabestanden toewijst.",
  "uiText.extractArchivesPreview": "Archieven uitpakken en voorbeeld tonen",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "De videobestanden in deze download hebben geen herkende extensie.",
  "uiText.queueing": "In wachtrij plaatsen...",
  "uiText.more": "meer",
  "uiText.noSubs": "Geen ondertitels",
  "uiText.mON": "Monitor",
  "uiText.oAuthApplications": "OAuth-applicaties",
  "uiText.jellyfinPluginOAuth": "OAuth voor Jellyfin-plugin",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Maak een losse OAuth-client voor de Jellyfin-plugin. Hiervoor is geen verbinding met een Jellyfin-mediaserver of accountkoppeling nodig.",
  "uiText.oAuthClient": "OAuth-client:",
  "uiText.automaticAccountLinking": "Automatische accountkoppeling:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "Accountkoppeling kan deze openbare URL niet gebruiken:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "De plugin meldt zich nog aan; hij geeft alleen bibliotheektoegang tot dit is opgelost.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Er is meer dan één OAuth-client geregistreerd als Jellyfin-plugin. Verwijder ze op één na voordat de plugin zich aanmeldt.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Voor deze client is geen callback-URL geregistreerd. Bewerk hem om de callback van de plugin toe te voegen.",
  "uiText.publicJellyfinBaseURL": "Openbare basis-URL van Jellyfin",
  "uiText.createJellyfinPluginClient": "Client voor Jellyfin-plugin maken",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Afstemming van OAuth-client voor Jellyfin-plugin in afwachting",
  "uiText.retryClientList": "Clientlijst opnieuw laden",
  "uiText.managedApplications": "Beheerde applicaties",
  "uiText.managedByScryer": "Beheerd door Scryer",
  "uiText.customApplications": "Eigen applicaties",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Er zijn geen eigen OAuth-applicaties geregistreerd.",
  "uiText.displayName": "Weergavenaam",
  "uiText.hTTPSCallbackURLs": "HTTPS-callback-URL's",
  "uiText.oneExactHTTPSURLPerLine": "Eén exacte HTTPS-URL per regel.",
  "uiText.multiFactorAuthentication": "Meervoudige verificatie",
  "uiText.local": "· lokaal",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "De geselecteerde Emby Connect-gebruiker moet voor de installatie een lokale beheerder zijn.",
  "uiText.embyConnectUsernameOrEmail":
    "Gebruikersnaam of e-mailadres voor Emby Connect",
  "uiText.embyServer": "Emby-server",
  "uiText.remote": "· extern",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Gebruikers toestaan zich aan te melden via Emby Connect",
  "uiText.testConnect": "Connect testen",
  "uiText.defaultPermissions": "Standaardrechten",
  "uiText.allowed": "Toegestaan",
  "uiText.denied": "Geweigerd",
  "uiText.aPIKeys": "API-sleutels",
  "uiText.copyThisKeyNow": "Kopieer deze sleutel nu",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Voor je veiligheid toont Scryer hem niet opnieuw.",
  "uiText.copyKey": "Sleutel kopiëren",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "Het aanmaken van API-sleutels is uitgeschakeld door het huidige beveiligingsbeleid.",
  "uiText.loadingAPIKeys": "API-sleutels laden…",
  "uiText.noAPIKeysYet": "Nog geen API-sleutels.",
  "uiText.expires": "Verloopt",
  "uiText.sponsorButton": "Sponsorknop",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "De sponsorlink tonen in de voettekst van de navigatie.",
  "uiText.connectedApps": "Gekoppelde apps",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "OAuth-integraties die namens jou toegang hebben tot Scryer.",
  "uiText.noConnectedApps": "Geen gekoppelde apps.",
  "uiText.authorized": "Geautoriseerd:",
  "uiText.lastUsed": "Laatst gebruikt:",
  "uiText.revoke": "Intrekken",
  "uiText.linkEmbyAccount": "Emby-account koppelen",
  "uiText.verifyAccountSecurity": "Accountbeveiliging verifiëren",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Verifieer een huidige factor voordat je passkeys, TOTP of herstelcodes beheert.",
  "uiText.tOTPOrRecoveryCode": "TOTP of herstelcode",
  "uiText.verifyPassword": "Wachtwoord verifiëren",
  "uiText.verifyWithPasskey": "Verifiëren met passkey",
  "uiText.verifyCode": "Code verifiëren",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Dit account heeft geen beschikbare factor voor herverificatie. Meld je af en weer aan, en probeer de wijziging van de accountbeveiliging opnieuw.",
  "uiText.managedByThePackAuthor": "Beheerd door de auteur van het pakket.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Om een mediaserver (bijv. Jellyfin) te melden, maak je eerst een",
  "uiText.mediaServerConnection": "mediaserververbinding",
  "uiText.enterDetailsManually": "Gegevens handmatig invoeren",
  "uiText.bundle": "Bundel",
  "uiText.filesystem": "Bestandssysteem",
  "uiText.serviceHealth": "Servicestatus",
  "uiText.datastore": "Datastore",
  "uiText.migration": "Migratie",
  "uiText.indexerStatsLast24h": "Indexerstatistieken (afgelopen 24 u)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "De aantallen gelden voor verzoeken die Scryer verstuurt. De aantallen van Prowlarr-subindexers bevatten geen verzoeken die Prowlarr intern doet.",
  "uiText.lastQuery": "Laatste zoekopdracht:",
  "uiText.observedCallsToday": "Waargenomen aanroepen vandaag:",
  "uiText.since": "(sinds",
  "uiText.observedSince": "Waargenomen sinds",
  "uiText.searchRuns": "Zoekrondes:",
  "uiText.failed": "mislukt)",
  "uiText.providerAPIUsage": "API-gebruik van provider:",
  "uiText.providerGrabUsage": "Ophaalgebruik van provider:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Geen indexeractiviteit in de afgelopen 24 uur.",
  "uiText.eventsLoaded": "gebeurtenissen geladen",
  "uiText.movie": "film",
  "uiText.wantedItem": "Gezocht item",
  "uiText.confirmItSYou": "Bevestig dat jij het bent",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Voltooi een ingestelde verificatiefactor om het aanmelden af te ronden.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Gebruik in plaats daarvan een authenticator of herstelcode",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Kun je je passkey niet gebruiken? Neem contact op met een beheerder om je account te herstellen.",
  "uiText.backToSignIn": "Terug naar aanmelden",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Bescherm je account met een passkey of een authenticator-app.",
  "uiText.createAPasskey": "Een passkey maken",
  "uiText.useAnAuthenticatorAppInstead":
    "Gebruik in plaats daarvan een authenticator-app",
  "uiText.keepMeSignedIn": "Aangemeld blijven",
  "uiText.signInWithEmby": "Aanmelden met Emby",
  "uiText.completingAuthorization": "Autorisatie voltooien…",
  "uiText.scopes": "Scopes",
  "uiText.libraryAccess": "Bibliotheektoegang",
  "uiText.jellyfinAccountLinking": "Jellyfin-accountkoppeling",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Accountkoppeling niet toegekend: geen geschikte Jellyfin-verbinding.",
  "uiText.retryValidation": "Validatie opnieuw proberen",
  "uiText.deny": "Weigeren",
  "uiText.isReadyToApply": "is klaar om toe te passen.",
  "uiText.installedRulePacks": "Geïnstalleerde regelpakketten",
  "uiText.pack": "Pakket",
  "uiText.lastUpdated": "Laatst bijgewerkt",
  "uiText.autoUpdate": "Automatisch bijwerken",
  "uiText.available": "beschikbaar",
  "uiText.updateFailed": "Bijwerken mislukt",
  "uiText.check": "Controleren",
  "uiText.removedUpstream": "Upstream verwijderd",
  "uiText.serviceIsRestarting": "Service wordt opnieuw gestart…",
  "uiText.noArt": "Geen afbeelding",
  "uiText.loadingView": "Weergave laden…",
  "uiText.loadingLibrary": "Bibliotheek laden...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Je titels en bibliotheekinstellingen worden gecontroleerd.",
  "uiText.currentDownload": "Huidige download:",
  "uiText.state": "Status:",
  "uiText.pageNotFound": "Pagina niet gevonden",
  "uiText.thePageYouRequestedDoesNotExist":
    "De pagina die je hebt opgevraagd, bestaat niet.",
  "uiText.goToHome": "Naar de startpagina",
  "uiText.liveServiceOutput": "Live uitvoer van de service",
  "uiText.buffered": "gebufferd",
  "uiText.line": "Regel",
  "uiText.shown": "getoond ·",
  "uiText.matching": "overeenkomend",
  "uiText.noLogsAvailableYet": "Nog geen logs beschikbaar.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Deze verouderde tekstlogregel heeft geen JSON-gebeurtenispayload.",
  "uiText.aPIExplorerIsUnavailable": "API-verkenner is niet beschikbaar.",
  "uiText.home": "Start",
  "uiText.managedTRaSHGuides": "Beheerde TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "alleen-score-taalpakket voor",
  "routeError.notFoundDetail":
    "De pagina die je zoekt, bestaat niet of is verplaatst.",
  "routeError.requestFailed": "Verzoek mislukt",
  "routeError.serverStatus": "De server gaf een fout ({{status}}).",
  "routeError.somethingWrong": "Er is iets misgegaan",
  "routeError.unexpected": "Onverwachte fout",
  "routeError.unknownDetail":
    "Er is een onbekende fout opgetreden bij het laden van deze pagina.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Alleen een scorevoorbeeld. Dit slaat deze regel niet op, laat geen download toe en maakt geen geschiedenis aan.",
  "rules.previewDraftSafety":
    "Alleen een scorevoorbeeld. Dit slaat dit concept niet op, laat geen download toe en maakt geen geschiedenis aan.",
  "uiAttr.18_and_over": "18 en ouder",
  "uiAttr.My_Indexer": "Mijn indexer",
  "uiAttr.Select_provider": "Provider selecteren",
  "uiAttr.My_Download_Client": "Mijn downloadclient",
  "uiAttr.Social_links": "Sociale links",
  "uiAttr.Cancel_import": "Import annuleren",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Dit stopt de import in de wachtrij of de actieve import. Bronbestanden blijven behouden en alleen tijdelijke importuitvoer wordt verwijderd.",
  "uiAttr.Calendar_monitoring_filter": "Monitoringfilter voor kalender",
  "uiAttr.Calendar_media_types": "Mediatypen voor kalender",
  "uiAttr.Refresh_requests": "Aanvragen vernieuwen",
  "uiAttr.Request_filters": "Aanvraagfilters",
  "uiAttr.Level": "Niveau",
  "uiAttr.Filter_log_text": "Logtekst filteren...",
  "uiAttr.App": "App",
  "uiAttr.Replace_in_progress_download": "Lopende download vervangen?",
  "uiAttr.API_explorer": "API-verkenner",
  "uiAttr.Search_movies_shows_and_anime": "Films, series en anime zoeken",
  "uiAttr.Library_title": "Bibliotheektitel",
  "uiAttr.Episode": "Aflevering",
  "uiAttr.Unknown": "Onbekend",
  "uiAttr.New_API_key": "Nieuwe API-sleutel",
  "uiAttr.e_g_Home_automation": "bijv. Domotica",
  "uiAttr.Expires": "Verloopt",
  "uiAttr.Revoke_API_key": "API-sleutel intrekken?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Callback-URL van Jellyfin-plugin kopiëren",
  "uiAttr.Example_integration": "Voorbeeldintegratie",
  "uiAttr.Enabled": "Ingeschakeld",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "Uitschakelen trekt direct alle bestaande machtigingen en tokens voor deze applicatie in.",
  "uiAttr.Delete_OAuth_application": "OAuth-applicatie verwijderen?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "Het verwijderen van deze applicatie trekt direct de bestaande OAuth-machtigingen en tokens in. Dit kan niet ongedaan worden gemaakt.",
  "uiAttr.Copy_OAuth_client_ID": "OAuth-client-id kopiëren",
  "uiAttr.Current_password": "Huidig wachtwoord",
  "uiAttr.TOTP_or_recovery_code": "TOTP of herstelcode",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "API-sleutels beperken tot gebruikers met systeeminstellingen",
  "uiAttr.Require_MFA_for_Emby_login": "MFA vereisen voor Emby-aanmelding",
  "uiAttr.Show_Sponsor_button": "Sponsorknop tonen",
  "uiAttr.Permissions": "Rechten",
  "uiAttr.Block_releases_over_100_GiB": "Releases boven 100 GiB blokkeren",
  "uiAttr.My_Webhook": "Mijn webhook",
  "uiAttr.Installed_rule_packs": "Geïnstalleerde regelpakketten",
  "uiAttr.Apply_rule_pack_update": "Update van regelpakket toepassen",
  "uiAttr.Uninstall_rule_pack": "Regelpakket verwijderen",
  "uiAttr.Select_a_server": "Selecteer een server",
  "uiAttr.Preparing_authorization": "Autorisatie voorbereiden",
  "uiAttr.Granted_scopes": "Toegekende scopes",
  "uiAttr.Authenticator_or_recovery_code": "Authenticator- of herstelcode",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Voer een code uit je authenticator-app of een herstelcode in.",
  "catalog.summary.movie": "{{formattedCount}} titel",
  "catalog.summary.movies": "{{formattedCount}} titels",
  "catalog.summary.series": "{{formattedCount}} series",
  "catalog.summary.anime": "{{formattedCount}} anime",
  "requests.queueTitle": "Aanvraagwachtrij",
  "requests.myTitle": "Mijn aanvragen",
  "requests.status.dismissed": "Verworpen",
  "label.movie": "Film",
  "label.all": "Alle",
  "calendar.locale": "nl",
  "calendar.today": "Vandaag",
  "calendar.month": "Maand",
  "calendar.week": "Week",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Film",
  "calendar.type.series": "Serie",
  "calendar.seasonEpisode": "Seizoen {{season}}, aflevering {{episode}}",
  "calendar.episode": "Aflevering {{episode}}",
  "calendar.library": "Bibliotheek: {{library}}",
  "calendar.typeLabel": "Type: {{type}}",
  "calendar.notMonitored": "(Niet gemonitord)",
  "calendar.dateAtTime": "{{date}} om {{time}}",
  "oauth.ui.OAuth_application_updated": "OAuth-applicatie bijgewerkt.",
  "oauth.ui.OAuth_application_created": "OAuth-applicatie gemaakt.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Voer een geldige openbare HTTPS-basis-URL voor Jellyfin in.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Meerdere eigen OAuth-clients gebruiken exact deze Jellyfin-callback. Verwijder duplicaten voordat je verdergaat.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "De OAuth-client voor de Jellyfin-plugin is al ingesteld.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "Het resultaat van het aanmaken is onzeker. OAuth-applicaties worden opnieuw geladen voordat nog een aanmaakactie is toegestaan.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "OAuth-client voor Jellyfin-plugin gemaakt.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "OAuth-applicatie verwijderd en de machtigingen ingetrokken.",
  "oauth.ui.reconciling_the_created_client":
    "de gemaakte client wordt afgestemd",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "dubbelzinnig: meerdere eigen clients gebruiken exact deze callback; verwijder duplicaten voordat je verdergaat",
  "oauth.ui.not_configured_for_this_callback":
    "niet ingesteld voor deze callback",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "dubbelzinnig: meer dan één geschikte Jellyfin-verbinding komt overeen met deze openbare URL",
  "oauth.ui.connection_status_unavailable":
    "verbindingsstatus niet beschikbaar",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "voer een openbare HTTPS-URL in om de verbindingskoppeling te controleren",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "vereist precies één ingeschakelde Jellyfin-verbinding met koppeling, een API-sleutel en exact deze openbare URL",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Voer een openbare HTTPS-URL in om de exacte callback af te leiden.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Gebruikt het ingebouwde native callbackbeleid van Scryer.",
  "oauth.ui.Register_an_application": "Een applicatie registreren",
  "oauth.ui.Save_application": "Applicatie opslaan",
  "oauth.ui.Create_application": "Applicatie maken",
  "oauth.ui.Delete_application": "Applicatie verwijderen",
  "rules.template.freeleech-bonus.title": "Freeleech-releases voorrang geven",
  "rules.template.freeleech-bonus.description":
    "500 punten toevoegen aan freeleech-releases van Torznab-indexers",
  "rules.template.halfleech-bonus.title": "Half-leech-releases voorrang geven",
  "rules.template.halfleech-bonus.description":
    "200 punten toevoegen aan half-leech-releases (50% download)",
  "rules.template.well-seeded-bonus.title": "Goed geseede torrents verkiezen",
  "rules.template.well-seeded-bonus.description":
    "Releases met 10+ seeders voorrang geven, releases met minder dan 3 bestraffen. De aantallen zijn die welke de indexer vermeldde toen de release werd gevonden of opgehaald",
  "rules.template.block-exe-torrents.title": "Geen .exe-torrents",
  "rules.template.block-exe-torrents.description":
    "Torrents waarvan de titel een extensie van een uitvoerbaar bestand noemt, zwaar bestraffen",
  "rules.template.prefer-web-dl.title": "WEB-DL verkiezen boven WEBRip",
  "rules.template.prefer-web-dl.description":
    "Releases met WEB-DL als bron 100 punten extra geven",
  "rules.template.prefer-hevc.title": "HEVC verkiezen",
  "rules.template.prefer-hevc.description":
    "HEVC-releases 100 punten extra geven en x264 bij 4K met 200 bestraffen",
  "rules.template.size-limits.title":
    "Compacte releases verkiezen, te grote bestraffen",
  "rules.template.size-limits.description":
    "Releases onder 5 GiB voorrang geven; -10000 toepassen boven 100 GiB",
  "rules.template.prefer-atmos-audio.title": "Atmos-audio verkiezen",
  "rules.template.prefer-atmos-audio.description":
    "Een kleine bonus voor Atmos-releases en een lichte straf als Atmos ontbreekt",
  "rules.template.release-group-scores.title": "Releasegroepen verkiezen",
  "rules.template.release-group-scores.description":
    "Releases van de groepen die je opgeeft voorrang geven; gebruik een negatieve score om ze juist te bestraffen",
  "rules.template.block-old-releases.title":
    "Releases ouder dan 1 jaar bestraffen",
  "rules.template.block-old-releases.description":
    "Releases die bij het vinden of ophalen meer dan 365 dagen oud waren, zwaar bestraffen. De leeftijd wordt bij het ophalen vastgezet, dus een bestand wordt nooit oud doordat het in de bibliotheek staat. Een release waarvan de leeftijd onbekend is, wordt niet bestraft",
  "rules.template.block-obfuscated-retagged.title":
    "Verhulde of opnieuw getagde releases bestraffen",
  "rules.template.block-obfuscated-retagged.description":
    "Releases met genormaliseerde signalen van verhulling of opnieuw taggen zwaar bestraffen",
  "rules.template.block-hardcoded-subs.title":
    "Ingebrande ondertitels bestraffen",
  "rules.template.block-hardcoded-subs.description":
    "Releases met hardcoded (ingebrande) ondertitels zwaar bestraffen",
  "rules.category.All": "Alle",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Kwaliteit",
  "rules.category.Size": "Grootte",
  "rules.category.Audio": "Audio",
  "rules.category.Groups": "Groepen",
  "rules.category.Penalties": "Straffen",
  "jobs.builtin.LibraryScanMovies.name": "Bibliotheekscan: films",
  "jobs.builtin.LibraryScanMovies.description":
    "De filmbibliotheek scannen en ontbrekende filmbestanden importeren.",
  "jobs.builtin.LibraryScanSeries.name": "Bibliotheekscan: series",
  "jobs.builtin.LibraryScanSeries.description":
    "De seriebibliotheek scannen en afleveringsbestanden afstemmen.",
  "jobs.builtin.LibraryScanAnime.name": "Bibliotheekscan: anime",
  "jobs.builtin.LibraryScanAnime.description":
    "De animebibliotheek scannen en afleveringsbestanden afstemmen.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Bibliotheek op de achtergrond vernieuwen: films",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Lichte vernieuwing van de filmbibliotheek voor nieuw ontdekte mappen of bestanden.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Bibliotheek op de achtergrond vernieuwen: series",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Lichte vernieuwing van series die nieuwe mappen en toegevoegde bestanden ontdekt.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Bibliotheek op de achtergrond vernieuwen: anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Lichte vernieuwing van anime die nieuwe mappen en toegevoegde bestanden ontdekt.",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr-synchronisatie",
  "jobs.builtin.ProwlarrSync.description":
    "Ingeschakelde beheerde Prowlarr-bronnen synchroniseren en subindexers afstemmen.",
  "jobs.builtin.RssSync.name": "RSS-synchronisatie",
  "jobs.builtin.RssSync.description":
    "RSS-feeds van ingeschakelde indexers ophalen en nieuwe releases evalueren.",
  "jobs.builtin.SubtitleSearch.name": "Ondertitels zoeken",
  "jobs.builtin.SubtitleSearch.description":
    "Ontbrekende ondertitels zoeken voor gemonitorde media.",
  "jobs.builtin.PluginRegistryRefresh.name": "Plugincatalogus vernieuwen",
  "jobs.builtin.PluginRegistryRefresh.description":
    "De metadata van de geïnstalleerde plugincatalogus vernieuwen.",
  "jobs.builtin.Housekeeping.name": "Onderhoud",
  "jobs.builtin.Housekeeping.description":
    "Verouderde records opruimen en verlopen artefacten wissen.",
  "jobs.builtin.HealthChecks.name": "Statuscontroles",
  "jobs.builtin.HealthChecks.description":
    "De ingestelde systeemstatuscontroles uitvoeren.",
  "jobs.builtin.AutoBackup.name": "Automatische back-up",
  "jobs.builtin.AutoBackup.description":
    "Dagelijks een back-upmomentopname maken en de nieuwste geslaagde automatische back-ups bewaren.",
  "jobs.builtin.PendingReleaseProcessing.name":
    "Verwerking van uitgestelde releases",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Compatibiliteitstaak; uitgestelde releases worden opnieuw geëvalueerd tijdens de RSS-synchronisatie.",
  "jobs.builtin.StagedNzbPrune.name": "Klaargezette NZB's opschonen",
  "jobs.builtin.StagedNzbPrune.description":
    "Verlopen klaargezette NZB-artefacten opschonen.",
  "jobs.builtin.FullHashBackfill.name": "Volledige hashes aanvullen",
  "jobs.builtin.FullHashBackfill.description":
    "Ontbrekende contenthashes van volledige bestanden langzaam berekenen, zodat duplicaatdetectie en verificatie van verplaatsingen iets hebben om te vergelijken.",
  "jobs.builtin.DiscoverySync.name": "Ontdekken-synchronisatie",
  "jobs.builtin.DiscoverySync.description":
    "De actualiteit van lokale ontdekgegevens evalueren en SMG-momentopnamen voor Ontdekken vernieuwen.",
  "jobs.builtin.ArtworkEncoding.name": "Artwork coderen",
  "jobs.builtin.ArtworkEncoding.description":
    "Openstaand artwork 's nachts coderen; Nu uitvoeren negeert het nachtvenster.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Cache van titelafbeeldingen vernieuwen",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Externe artwork-URL's vernieuwen vanuit SMG en lokaal verwerkte titelafbeeldingen opnieuw opbouwen.",
  "jobs.builtin.TitleDeletion.name": "Titels verwijderen",
  "jobs.builtin.TitleDeletion.description":
    "Geselecteerde titels uit de catalogus verwijderen.",
  "jobs.builtin.LibraryDeletion.name": "Bibliotheek verwijderen",
  "jobs.builtin.LibraryDeletion.description":
    "Een bibliotheek verwijderen en de titels ervan uit de catalogus halen, met behoud van de bestanden op schijf.",
  "jobs.builtin.TitleRename.name": "Titels hernoemen",
  "jobs.builtin.TitleRename.description":
    "Bestanden van geselecteerde titels hernoemen.",
  "jobs.builtin.MediaFileRescore.name": "Bestandsscores vernieuwen",
  "jobs.builtin.MediaFileRescore.description":
    "Geselecteerde bestanden evalueren volgens de huidige scoreregels.",
  "jobs.builtin.MediaFileDeletion.name": "Mediabestand verwijderen",
  "jobs.builtin.MediaFileDeletion.description":
    "Een mediabestand van schijf en uit de catalogus verwijderen.",
  "jobs.builtin.RecycleBinRestore.name": "Herstellen uit prullenbak",
  "jobs.builtin.RecycleBinRestore.description":
    "Een bestand uit de prullenbak terugzetten in zijn bibliotheek.",
  "jobs.builtin.RecycleBinPurge.name": "Prullenbak legen",
  "jobs.builtin.RecycleBinPurge.description":
    "Geselecteerde bestanden in de prullenbak definitief verwijderen.",
  "jobs.builtin.AcquisitionSearch.name": "Acquisitiezoekopdracht",
  "jobs.builtin.AcquisitionSearch.description":
    "Interactieve acquisitiezoekopdracht over de geselecteerde bereiken voor gezocht en upgrades.",
  "jobs.builtin.ReleaseGrab.name": "Release ophalen",
  "jobs.builtin.ReleaseGrab.description":
    "Eén door een beheerder gekozen release op de achtergrond aan een downloadclient doorgeven.",
  "jobs.builtin.ApplicationUpgrade.name": "Applicatie-upgrade",
  "jobs.builtin.ApplicationUpgrade.description":
    "Een ondertekende applicatie-upgrade downloaden, verifiëren en toepassen.",
  "jobs.builtin.LifecycleRuleEvaluation.name":
    "Evaluatie van levenscyclusregels",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Aanvraagleases volgens schema starten en laten verlopen. Elke levenscyclusregel wordt volgens zijn eigen schema geëvalueerd; dit nu uitvoeren evalueert elke ingeschakelde regel en voert nooit een actie uit.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Synchronisatie van mediaserversignalen",
  "jobs.builtin.MediaServerSignalSync.description":
    "De afspeelstatus lezen voor geverifieerde gekoppelde accounts op ingeschakelde mediaserververbindingen en die opslaan als genormaliseerde kijksignalen.",
  "jobs.builtin.ListSync.name": "Lijstsynchronisatie",
  "jobs.builtin.ListSync.description":
    "Lijstabonnementen lezen die aan de beurt zijn, en hun titels toevoegen, aanvragen of vastleggen volgens de instellingen van elke lijst.",
  "jobs.builtin.LocationOperation.name": "Locatiebewerking",
  "jobs.builtin.LocationOperation.description":
    "Titelcontent en de plaatsing in de catalogus verplaatsen tussen hoofdmappen of bibliotheken.",
  "jobs.builtin.ExternalRuleImport.name": "Externe regels importeren",
  "jobs.builtin.ExternalRuleImport.description":
    "Custom formats van Sonarr of Radarr, of regelgroepen van Maintainerr, importeren als uitgeschakelde regels.",
  "jobs.builtin.DownloadImport.name": "Download importeren",
  "jobs.builtin.DownloadImport.description":
    "Een voltooide download in de bibliotheek importeren.",
  "jobs.builtin.ManualImport.name": "Handmatige import",
  "jobs.builtin.ManualImport.description":
    "De bestanden importeren die in Handmatige import zijn gekozen.",
  "jobs.builtin.WantedWalk.name": "Ronde langs gezochte items",
  "jobs.builtin.WantedWalk.description":
    "Gezochte items die aan de beurt zijn bij de indexers zoeken.",
  "jobs.builtin.PosterOverlayReconcile.name": "Posteroverlay-ronde",
  "jobs.builtin.PosterOverlayReconcile.description":
    "Elke posteroverlay bijwerken naar zijn titel en bibliotheek.",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "Afspeelkoppeling met mediaservers",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "Titels en afleveringen in de bibliotheek koppelen aan hun items op elke mediaserver.",
  "jobs.builtin.TitleHydration.name": "Metadata van titels vernieuwen",
  "jobs.builtin.TitleHydration.description":
    "Haalt metadata op voor de titels die eraan toe zijn.",
  "jobs.builtin.BackupRestore.name": "Back-up terugzetten",
  "jobs.builtin.BackupRestore.description":
    "Controleert een geüploade back-up, of zet deze klaar om bij de volgende herstart de gegevens van deze instantie te vervangen.",
  "jobs.builtin.InteractiveReleaseSearch.name": "Interactief zoeken",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "Doorzoekt indexers naar releases van één titel of van een ingevoerde zoekopdracht.",
  "jobs.builtin.ExternalImportWarmup.name": "Importbron lezen",
  "jobs.builtin.ExternalImportWarmup.description":
    "Leest vóór een import titels en instellingen uit Sonarr, Radarr of Prowlarr.",
  "jobs.builtin.Transcode.name": "Transcoderen",
  "jobs.builtin.Transcode.description":
    "Codeert één mediabestand opnieuw met een transcodeerprofiel.",
  "jobs.builtin.CustomJob.name": "Eigen taak",
  "jobs.builtin.CustomJob.description":
    "Een door de gebruiker gedefinieerd script volgens een eigen schema uitvoeren.",
  "jobs.builtinText.Manual_only": "Alleen handmatig",
  "jobs.builtinText.Every_2_hours": "Elke 2 uur",
  "jobs.builtinText.Every_6_hours": "Elke 6 uur",
  "jobs.builtinText.Every_8_hours": "Elke 8 uur",
  "jobs.builtinText.Every_12_hours": "Elke 12 uur",
  "jobs.builtinText.Every_24_hours": "Elke 24 uur",
  "jobs.builtinText.Every_15_minutes": "Elke 15 minuten",
  "jobs.builtinText.Every_hour": "Elk uur",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Dagelijks op de ingestelde lokale tijd",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Dynamische evaluatie voor Ontdekken met dagelijks vangnet",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Elke 30 minuten, 02:00–06:00 lokale tijd van de host",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Opnieuw geëvalueerd tijdens RSS-synchronisatie",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Per indexer getimed door de planner (doel: 15 minuten)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Op basis van het interval in de ondertitelinstellingen",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Openstaand artwork coderen. Nu uitvoeren negeert het nachtvenster. Wacht op openstaand artwork.",
  "providerConfig.Known_provider": "Bekende provider",
  "providerConfig.Base_URL": "Basis-URL",
  "providerConfig.API_Key": "API-sleutel",
  "providerConfig.API_key": "API-sleutel",
  "providerConfig.API_Path": "API-pad",
  "providerConfig.API_path": "API-pad",
  "providerConfig.Host": "Host",
  "providerConfig.Hostname": "Hostnaam",
  "providerConfig.Port": "Poort",
  "providerConfig.Username": "Gebruikersnaam",
  "providerConfig.Password": "Wachtwoord",
  "providerConfig.Category": "Categorie",
  "providerConfig.Categories": "Categorieën",
  "providerConfig.Tags": "Tags",
  "providerConfig.Priority": "Prioriteit",
  "providerConfig.Default": "Standaard",
  "providerConfig.Custom": "Aangepast",
  "providerConfig.None": "Geen",
  "providerConfig.Timeout": "Time-out",
  "providerConfig.Request_timeout": "Time-out voor verzoeken",
  "providerConfig.Use_SSL": "SSL gebruiken",
  "providerConfig.Verify_SSL": "SSL verifiëren",
  "providerConfig.Verify_SSL_certificate": "SSL-certificaat verifiëren",
  "providerConfig.URL_Base": "URL-basis",
  "providerConfig.URL_base": "URL-basis",
  "providerConfig.URL_Path": "URL-pad",
  "providerConfig.Download_directory": "Downloadmap",
  "providerConfig.Completed_directory": "Map voor voltooide downloads",
  "providerConfig.Polling_interval": "Pollinginterval",
  "providerConfig.Rate_limit": "Snelheidslimiet",
  "providerConfig.Search_limit": "Zoeklimiet",
  "providerConfig.Page_size": "Paginagrootte",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "RSS inschakelen",
  "providerConfig.Enable_search": "Zoeken inschakelen",
  "providerConfig.Seed_ratio": "Seedratio",
  "providerConfig.Seed_time": "Seedtijd",
  "providerConfig.Minimum_seeders": "Minimumaantal seeders",
  "providerConfig.about": "Over {{label}}",
  "providerConfig.browse": "{{label}} doorbladeren",
  "providerConfig.select": "{{label}} selecteren",
  "jobs.artworkWindow":
    "Dagelijks {{start}}–{{end}} lokale tijd van de host; nu op de host {{clock}}",
  "uiAttr.Replace_download": "Download vervangen",
  "uiAttr.Keep_current": "Huidige behouden",
  "uiAttr.Revoke_key": "Sleutel intrekken",
  "uiAttr.Cancel": "Annuleren",
  "uiAttr.All": "Alle",
  "uiAttr.Global": "Globaal",
  "uiAttr.Apply_update": "Update toepassen",
  "uiAttr.Uninstall": "Verwijderen",
  "uiAttr.Back": "Terug",
  "permissions.MANAGE_USERS": "Gebruikers beheren",
  "permissions.MANAGE_PERMISSIONS": "Rechten beheren",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Systeeminstellingen beheren",
  "permissions.MANAGE_CATALOG_SETTINGS": "Catalogusinstellingen beheren",
  "permissions.MANAGE_LISTS": "Lijsten beheren",
  "permissions.VIEW": "Bekijken",
  "permissions.MANAGE_TITLES": "Titels beheren",
  "permissions.RESOLVE_IMPORTS": "Imports afhandelen",
  "permissions.MANAGE_LIBRARY": "Bibliotheek beheren",
  "permissions.REQUEST": "Aanvragen",
  "permissions.AUTO_APPROVE_REQUESTS": "Aanvragen automatisch goedkeuren",
  "permissions.MANAGE_SUBTITLES": "Ondertitels beheren",
  "permissions.selectAll": "Alles selecteren",
  "permissions.unselectAll": "Alles deselecteren",
  "permissions.facet.MOVIE": "Film",
  "permissions.facet.SERIES": "Serie",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "Ingetrokken",
  "apiKeys.ui.Expired": "Verlopen",
  "apiKeys.ui.Policy_disabled": "Uitgeschakeld door beleid",
  "apiKeys.ui.Active": "Actief",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "Voer een naam in voor deze API-sleutel.",
  "apiKeys.ui.API_key_copied": "API-sleutel gekopieerd",
  "apiKeys.ui.Copy_API_key": "API-sleutel kopiëren",
  "apiKeys.ui.30_days": "30 dagen",
  "apiKeys.ui.90_days": "90 dagen",
  "apiKeys.ui.1_year": "1 jaar",
  "apiKeys.ui.Never": "Nooit",
  "apiKeys.ui.Creating": "Aanmaken…",
  "apiKeys.ui.Create_API_key": "API-sleutel maken",
  "apiKeys.ui.Revoking": "Intrekken…",
  "apiKeys.ui.Revoke": "Intrekken",
  "jobs.artworkWait.nightly":
    "Openstaand artwork coderen. Nu uitvoeren negeert het nachtvenster. Wacht op het nachtvenster.",
  "jobs.artworkWait.scan":
    "Openstaand artwork coderen. Nu uitvoeren negeert het nachtvenster. Wacht op bibliotheekscans.",
  "auth.mfaVerify": "Verifiëren",
  "auth.mfaVerifying": "Verifiëren",
  "oauth.authorizeClient": "{{name}} autoriseren",
  "oauth.authorizeIntegration": "Integratie autoriseren",
  "oauth.ui.ready": "gereed",
  "oauth.ui.exactCallback": "Exacte callback: {{url}}",
  "oauth.ui.editApplication": "{{name}} bewerken",
  "apiKeys.ui.Action": "Actie",
  "apiKeys.ui.Managed": "Beheerd",
  "apiKeys.ui.Actor": "Actor",
  "apiKeys.ui.Created": "Gemaakt",
  "apiKeys.ui.Last_used": "Laatst gebruikt",
  "apiKeys.ui.revokeDescription":
    "“{{label}}” werkt direct niet meer. Dit kan niet ongedaan worden gemaakt.",
  "routeError.serverStatusText":
    "De server gaf een fout ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Technische details",
  "routeError.retry": "Opnieuw proberen",
  "mediaFile.bitDepthValue": "{{depth}}-bit",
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
  "qualityProfile.moveQualityTierUp": "{{value}} omhoog verplaatsen",
  "qualityProfile.moveQualityTierDown": "{{value}} omlaag verplaatsen",
  "qualityProfile.dragQualityTier": "Sleep om {{value}} te verplaatsen",
  "qualityProfile.decidedBy": "Beslist door: {{step}}",
  "qualityProfile.cutoffScore": "Cutoff-score",
  "qualityProfile.cutoffScoreInfo":
    "Zodra het bestand op schijf deze score haalt, zoekt het profiel niet meer naar upgrades. Laat leeg voor geen cutoff-score.",
  "qualityProfile.cutoffScorePlaceholder": "Geen cutoff-score",
  "qualityProfile.decisionStepDrag": "Sleep om {{value}} te verplaatsen",
  "qualityProfile.decisionStepMoveUp": "{{value}} omhoog verplaatsen",
  "qualityProfile.decisionStepMoveDown": "{{value}} omlaag verplaatsen",
  "ruleOutput.lifecycle.add_tags": "Tags toevoegen",
  "ruleOutput.lifecycle.remove_tags": "Tags verwijderen",
  "ruleOutput.lifecycle.set_quality_profile": "Kwaliteitsprofiel wijzigen",
  "ruleOutput.lifecycle.monitor": "Monitoren",
  "ruleOutput.lifecycle.search": "Zoeken",
  "ruleOutput.lifecycle.fetch_subtitles": "Ondertitels ophalen",
  "ruleOutput.lifecycle.move_to_library": "Naar bibliotheek verplaatsen",
  "ruleOutput.lifecycle.move_to_root": "Naar hoofdmap verplaatsen",
  "ruleOutput.lifecycle.unmonitor": "Stoppen met monitoren",
  "ruleOutput.lifecycle.delete_files": "Bestanden verwijderen",
  "ruleOutput.lifecycle.delete_title": "Titel en bestanden verwijderen",
  "ruleOutput.lifecycle.notify": "Melden",
  "ruleOutput.lifecycle.monitor_season": "Seizoen monitoren",
  "ruleOutput.lifecycle.fetch_season_subtitles":
    "Ondertitels voor seizoen ophalen",
  "ruleOutput.lifecycle.unmonitor_season": "Stoppen met monitoren van seizoen",
  "ruleOutput.lifecycle.delete_season_files": "Seizoensbestanden verwijderen",
  "ruleOutput.lifecycle.notify_season": "Melden over seizoen",
  "ruleOutput.lifecycle.monitor_episode": "Aflevering monitoren",
  "ruleOutput.lifecycle.fetch_episode_subtitles":
    "Ondertitels voor aflevering ophalen",
  "ruleOutput.lifecycle.unmonitor_episode":
    "Stoppen met monitoren van aflevering",
  "ruleOutput.lifecycle.delete_episode_files":
    "Afleveringsbestanden verwijderen",
  "ruleOutput.lifecycle.notify_episode": "Melden over aflevering",
  "ruleSubject.lifecycle.title": "Titel",
  "ruleSubject.lifecycle.season": "Seizoen",
  "ruleSubject.lifecycle.episode": "Aflevering",
  "ruleOutput.lifecycle.notify.placeholder": "Meldingstekst",
  "ruleOutput.request.approve": "Goedkeuren",
  "ruleOutput.request.deny": "Afwijzen",
  "ruleOutput.request.manual": "Aanhouden voor beoordeling",
  "ruleOutput.request.set_quality_profile": "Kwaliteitsprofiel",
  "ruleOutput.request.set_lease_days": "Lease",
  "ruleOutput.request.set_lease_days.placeholder":
    "Dagen, of 0 om voor altijd te bewaren",
  "ruleOutput.request.set_monitor": "Monitoring",
  "ruleOutput.request.set_monitor_seasons": "Gemonitorde seizoenen",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Seizoensnummers, gescheiden door komma's",
  "ruleOutput.request.set_required_audio_languages": "Vereiste audiotalen",
  "ruleOutput.request.set_preferred_audio_languages": "Voorkeursaudiotalen",
  "ruleOutput.request.disable_quality_profiles":
    "Kwaliteitsprofielen uitschakelen",
  "ruleOutput.request.add_tags": "Tags toevoegen",
  "ruleOutput.request.notify": "Melden",
  "ruleOutput.request.mark_bad": "Bestand als slecht markeren",
  "ruleOutput.request.reject_report": "Melding afwijzen",
  "ruleOutput.request.notify.placeholder": "Meldingstekst",
  "ruleOutput.request.reasons": "Redencodes",
  "ruleOutput.request.reasons.placeholder": "Eén redencode per regel",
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
    "Ontvang meldingen over ophaalacties, imports en alles wat aandacht nodig heeft, waar je dat wilt. Diensten voeg je toe vanuit dit Plugins-paneel. Ook Jellyfin / Silo, Plex en Emby staan hier: je server vernieuwt na een import pas als je de plugin ervan uit dit paneel installeert, ook als hij al gekoppeld is onder Mediaservers.",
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
    "Verwijdert ook het filmbestand van {{names}}; de film blijft in de bibliotheek. Het bestand verdwijnt van de schijf.",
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
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Deze melding komt niet in aanmerking voor de gekozen actie.",
  "error.reason.MEDIA_RECYCLE_FAILED":
    "Het bestand kon niet worden verwijderd.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "De details zijn te lang. Gebruik maximaal 4096 tekens.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Beschrijf het probleem als de reden Iets anders is.",
  "error.reason.MEDIA_REASON_UNKNOWN": "Die meldingsreden wordt niet herkend.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Dit bestand heeft andere hardlinks, dus verwijderen zou geen ruimte vrijmaken. Markeer het in plaats daarvan als slecht.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Dit bestand is gehardlinkt aan de downloadkopie. Verwijder beide namen of annuleer.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Een gemeld bestand verwijderen wordt op dit platform niet ondersteund. Markeer het in plaats daarvan als slecht.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Dit item is een bestand dat als slecht is gemarkeerd voor de titel. Bevestig om het te herstellen en de markering op te heffen.",
  "settings.posterOverlays.pushItemSeasons": "Seizoensposters:",
  "settings.posterOverlays.pushItemEpisodes": "Afleveringsafbeeldingen:",
  "settings.posterOverlays.pushItemBadged": "{{count}} met aftelling",
  "settings.posterOverlays.pushItemUnsupported":
    "{{count}} niet ondersteund door de server",
  "settings.posterOverlays.pushItemSkipped": "{{count}} overgeslagen",
  "settings.posterOverlays.showDeletionDates":
    "Verwijderdatums uit de levenscyclus tonen",
  "settings.posterOverlays.showDeletionDatesHelp":
    "Titels, seizoenen en afleveringen die een levenscyclusregel binnenkort verwijdert, tonen een badge ‘vertrekt over N dagen’ op mediaservers waar het doorsturen van posters aan staat, en in Scryer. De overlays van de bibliotheek hoeven daarvoor niet aan te staan.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "Het Silo-API-adres moet een HTTP- of HTTPS-URL zijn zonder inloggegevens, query of fragment.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "Het Silo-API-adres antwoordde niet als Silo.",
  "settings.mediaServerSiloApiUrl": "Silo-API-adres",
  "settings.mediaServerSiloApiUrlHelp":
    "Voor een Jellyfin-verbinding die via Silo wordt geleverd: het eigen API-adres van Silo, dat Scryer gebruikt voor wat de API van Jellyfin niet kan, zoals het doorsturen van posteroverlays. Laat leeg voor Jellyfin.",
  "settings.mediaServerSiloDetected": "Silo gedetecteerd",
  "settings.posterOverlays.title": "Posteroverlays",
  "settings.posterOverlays.navTemplates": "Bibliotheektemplates",
  "settings.posterOverlays.navCollections": "Lijsten en collecties",
  "settings.posterOverlays.navSync": "Synchronisatie",
  "settings.posterOverlays.collectionsDescription":
    "Posters voor de lijsten die in Plex als collecties worden getoond. Kies op de pagina Lijsten welke lijsten collecties worden, en in welke volgorde.",
  "settings.posterOverlays.description":
    "Kwaliteitsbadges (resolutie, HDR, audio, editie) die op posters worden getekend op basis van de eigen mediabestanden van elke titel. Originelen blijven bewaard, en posters worden na imports en upgrades automatisch opnieuw opgebouwd.",
  "settings.posterOverlays.loadError":
    "De instellingen voor posteroverlays konden niet worden geladen.",
  "settings.posterOverlays.saveError":
    "De wijziging kon niet worden opgeslagen.",
  "settings.posterOverlays.revertError":
    "De posters konden niet worden teruggezet.",
  "settings.posterOverlays.validateError":
    "De template kon niet worden gecontroleerd.",
  "settings.posterOverlays.statusTitle": "Status",
  "settings.posterOverlays.counts":
    "{{rendered}} van {{total}} posters in ingeschakelde bibliotheken hebben overlays.",
  "settings.posterOverlays.failedCount":
    "{{count}} konden niet worden getekend.",
  "settings.posterOverlays.noArtworkCount":
    "{{count}} hebben nog geen posterafbeelding om op te tekenen; ze worden getekend zodra de metadata een poster levert.",
  "settings.posterOverlays.rebuild": "Nu opnieuw opbouwen",
  "settings.posterOverlays.rebuildQueued":
    "Opnieuw opbouwen van overlays gestart. Ongewijzigde posters worden overgeslagen.",
  "settings.posterOverlays.passRunning":
    "Opnieuw opbouwen: {{processed}} van {{total}} titels gecontroleerd, {{rendered}} opnieuw getekend.",
  "settings.posterOverlays.passQueued":
    "Opnieuw opbouwen staat in de wachtrij.",
  "settings.posterOverlays.pushTitle": "Mediaservers",
  "settings.posterOverlays.pushHelp":
    "Stuurt elke poster met overlay door naar het item waaraan de titel op de server is gekoppeld. Plex-posters worden vergrendeld, en Plex wordt met rust gelaten tijdens de geplande onderhoudsuren. Een Jellyfin-verbinding die als Silo is herkend, krijgt de posters via de eigen API van Silo. Een poster die je daarna op de server wijzigt, blijft ongemoeid. Als je een server uitzet, krijgt die elke poster zonder overlay terug.",
  "settings.posterOverlays.pushFor": "Posters doorsturen naar {{server}}",
  "settings.posterOverlays.pushOn":
    "Posters worden doorgestuurd naar {{server}}.",
  "settings.posterOverlays.pushOff":
    "De posters zonder overlay worden teruggezet in {{server}}.",
  "settings.posterOverlays.pushCounts": "{{count}} actueel",
  "settings.posterOverlays.pushChangedCount":
    "{{count}} daar gewijzigd en ongemoeid gelaten",
  "settings.posterOverlays.pushFailedCount": "{{count}} mislukt",
  "settings.posterOverlays.pushUnavailable":
    "Niet bereikbaar: de verbinding staat uit of heeft geen inloggegevens.",
  "settings.posterOverlays.pushSilo": "Silo",
  "settings.posterOverlays.pushNoServers":
    "Nog geen verbindingen met mediaservers. Voeg er een toe onder Mediaservers.",
  "settings.posterOverlays.pushLoadError":
    "De mediaservers konden niet worden geladen.",
  "settings.posterOverlays.refusal.unavailable":
    "Posteroverlays zijn niet beschikbaar op deze server.",
  "settings.posterOverlays.refusal.reconcileIntervalTooShort":
    "Tussen twee volledige controles moet minstens 15 minuten zitten.",
  "settings.posterOverlays.refusal.templateNameEmpty":
    "Geef de template een naam.",
  "settings.posterOverlays.refusal.previewFacetUnknown":
    "Voorbeeldposters komen uit film-, serie- of animebibliotheken.",
  "settings.posterOverlays.refusal.pushProviderUnsupported":
    "Naar dit soort server kunnen geen posters worden doorgestuurd.",
  "settings.posterOverlays.refusal.pushFormatUnsupported":
    "De server accepteert geen posters in dit afbeeldingsformaat.",
  "settings.posterOverlays.refusal.pushImageTooLarge":
    "De poster bleef na verkleinen te groot om door te sturen.",
  "settings.posterOverlays.refusal.plexCollectionsUnavailable":
    "Plex-collecties zijn niet beschikbaar op deze server.",
  "settings.posterOverlays.refusal.collectionListNotPublic":
    "Alleen openbare lijsten kunnen in Plex als collectie worden getoond.",
  "settings.posterOverlays.refusal.collectionNotShown":
    "Toon deze lijst eerst in Plex als collectie.",
  "settings.posterOverlays.refusal.collectionProviderNotShown":
    "Geen enkele lijst van deze provider wordt in Plex getoond.",
  "settings.posterOverlays.refusal.collectionColourInvalid":
    "Gebruik een kleur in de vorm #rrggbb.",
  "settings.posterOverlays.refusal.collectionTextTooLong":
    "Het label mag hoogstens 60 tekens lang zijn.",
  "settings.posterOverlays.refusal.collectionLogoTooLarge":
    "Het logo mag hoogstens 2 MB groot zijn.",
  "settings.posterOverlays.refusal.collectionLogoUnsupported":
    "Logo’s kunnen PNG-, JPEG- of WebP-afbeeldingen zijn.",
  "settings.posterOverlays.refusal.collectionLogoSourceUnknown":
    "Het logo moet van de provider of uit een upload komen, of worden weggelaten.",
  "settings.posterOverlays.revertAll": "Alles terugzetten naar originelen",
  "settings.posterOverlays.revertConfirmTitle": "Alle posters terugzetten?",
  "settings.posterOverlays.revertConfirm":
    "Overlays worden in elke bibliotheek uitgezet en elke poster wordt weer vanuit het origineel geleverd. Getekende overlays worden verwijderd; originelen blijven bewaard.",
  "settings.posterOverlays.reverted":
    "{{count}} posters teruggezet naar hun originelen.",
  "settings.posterOverlays.librariesTitle": "Bibliotheken",
  "settings.posterOverlays.library": "Bibliotheek",
  "settings.posterOverlays.template": "Template",
  "settings.posterOverlays.enabled": "Ingeschakeld",
  "settings.posterOverlays.enableFor": "Posteroverlays voor {{library}}",
  "settings.posterOverlays.builtinTemplate": "Ingebouwd",
  "settings.posterOverlays.countdownTitle": "Verwijderaftelling",
  "settings.posterOverlays.countdownTemplate": "Aftel-template",
  "settings.posterOverlays.countdownTemplateHelp": "Tekent de badge die aangeeft wanneer een titel verdwijnt, op posters in Scryer en op mediaservers. Afleveringskaarten houden de ingebouwde badge van één regel.",
  "settings.posterOverlays.countdownStyle.cornerRibbon": "Hoeklint rechtsboven",
  "settings.posterOverlays.countdownStyle.cornerRibbonLeft": "Hoeklint linksboven",
  "settings.posterOverlays.countdownStyle.flag": "Vlag",
  "settings.posterOverlays.countdownStyle.bookmark": "Bladwijzer",
  "settings.posterOverlays.countdownStyle.badge": "Badge",
  "settings.posterOverlays.newCountdownTemplate": "Nieuwe aftel-template",
  "settings.posterOverlays.refusal.countdownTemplateUnknown": "Die aftel-template bestaat niet meer. Kies een andere.",
  "settings.posterOverlays.renderingTitle": "Weergave",
  "settings.posterOverlays.reconcileHours": "Vangnetcontrole (uren)",
  "settings.posterOverlays.reconcileHelp":
    "Hoe vaak elke poster opnieuw wordt gecontroleerd op gemiste wijzigingen en nieuwe afbeeldingen. Controles draaien alleen 's nachts, tussen 3 en 9 uur.",
  "settings.posterOverlays.settingsSaved": "Overlay-instellingen opgeslagen.",
  "settings.posterOverlays.settingsInvalid":
    "Vul voor beide instellingen een getal in.",
  "settings.posterOverlays.templatesTitle": "Templates",
  "settings.posterOverlays.newTemplate": "Nieuwe template",
  "settings.posterOverlays.noTemplates":
    "Geen eigen templates. Bibliotheken gebruiken de ingebouwde template.",
  "settings.posterOverlays.templateName": "Naam",
  "settings.posterOverlays.templateNameRequired": "Geef de template een naam.",
  "settings.posterOverlays.templateSvg": "SVG",
  "settings.posterOverlays.templateHelp":
    "Templateformaat versie {{version}}. Velden: {{fields}}.",
  "settings.posterOverlays.validate": "Template controleren",
  "settings.posterOverlays.addBadge": "Badge toevoegen",
  "settings.posterOverlays.badges": "Badges",
  "settings.posterOverlays.noBadges":
    "Nog geen badges. Voeg er hierboven een toe.",
  "settings.posterOverlays.removeBadge": "Badge verwijderen",
  "settings.posterOverlays.badgeKindResolution": "Resolutie",
  "settings.posterOverlays.badgeKindHdr": "HDR",
  "settings.posterOverlays.badgeKindAudio": "Geluid",
  "settings.posterOverlays.badgeKindEdition": "Editie",
  "settings.posterOverlays.badgeKindStatus": "Seriestatus",
  "settings.posterOverlays.badgeKindRatings": "Beoordelingen",
  "settings.posterOverlays.ratingSources": "Bronnen",
  "settings.posterOverlays.ratingSourcesNone": "Bronnen kiezen",
  "settings.posterOverlays.ratingsHelp":
    "Elke bron krijgt een tegel met zijn logo en score. Tegels voor bronnen waarvan een titel geen score heeft, vallen weg en de rest schuift aan. Het voorbeeld toont de scores van de voorbeeldtitel.",
  "settings.posterOverlays.ratingLayout": "Logo",
  "settings.posterOverlays.ratingLayoutAbove": "Boven de score",
  "settings.posterOverlays.ratingLayoutBeside": "Naast de score",
  "settings.posterOverlays.stackDirection": "Stapelen",
  "settings.posterOverlays.stackDown": "Naar beneden",
  "settings.posterOverlays.stackUp": "Naar boven",
  "settings.posterOverlays.stackRight": "Naar rechts",
  "settings.posterOverlays.stackLeft": "Naar links",
  "settings.posterOverlays.stackGap": "Tussenruimte",
  "settings.posterOverlays.textFit": "Tekstpassing",
  "settings.posterOverlays.textFitOff": "Vaste grootte",
  "settings.posterOverlays.textFitShrink": "Verkleinen tot het past",
  "settings.posterOverlays.textFitWrap": "Afbreken, tot {{lines}} regels",
  "settings.posterOverlays.formatLogos": "Formaatlogo’s tonen",
  "settings.posterOverlays.formatLogosHelp":
    "Tekent Dolby Vision, HDR10+, HDR, Dolby Atmos, TrueHD, Digital Plus, DTS-HD en IMAX als hun logo’s, op tekstgrootte. Andere waarden blijven tekst.",
  "settings.posterOverlays.badgeKindCodec": "Videocodec",
  "settings.posterOverlays.badgeKindSource": "Bron",
  "settings.posterOverlays.badgeKindCountdown": "Aftelling tot verwijdering",
  "settings.posterOverlays.countdownToday": "Vertrekt vandaag",
  "settings.posterOverlays.countdownTomorrow": "Vertrekt morgen",
  "settings.posterOverlays.countdownInDays": "Vertrekt over {{count}} dagen",
  "settings.posterOverlays.previewOn": "Voorbeeld op een poster uit",
  "settings.posterOverlays.previewOnMovies": "Films",
  "settings.posterOverlays.previewOnSeries": "Series",
  "settings.posterOverlays.previewOnAnime": "Anime",
  "settings.posterOverlays.previewShuffle": "Willekeurig",
  "settings.posterOverlays.previewLibraryPosterTitle":
    "Getoond op {{title}} uit je bibliotheek.",
  "settings.posterOverlays.previewCatalogPosterTitle":
    "Getoond over de kleine bibliotheekposter van {{title}}; de echte weergave gebruikt de poster op volle grootte.",
  "settings.posterOverlays.badgeKindCustom": "Tekst",
  "settings.posterOverlays.badgeText": "Tekst",
  "settings.posterOverlays.badgeTextHelp":
    "Vaste tekst en veldplaatshouders, bijvoorbeeld {{example}}.",
  "settings.posterOverlays.showWhen": "Tonen als",
  "settings.posterOverlays.hideWhen": "Verbergen als",
  "settings.posterOverlays.conditionHelp":
    "De badge verschijnt voor de waarden die onder Tonen als zijn aangevinkt, behalve die onder Verbergen als. Verbergen gaat voor.",
  "settings.posterOverlays.conditionTextOnly":
    "Deze voorwaarden gebruiken syntaxis die de keuzelijsten niet kunnen tonen, dus ze worden als tekst bewerkt: een veld (het heeft een waarde), veld=a|b of veld!=a|b, met ; tussen de clausules.",
  "settings.posterOverlays.conditionField": "Tonen voor",
  "settings.posterOverlays.conditionFieldNone": "Altijd (geen voorwaarde)",
  "settings.posterOverlays.conditionAll": "Alle",
  "settings.posterOverlays.conditionNever": "Nooit",
  "settings.posterOverlays.editionValuesHelp":
    "Editienamen, gescheiden door komma’s, bijvoorbeeld Director's Cut, Extended. Laat Tonen als leeg om voor elke editie te tonen. Verbergen gaat voor.",
  "settings.posterOverlays.positionX": "X",
  "settings.posterOverlays.positionY": "Y",
  "settings.posterOverlays.width": "Breedte",
  "settings.posterOverlays.height": "Hoogte",
  "settings.posterOverlays.fontSize": "Lettergrootte",
  "settings.posterOverlays.letterSpacing": "Letterafstand",
  "settings.posterOverlays.cornerRadius": "Hoekradius",
  "settings.posterOverlays.backgroundOpacity": "Dekking van de achtergrond (%)",
  "settings.posterOverlays.textColor": "Tekstkleur",
  "settings.posterOverlays.backgroundColor": "Achtergrondkleur",
  "settings.posterOverlays.textAlign": "Tekstuitlijning",
  "settings.posterOverlays.alignLeft": "Links",
  "settings.posterOverlays.alignCenter": "Midden",
  "settings.posterOverlays.alignRight": "Rechts",
  "settings.posterOverlays.coordinatesHelp":
    "Posities en groottes liggen op een raster van {{width}} x {{height}} dat met elke poster meeschaalt. Sleep een badge in het voorbeeld om hem te verplaatsen.",
  "settings.posterOverlays.editAsSvg": "Bewerken als SVG",
  "settings.posterOverlays.unsupportedTemplate":
    "Deze template gebruikt SVG die de visuele editor niet kan tonen, dus hij kan alleen hieronder als SVG worden bewerkt.",
  "settings.posterOverlays.resetToBuiltin":
    "Opnieuw beginnen vanaf de ingebouwde template",
  "settings.posterOverlays.preview": "Voorbeeld",
  "settings.posterOverlays.previewRendering": "Voorbeeld wordt getekend",
  "settings.posterOverlays.previewLibraryPoster":
    "Getoond op een poster uit je bibliotheek.",
  "settings.posterOverlays.previewPlaceholder":
    "Getoond op een plaatshouder: nog geen getekende poster uit dit soort bibliotheek.",
  "settings.posterOverlays.previewError":
    "Het voorbeeld kon niet worden getekend.",
  "settings.posterOverlays.sampleTitle": "Voorbeeldwaarden",
  "settings.posterOverlays.sampleChannels": "Kanalen",
  "settings.posterOverlays.sampleNone": "Geen",
  "settings.posterOverlays.sampleEditionDefault": "Regisseursversie",
  "settings.posterOverlays.templateValid": "De template is geldig.",
  "settings.posterOverlays.deleteTemplateTitle": "Template verwijderen?",
  "settings.posterOverlays.deleteTemplateConfirm":
    "Bibliotheken die ‘{{name}}’ gebruiken, schakelen over op de ingebouwde template en hun posters worden opnieuw opgebouwd.",
  "lists.plexCollection.heading": "Plex-collectie",
  "lists.plexCollection.toggle": "Deze lijst in Plex als collectie tonen",
  "lists.plexCollection.help":
    "De collectie krijgt de naam van de lijst. Titels komen erin zolang ze op de lijst staan en gaan eruit wanneer ze eraf vallen. Collecties die je zelf in Plex hebt gemaakt, worden nooit gewijzigd.",
  "lists.plexCollection.status":
    "{{pushed}} Plex-items zitten in de collectie, van {{titles}} titels op de lijst.",
  "lists.plexCollection.failed":
    "{{count}} items konden niet worden bijgewerkt: {{error}}",
  "lists.plexCollection.syncNow": "Plex-collecties nu synchroniseren",
  "lists.plexCollection.syncQueued":
    "Synchronisatie van Plex-collecties gestart.",
  "lists.plexCollection.saveFailed":
    "De instelling voor de Plex-collectie kon niet worden gewijzigd.",
  "lists.plexCollection.syncFailed":
    "De synchronisatie van Plex-collecties kon niet worden gestart.",
  "lists.plexCollection.sortTitle":
    "Wordt in Plex gesorteerd als {{sortTitle}}",
  "lists.plexCollection.order": "Volgorde van collecties",
  "lists.plexCollection.orderTitle": "Volgorde van Plex-collecties",
  "lists.plexCollection.orderHelp":
    "Elke provider heeft een blok nummers, van !1000_ tot !9000_, en zijn lijsten worden daarbinnen gesorteerd. Een verplaatste lijst blijft in het blok van zijn provider; een verplaatste provider verplaatst zijn hele blok. Wijzigingen in Plex worden vervangen zodra de volgorde hier weer verandert.",
  "lists.plexCollection.orderEmpty":
    "Er worden nog geen lijsten in Plex als collectie getoond.",
  "lists.plexCollection.moveUp": "Omhoog",
  "lists.plexCollection.moveDown": "Omlaag",
  "lists.plexCollection.moveFailed":
    "De volgorde van de collecties kon niet worden gewijzigd.",
  "settings.collectionPosters.title": "Collectieposters",
  "settings.collectionPosters.list": "Lijst",
  "settings.collectionPosters.poster": "Poster",
  "settings.collectionPosters.on": "Aan",
  "settings.collectionPosters.off": "Uit",
  "settings.collectionPosters.help":
    "Posters die Scryer tekent voor de lijsten die in Plex als collecties worden getoond: het logo van de provider op een kleur naar keuze, met de naam van de lijst of een korter label. Scryer uploadt een poster alleen opnieuw als je hier het ontwerp wijzigt; een in Plex gewijzigde poster blijft tot dan ongemoeid.",
  "settings.collectionPosters.empty":
    "Er worden nog geen lijsten in Plex als collectie getoond. Zet er een aan vanuit de lijst zelf op de pagina Lijsten.",
  "settings.collectionPosters.enabled": "Poster van deze collectie tekenen",
  "settings.collectionPosters.background": "Achtergrond",
  "settings.collectionPosters.label": "Label",
  "settings.collectionPosters.labelHelp":
    "Laat leeg om de naam van de lijst te tonen.",
  "settings.collectionPosters.logoSource": "Logo",
  "settings.collectionPosters.logoSource.provider": "Logo van de provider",
  "settings.collectionPosters.logoSource.custom": "Mijn afbeelding",
  "settings.collectionPosters.logoSource.none": "Geen",
  "settings.collectionPosters.logoUpload": "Afbeelding uploaden",
  "settings.collectionPosters.logoReplace": "Afbeelding vervangen",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG of WebP tot 2 MB, geschaald zodat het boven het label past. Een transparante achtergrond ziet er het best uit.",
  "settings.collectionPosters.logoMissing":
    "Nog geen afbeelding geüpload: PNG, JPEG of WebP tot 2 MB. Tot dan wordt er geen logo getekend.",
  "settings.collectionPosters.logoTooLarge":
    "Die afbeelding is groter dan 2 MB.",
  "settings.collectionPosters.logoUploaded":
    "Afbeelding geüpload; sla de poster op om haar te gebruiken.",
  "settings.collectionPosters.logoUploadFailed":
    "De afbeelding kon niet worden geüpload.",
  "settings.collectionPosters.noLogo":
    "Scryer heeft geen logo voor deze provider.",
  "settings.collectionPosters.resetColour": "Kleur van de provider",
  "settings.collectionPosters.save": "Poster opslaan",
  "settings.collectionPosters.saved":
    "Poster opgeslagen; hij komt bij de volgende collectiesynchronisatie in Plex.",
  "settings.collectionPosters.saveFailed":
    "De poster kon niet worden opgeslagen.",
  "settings.collectionPosters.previewAlt": "Postervoorbeeld voor {{name}}",
  "filterBuilder.matchAria": "Hoe beoordelingsvoorwaarden worden gecombineerd",
  "filterBuilder.matchAll": "Alle",
  "filterBuilder.matchAny": "Een of meer",
  "filterBuilder.exclude": "Uitsluiten",
  "filterBuilder.not": "Niet",
  "filterBuilder.search": "Zoeken...",
  "filterBuilder.any": "Alle",
  "filterBuilder.excludeAria": "{{label}} uitsluiten",
  "filterBuilder.nothingExcluded": "Niets uitgesloten",
  "filterBuilder.chipInclude": "Klik om op te nemen",
  "filterBuilder.chipIncluded": "Opgenomen; klik om uit te sluiten",
  "filterBuilder.chipExcluded": "Uitgesloten; klik om te wissen",
  "filterBuilder.legendInclude": "Opnemen",
  "filterBuilder.legendExclude": "Uitsluiten",
  "filterBuilder.legendCycle": "Klik opnieuw om te wisselen",
  "filterBuilder.removeCondition": "Voorwaarde verwijderen",
  "filterBuilder.atLeast": "minstens",
  "filterBuilder.atMost": "hoogstens",
  "filterBuilder.exactly": "precies",
  "filterBuilder.between": "tussen",
  "filterBuilder.inNext": "in de komende",
  "filterBuilder.inLast": "in de afgelopen",
  "filterBuilder.notInNext": "niet in de komende",
  "filterBuilder.notInLast": "niet in de afgelopen",
  "filterBuilder.before": "vóór",
  "filterBuilder.after": "na",
  "filterBuilder.contains": "bevat",
  "filterBuilder.doesNotContain": "bevat niet",
  "filterBuilder.startsWith": "begint met",
  "filterBuilder.doesNotStartWith": "begint niet met",
  "filterBuilder.endsWith": "eindigt op",
  "filterBuilder.doesNotEndWith": "eindigt niet op",
  "filterBuilder.is": "is",
  "filterBuilder.isNot": "is niet",
  "filterBuilder.operatorAria": "Vergelijking",
  "filterBuilder.fieldAria": "Veld",
  "filterBuilder.value": "Waarde",
  "filterBuilder.maximum": "Bovengrens",
  "filterBuilder.to": "tot",
  "filterBuilder.and": "en",
  "filterBuilder.days": "dagen",
  "filterBuilder.dayCount": "Aantal dagen",
  "filterBuilder.date": "Datum",
  "filterBuilder.endDate": "Einddatum",
  "filterBuilder.minimumVotes": "Minimum aantal stemmen toevoegen",
  "filterBuilder.minimumVotesAria": "Minimum aantal stemmen",
  "filterBuilder.votesSuffix": "stemmen of meer",
  "filterBuilder.removeMinimumVotes": "Minimum aantal stemmen verwijderen",
  "filterBuilder.unitMinutes": "min",
  "filterBuilder.yes": "Ja",
  "filterBuilder.no": "Nee",
  "title.catalogFilters.sectionRatings": "Beoordelingen",
  "title.catalogFilters.ratingSource": "Bron van beoordeling",
  "title.catalogFilters.addRating": "Beoordeling toevoegen",
  "title.catalogFilters.hideUnrated":
    "Titels zonder deze beoordelingen verbergen",
  "title.catalogFilters.legacyMinimumRating": "Minimale beoordeling {{value}}",
  "title.catalogFilters.sectionAbout": "Over de titel",
  "title.catalogFilters.originalLanguage": "Oorspronkelijke taal",
  "title.catalogFilters.country": "Land",
  "title.catalogFilters.studio": "Studio",
  "title.catalogFilters.network": "Zender",
  "title.catalogFilters.ageRating": "Classificatie",
  "title.catalogFilters.sectionDates": "Datums",
  "title.catalogFilters.addDate": "Datum toevoegen",
  "title.catalogFilters.dateRelease": "Uitgave",
  "title.catalogFilters.dateDigitalRelease": "Digitale uitgave",
  "title.catalogFilters.dateFirstAired": "Eerste uitzending",
  "title.catalogFilters.dateEpisodeAired": "Aflevering uitgezonden",
  "title.catalogFilters.dateAdded": "Toegevoegd",
  "title.catalogFilters.sectionFiles": "Bestanden",
  "title.catalogFilters.resolution": "Resolutie",
  "title.catalogFilters.hdrFormat": "HDR-formaat",
  "title.catalogFilters.audioCodec": "Audiocodec",
  "title.catalogFilters.sectionLibrary": "In mijn bibliotheek",
  "title.catalogFilters.qualityProfile": "Kwaliteitsprofiel",
  "title.catalogFilters.minimumAvailability": "Minimale beschikbaarheid",
  "title.catalogFilters.seasonsMonitored": "Bewaakte seizoenen",
  "title.catalogFilters.episodesMonitored": "Bewaakte afleveringen",
  "title.catalogFilters.monitoredAll": "Alle",
  "title.catalogFilters.monitoredSome": "Sommige",
  "title.catalogFilters.monitoredNone": "Geen",
  "title.catalogFilters.hasMissingSeason": "Seizoen ontbreekt",
  "title.catalogFilters.releaseGroup": "Releasegroep",
  "title.catalogFilters.sectionNumbers": "Groottes en aantallen",
  "title.catalogFilters.addNumber": "Grootte of aantal toevoegen",
  "title.catalogFilters.sizeOnDisk": "Grootte op schijf",
  "title.catalogFilters.averageEpisodeSize": "Gemiddelde afleveringsgrootte",
  "title.catalogFilters.seasonCount": "Aantal seizoenen",
  "title.catalogFilters.episodeProgress": "Afleveringen op schijf",
  "title.catalogFilters.runtime": "Speelduur",
  "title.catalogFilters.sectionText": "Tekst",
  "title.catalogFilters.addText": "Tekst toevoegen",
  "title.catalogFilters.textTitle": "Titel",
  "title.catalogFilters.textPath": "Pad",
  "title.catalogFilters.textFileName": "Bestandsnaam",
  "savedFilters.mine": "Mijn opgeslagen filters",
  "savedFilters.manage": "Beheren",
  "savedFilters.loadFailed": "Opgeslagen filters konden niet worden geladen.",
  "savedFilters.none": "Geen opgeslagen filter",
  "savedFilters.defaultMarker": "Standaard",
  "savedFilters.save": "Filter opslaan",
  "savedFilters.saveTitle": "Deze filters opslaan",
  "savedFilters.saveHint":
    "Alleen jij ziet je opgeslagen filters, op elk apparaat waarop je inlogt.",
  "savedFilters.namePlaceholder": "Filternaam",
  "savedFilters.openWithThis": "Deze catalogus met deze filters openen",
  "savedFilters.keepView": "Huidige weergave en sortering behouden",
  "savedFilters.unsaved": "Deze filters hebben niet-opgeslagen wijzigingen.",
  "savedFilters.update": "Bijwerken",
  "savedFilters.saveAsNew": "Opslaan als nieuw",
  "savedFilters.revert": "Terugzetten",
  "savedFilters.saveFailed": "Het filter kon niet worden opgeslagen.",
  "savedFilters.title": "Opgeslagen filters",
  "savedFilters.description":
    "Filters die je op een willekeurige pagina hebt opgeslagen. Elk filter werkt op elke pagina die de voorwaarden kan gebruiken. Alleen jij ziet ze.",
  "savedFilters.restoreLast":
    "Als een catalogus geen standaardfilter heeft, deze openen met de laatst gebruikte filters en sortering",
  "savedFilters.restoreFailed": "De instelling kon niet worden opgeslagen.",
  "savedFilters.conditionCount": "Voorwaarden: {{count}}",
  "savedFilters.noConditions": "Geen voorwaarden",
  "savedFilters.keepsView": "Behoudt weergave en sortering",
  "savedFilters.rename": "Naam wijzigen",
  "savedFilters.renameAria": "Naam van opgeslagen filter",
  "savedFilters.confirmDelete": "Filter verwijderen",
  "savedFilters.defaultFailed":
    "Het standaardfilter kon niet worden gewijzigd.",
  "savedFilters.deleteFailed": "Het filter kon niet worden verwijderd.",
  "savedFilters.empty":
    "Je hebt nog geen opgeslagen filters. Sla er een op vanuit het filterpaneel van een willekeurige pagina.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Dit filter heeft meer voorwaarden of waarden dan één filter toestaat.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Een filterwaarde is te lang.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Kies een beoordelingsbron uit de lijst.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Controleer de getallen in dit filter: elk heeft een waarde nodig, geen mag negatief zijn en een bereik moet van laag naar hoog lopen.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Controleer de datums in dit filter: elk heeft een geldige datum of een aantal dagen nodig en een bereik moet van vroeger naar later lopen.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Voer een naam in voor het opgeslagen filter.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "De naam van het opgeslagen filter is te lang.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Je hebt hier al een opgeslagen filter met deze naam.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Je hebt hier het maximale aantal opgeslagen filters bereikt. Verwijder er een om een ander op te slaan.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Dat opgeslagen filter bestaat niet meer.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Dit filter is te groot om op te slaan.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Dit filter kon niet worden opgeslagen omdat de inhoud ongeldig is.",
  "filterBuilder.listIncomplete":
    "Deze lijst is onvolledig: alleen de eerste 2.000 waarden worden getoond.",
  "title.catalogFilters.unknownProfile": "Onbekend profiel",
  "savedFilters.unreadable":
    "Opgeslagen door een nieuwere versie van Scryer; kan hier niet worden toegepast.",
  "discovery.originalTitle": "Originele titel",
  "savedFilters.openDiscoverWithThis": "Ontdekken met deze filters openen",
  "pageFilters.button": "Filters",
  "pageFilters.clearAll": "Alles wissen",
  "pageFilters.sectionItem": "Item",
  "pageFilters.itemType": "Itemtype",
  "pageFilters.itemMovie": "Film",
  "pageFilters.itemEpisode": "Aflevering",
  "pageFilters.itemSpecial": "Special",
  "pageFilters.sectionEntry": "Vermelding",
  "pageFilters.entryKind": "Soort vermelding",
  "pageFilters.kindSeriesPremiere": "Seriepremière",
  "pageFilters.kindSeasonPremiere": "Seizoenspremière",
  "pageFilters.kindSeasonFinale": "Seizoensfinale",
  "pageFilters.kindSpecial": "Special",
  "pageFilters.episodeTitle": "Afleveringstitel",
  "pageFilters.sectionEvent": "Gebeurtenis",
  "pageFilters.startedBy": "Gestart door",
  "pageFilters.actorUser": "Gebruiker",
  "pageFilters.actorAnonymous": "Anoniem",
  "pageFilters.actorSystem": "Systeem",
  "pageFilters.eventTime": "Tijdstip van gebeurtenis",
  "pageFilters.addEventTime": "Tijdstip van gebeurtenis toevoegen",
  "savedFilters.openPageWithThis": "Deze pagina met deze filters openen",
  "savedFilters.notApplicable":
    "Dit filter omvat alleen mediatypen die je hier niet ziet.",
  "error.reason.INTERFACE_FILTER_BLANK": "Filteritems mogen niet leeg zijn.",
  "title.catalogFilters.minimumAge": "Minimumleeftijd",
  "title.catalogFilters.certificationLevel": "Classificatieniveau",
  "unit.years": "jaar",
  "filterBuilder.choose": "Kiezen",
  "savedFilters.skippedHere": "Voorwaarden die hier niet gelden: {{count}}",
  "savedFilters.savedOn": "Opgeslagen op {{page}}",
  "savedFilters.defaultFor": "Standaard op:",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Deze titel heeft dat kwaliteitsprofiel niet, of het staat uit voor deze titel.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "De bestemming van het bestand wordt al bewaard voor een ander kwaliteitsprofiel van deze titel, dus deze download wacht op een handmatige import.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "Het bibliotheekbestand dat vervangen zou worden, wordt bewaard voor een ander kwaliteitsprofiel van deze titel en is daarom op zijn plaats gelaten.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "Dat hoort bij een ander kwaliteitsprofiel van deze titel. Laad de pagina opnieuw en probeer het nog eens.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Dat gezochte item hoort bij een andere titel. Laad de pagina opnieuw en probeer het nog eens.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Dit kwaliteitsprofiel kan niet worden verwijderd, omdat een bibliotheek het naast haar hoofdkwaliteitsprofiel toevoegt of een titel er bestanden voor bewaart.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Deze zoekopdracht kan geen kwaliteitsprofiel kiezen. Gebruik in plaats daarvan interactief zoeken.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "De template voor hernoemen zet {quality_profile}, of de optionele groep die het bevat, direct na een punt. Zet er in plaats daarvan een spatie of streepje voor.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Deze bibliotheek voegt kwaliteitsprofielen toe, dus de template voor hernoemen moet {quality_profile} bevatten. Voeg het token toe aan de template en sla opnieuw op.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Deze bestanden horen bij verschillende kwaliteitsprofielen van de titel, dus er kan geen primair bestand uit worden gekozen.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "Het samenvoegen zou bestanden meebrengen van een kwaliteitsprofiel dat de bibliotheek van de doeltitel niet toevoegt. Voeg dat kwaliteitsprofiel eerst toe aan de doelbibliotheek.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Een ander bestand op de schijf heeft al de naam die dit bestand onder dat kwaliteitsprofiel zou krijgen.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "Het bestand veranderde tijdens het verplaatsen, dus er is niets verplaatst. Probeer het opnieuw.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Deze titel heeft dat kwaliteitsprofiel niet, of het staat uit voor deze titel.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Het hernoemen van het bestand is mislukt. Het bestand is gebleven zoals het was.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "Er kon geen naam voor het bestand onder dat kwaliteitsprofiel worden gepland. Controleer de template voor hernoemen van de bibliotheek.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "Het bestand hoort al bij dat kwaliteitsprofiel.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Dat kwaliteitsprofiel bewaart zijn bestanden in een andere rootmap, en bestanden daarheen verplaatsen wordt nog niet ondersteund.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Dit bestand wordt gedeeld met een gekoppelde film van een andere titel, dus het kan niet naar een ander kwaliteitsprofiel.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Deze bibliotheek voegt dat kwaliteitsprofiel al toe.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "Dat kwaliteitsprofiel is niet gevonden. Laad de pagina opnieuw en probeer het nog eens.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "De bibliotheek kon niet worden gevonden.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "Het hoofdkwaliteitsprofiel kan hier niet worden gewijzigd.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "Het vervangende bestand hoort bij een ander kwaliteitsprofiel dan het bestand dat het zou vervangen.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "Dat is al het hoofdkwaliteitsprofiel van de bibliotheek. Kies een ander.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "De bestanden van elk kwaliteitsprofiel staan in de map van de titel, dus de template voor hernoemen moet {quality_profile} bevatten om ze eigen namen te geven. Voeg het token toe aan de template en probeer het opnieuw.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Bestanden van een kwaliteitsprofiel in een andere rootmap bewaren is nog niet beschikbaar.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND":
    "De titel kon niet worden gevonden.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "De bibliotheek van de titel voegt dit kwaliteitsprofiel niet toe.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "De titel gebruikt een ander kwaliteitsprofiel in plaats van dit.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Er zijn te veel titels geselecteerd om in één keer te wijzigen. Selecteer minder titels en probeer het nog eens.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Dat kwaliteitsprofiel is niet toegevoegd aan de bibliotheek van deze titel. Laad de pagina opnieuw en probeer het nog eens.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Dat kwaliteitsprofiel bestaat niet meer.",
  "qualityProfiles.addedFallback": "Extra kwaliteitsprofiel",
  "qualityProfiles.mainFallback": "Hoofdkwaliteitsprofiel",
  "qualityProfiles.wanted": "Gezocht",
  "qualityProfiles.noFileYet": "Nog geen bestand.",
  "qualityProfiles.moveAction": "Naar ander kwaliteitsprofiel verplaatsen",
  "qualityProfiles.import.asDownloaded": "Zoals gedownload",
  "qualityProfiles.import.fileLabel": "Kwaliteitsprofiel voor {{file}}",
  "qualityProfiles.library.addLabel": "Kwaliteitsprofiel toevoegen",
  "qualityProfiles.library.empty":
    "Geen extra kwaliteitsprofielen. Titels bewaren alleen bestanden voor het hoofdkwaliteitsprofiel.",
  "qualityProfiles.library.heading": "Extra kwaliteitsprofielen",
  "qualityProfiles.library.help":
    "Titels in deze bibliotheek bewaren ook een bestand voor elk hier toegevoegd kwaliteitsprofiel, naast het hoofdbestand in de map van de titel. De template voor hernoemen moet {quality_profile} bevatten.",
  "qualityProfiles.library.loadFailed":
    "Kan de extra kwaliteitsprofielen niet laden.",
  "qualityProfiles.library.profileLabel": "Kwaliteitsprofiel",
  "qualityProfiles.library.remove": "{{name}} verwijderen",
  "qualityProfiles.library.removeDescription":
    "Titels zoeken niet meer naar {{name}}. De gezochte items en releases in afwachting ervoor vervallen, en een download die er nog voor loopt, wacht op een handmatige import. Bestanden die er al voor bewaard zijn, blijven op de schijf; er wordt niets verwijderd. Voeg je het later opnieuw toe, dan worden die bestanden er niet opnieuw aan gekoppeld.",
  "qualityProfiles.library.removeTitle": "Dit kwaliteitsprofiel verwijderen?",
  "qualityProfiles.library.saveFailed":
    "Kan de extra kwaliteitsprofielen niet opslaan.",
  "qualityProfiles.merge.blockedHeading":
    "Deze bestanden horen bij een kwaliteitsprofiel dat de bibliotheek van de doeltitel niet toevoegt:",
  "qualityProfiles.merge.planItemBlocked":
    "Hoort bij een kwaliteitsprofiel dat de bibliotheek van de doeltitel niet toevoegt.",
  "qualityProfiles.merge.unnamedFile": "Naamloos bestand",
  "qualityProfiles.move.arrivedAsAdditional":
    "Dat kwaliteitsprofiel had al een primair bestand, dus dit bestand wordt als extra bewaard.",
  "qualityProfiles.move.confirm": "Verplaatsen",
  "qualityProfiles.move.description":
    "Kies bij welk kwaliteitsprofiel {{file}} hoort. Het bestand wordt daarop hernoemd.",
  "qualityProfiles.move.destination": "Kwaliteitsprofiel",
  "qualityProfiles.move.done": "{{file}} hoort nu bij {{name}}.",
  "qualityProfiles.move.failed": "Kan het bestand niet verplaatsen.",
  "qualityProfiles.move.leftPrimary": "{{name}} heeft nu geen primair bestand.",
  "qualityProfiles.move.nothingDeleted":
    "Er wordt niets verwijderd. Alleen het kwaliteitsprofiel en de naam van dit bestand veranderen.",
  "qualityProfiles.move.title": "Naar ander kwaliteitsprofiel verplaatsen",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Deze titel heeft het kwaliteitsprofiel {{name}} niet, of het staat uit voor deze titel.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Deze titel heeft het kwaliteitsprofiel {{name}} niet, of het staat uit voor deze titel.",
  "qualityProfiles.search.label": "Te zoeken kwaliteitsprofiel",
  "qualityProfiles.title.heading": "Kwaliteitsprofielen",
  "qualityProfiles.title.help":
    "Kies voor welke toegevoegde kwaliteitsprofielen deze titel bestanden bewaart. Het hoofdkwaliteitsprofiel geldt altijd.",
  "qualityProfiles.title.keepFiles": "Bestanden bewaren voor {{name}}",
  "qualityProfiles.title.offConfirm": "Niet meer bewaren",
  "qualityProfiles.title.offDescription":
    "Deze titel zoekt niet meer naar {{name}}. De gezochte items en releases in afwachting van deze titel ervoor vervallen, en een download die er nog voor loopt, wacht op een handmatige import. Bestanden die er al voor bewaard zijn, blijven op de schijf; er wordt niets verwijderd.",
  "qualityProfiles.title.offTitle":
    "Geen bestanden meer bewaren voor {{name}}?",
  "qualityProfiles.title.ownChoice": "Ingesteld voor deze titel",
  "qualityProfiles.title.saveFailed":
    "Kan de keuze van het kwaliteitsprofiel niet opslaan.",
  "qualityProfiles.title.useLibrary": "Instelling van de bibliotheek gebruiken",
  "rename.blocked.qualityProfileNamesUnavailable":
    "De namen van de kwaliteitsprofielen van deze titel konden niet worden gelezen, dus de bestanden houden hun huidige namen.",
  "settings.renameFunctionQualityProfileTitle": "Kwaliteitsprofiel",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} is de naam van het toegevoegde kwaliteitsprofiel waar een bestand bij hoort, en leeg voor het hoofdprofiel, zodat de groep uit de namen van hoofdbestanden wegvalt. Bibliotheken met extra kwaliteitsprofielen hebben dit token nodig.",
  "settings.renameTokenQualityProfile":
    "Kwaliteitsprofiel (alleen extra profielen)",
  "wanted.decision.heldForOtherProfile":
    "Vastgehouden voor een ander kwaliteitsprofiel",
  "notifications.title": "Meldingen",
  "notifications.titleWithCount": "Meldingen ({{count}})",
  "notifications.empty": "Nog niets",
  "notifications.emptyHint": "Gesloten meldingen en taken die naar de achtergrond zijn verplaatst, verschijnen hier.",
  "notifications.background": "Draait op de achtergrond",
  "notifications.recent": "Recent",
  "notifications.clearAll": "Alles wissen",
  "transcoding.title": "Transcoderen",
  "transcoding.unavailable": "Transcoderen is beschikbaar wanneer experimentele functies zijn ingeschakeld.",
  "transcoding.previewNotice": "Transcoderen is een preview. Deze instellingen worden opgeslagen, maar er worden nog geen bestanden omgezet of verwijderd.",
  "transcoding.tab.settings": "Instellingen",
  "transcoding.tab.profiles": "Profielen",
  "transcoding.settings.addWindow": "Tijdvak toevoegen",
  "transcoding.settings.allowedAlways": "Transcoderen mag nu draaien.",
  "transcoding.settings.allowedUntil": "Transcoderen mag nu draaien, tot {{time}}.",
  "transcoding.settings.blockedOutsideWindow": "Transcoderen valt nu buiten het schema.",
  "transcoding.settings.blockedPaused": "Transcoderen is gepauzeerd.",
  "transcoding.settings.blockedUntil": "Transcoderen valt tot {{time}} buiten het schema.",
  "transcoding.settings.noWindows": "Geen tijdvakken: transcoderen mag op elk moment draaien.",
  "transcoding.settings.paused": "Transcoderen pauzeren",
  "transcoding.settings.pausedHelp": "Lopende encodes pauzeren en wachtende encodes wachten tot je dit uitzet.",
  "transcoding.settings.removeWindow": "Tijdvak verwijderen",
  "transcoding.settings.saved": "Transcodeerinstellingen opgeslagen.",
  "transcoding.settings.schedule": "Schema",
  "transcoding.settings.scheduleHelp": "Transcoderen draait alleen binnen deze tijdvakken, in de lokale tijd van deze instantie.",
  "transcoding.settings.windowEnd": "Einde",
  "transcoding.settings.windowHelp": "Een tijdvak waarvan het einde niet na het begin ligt, loopt over middernacht; hetzelfde begin en einde betekent de hele dag.",
  "transcoding.settings.windowStart": "Begin",
  "transcoding.profile.audio": "Audio",
  "transcoding.profile.audioCopied": "Audio wordt ongewijzigd gekopieerd.",
  "transcoding.profile.deleteHelp": "Het transcodeerprofiel wordt verwijderd. Dit kan niet ongedaan worden gemaakt.",
  "transcoding.profile.deleteTitle": "{{name}} verwijderen?",
  "transcoding.profile.edit": "Bewerken",
  "transcoding.profile.empty": "Nog geen transcodeerprofielen.",
  "transcoding.profile.intro": "Een transcodeerprofiel bepaalt hoe een bestand wordt omgezet. Kies het in een kwaliteitsprofiel om het te gebruiken.",
  "transcoding.profile.mkvNote": "Encodes worden als MKV-bestanden geschreven.",
  "transcoding.profile.new": "Nieuw profiel",
  "transcoding.profile.notWholeNumber": "{{field}} moet een geheel getal zijn.",
  "transcoding.profile.saved": "Transcodeerprofiel opgeslagen.",
  "transcoding.profile.video": "Video",
  "transcoding.profile.videoCopied": "Video wordt ongewijzigd gekopieerd.",
  "transcoding.qualityProfile.help": "Zet de bestanden die dit kwaliteitsprofiel binnenhaalt om met een transcodeerprofiel.",
  "transcoding.qualityProfile.noProfiles": "Nog geen transcodeerprofielen. Maak er een aan onder Automatisering, Transcoderen.",
  "transcoding.qualityProfile.noTranscode": "Niet transcoderen",
  "transcoding.qualityProfile.original": "Origineel bestand",
  "transcoding.qualityProfile.profile": "Transcodeerprofiel",
  "transcoding.qualityProfile.saved": "Transcodeerkeuze opgeslagen.",
  "transcoding.original.KEEP": "Origineel behouden",
  "transcoding.original.DELETE": "Origineel verwijderen",
  "transcoding.originalHelp.KEEP": "Het originele bestand blijft bewaard nadat de encode in de bibliotheek staat.",
  "transcoding.originalHelp.DELETE": "Zodra de encode in de bibliotheek staat, wordt het originele bestand verwijderd.",
  "transcoding.mediaInfo.sectionSource": "Geëncodeerd uit",
  "transcoding.mediaInfo.kind": "Gemaakt door",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer-transcodering",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Encode gemaakt buiten Scryer",
  "transcoding.mediaInfo.sourceFile": "Bronbestand",
  "transcoding.mediaInfo.quality": "Kwaliteit",
  "transcoding.field.audioAction": "Audiosporen",
  "transcoding.field.bitDepth": "Bitdiepte",
  "transcoding.field.bitratePerChannel": "Bitrate per kanaal",
  "transcoding.field.channels": "Kanalen",
  "transcoding.field.effort": "Inspanning",
  "transcoding.field.encoder": "Encoder",
  "transcoding.field.ffmpegAudio": "ffmpeg-audio-instellingen",
  "transcoding.field.ffmpegVideo": "ffmpeg-video-instellingen",
  "transcoding.field.format": "Formaat",
  "transcoding.field.hardware": "Hardware",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Talen",
  "transcoding.field.level": "Niveau",
  "transcoding.field.lossless": "Lossless audio",
  "transcoding.field.quality": "Kwaliteit",
  "transcoding.field.qualityScale": "Kwaliteit (1 tot 10)",
  "transcoding.field.rav1e": "rav1e-instellingen",
  "transcoding.field.resolution": "Resolutie",
  "transcoding.help.effort": "Meer inspanning geeft een kleiner bestand bij dezelfde kwaliteit, maar duurt langer.",
  "transcoding.help.expertBlank": "Laat een veld leeg om de standaardwaarde van de encoder te gebruiken.",
  "transcoding.help.qualityScale": "10 is de hoogste kwaliteit en het grootste bestand.",
  "transcoding.help.resolution": "‘Zelfde als bron’ behoudt de oorspronkelijke beeldgrootte.",
  "transcoding.help.simpleVideo": "Bij Eenvoudig wordt HDR automatisch afgehandeld en kiest Scryer de bitdiepte, inspanning en hardware.",
  "transcoding.encoder.REMOTE_WORKER": "Externe worker",
  "transcoding.encoder.IN_SCRYER": "In Scryer",
  "transcoding.encoderHelp.REMOTE_WORKER": "Een worker die je op een andere machine draait, encodeert met ffmpeg en gebruikt hardware-encoders als die er zijn.",
  "transcoding.encoderHelp.IN_SCRYER": "Scryer encodeert zelf naar AV1, op de machine waarop het draait.",
  "transcoding.level.SIMPLE": "Eenvoudig",
  "transcoding.level.INTERMEDIATE": "Gemiddeld",
  "transcoding.level.EXPERT": "Expert",
  "transcoding.levelHelp.SIMPLE": "Kies een kwaliteitsvoorinstelling; Scryer kiest de rest.",
  "transcoding.levelHelp.INTERMEDIATE": "Stel de kwaliteit in van 1 tot 10 en kies HDR, bitdiepte, inspanning en hardware.",
  "transcoding.levelHelp.EXPERT": "Alles uit Gemiddeld, plus de eigen instellingen van de encoder.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Zelfde als bron",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Hoge kwaliteit",
  "transcoding.qualityPreset.BALANCED": "Gebalanceerd",
  "transcoding.qualityPreset.SMALL_FILE": "Kleiner bestand",
  "transcoding.hdr.AUTOMATIC": "Automatisch",
  "transcoding.hdr.TO_SDR": "Omzetten naar SDR",
  "transcoding.hdr.KEEP": "HDR behouden",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "HDR behouden, Dolby Vision verwijderen",
  "transcoding.bitDepth.TEN": "10-bits",
  "transcoding.bitDepth.EIGHT": "8-bits",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Zelfde als bron",
  "transcoding.effort.SLOW": "Langzaam (kleiner bestand)",
  "transcoding.effort.NORMAL": "Normaal",
  "transcoding.effort.FAST": "Snel (groter bestand)",
  "transcoding.hardware.PREFER_GPU": "GPU voorkeur",
  "transcoding.hardware.GPU_ONLY": "Alleen GPU",
  "transcoding.hardware.CPU_ONLY": "Alleen CPU",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Elk spoor omzetten",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Stereospoor toevoegen",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Stereo",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Zelfde als bron",
  "transcoding.audioChannels.SURROUND_51": "5.1-surround",
  "transcoding.lossless.KEEP": "Lossless sporen behouden",
  "transcoding.lossless.CONVERT": "Lossless sporen omzetten",
  "transcoding.audioLanguages.ALL": "Alle talen",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "Originele en voorkeurstalen",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Psychovisueel",
  "transcoding.expert.encoder": "Encoder",
  "transcoding.expert.crf": "CRF (constante kwaliteit)",
  "transcoding.expert.preset": "Voorinstelling",
  "transcoding.expert.filmGrain": "Filmkorrel",
  "transcoding.expert.tune": "Afstemming",
  "transcoding.expert.keyframeInterval": "Keyframe-interval",
  "transcoding.expert.pixelFormat": "Pixelformaat",
  "transcoding.expert.toneMap": "Tonemapping",
  "transcoding.expert.scaler": "Schaler",
  "transcoding.expert.encoderParams": "Encoderparameters",
  "transcoding.expert.extraArgs": "Extra ffmpeg-argumenten",
  "transcoding.expert.deinterlace": "Deïnterliniëren",
  "transcoding.expert.bitrateKbps": "Bitrate (kbps)",
  "transcoding.expert.vbr": "VBR-modus",
  "transcoding.expert.frameDuration": "Frameduur",
  "transcoding.expert.application": "Toepassing",
  "transcoding.expert.downmix": "Downmix",
  "transcoding.expert.loudness": "Luidheid",
  "transcoding.expert.trackRule": "Spoorregel",
  "transcoding.expert.speed": "Snelheid",
  "transcoding.expert.quantizer": "Quantizer",
  "transcoding.expert.tiles": "Tegels",
  "transcoding.expert.minKeyframeInterval": "Minimaal keyframe-interval",
  "transcoding.expert.maxKeyframeInterval": "Maximaal keyframe-interval",
  "transcoding.expert.lowLatency": "Lage latentie",
  "transcoding.expert.encoderDefault": "Encoderstandaard",
  "transcoding.refusal.audioBitrateNotOffered": "Die audiobitrate wordt niet aangeboden.",
  "transcoding.refusal.expertSettingsForOtherEncoder": "Deze expertinstellingen horen bij de andere encoder.",
  "transcoding.refusal.expertValueInvalid": "{{field}} heeft een waarde die niet is toegestaan.",
  "transcoding.refusal.formatNotOffered": "Dat formaat wordt voor deze encoder niet aangeboden.",
  "transcoding.refusal.hardwareNotOffered": "Die hardwarekeuze wordt voor deze encoder niet aangeboden.",
  "transcoding.refusal.nameRequired": "Voer een naam in.",
  "transcoding.refusal.nameTooLong": "De naam is te lang.",
  "transcoding.refusal.nothingToConvert": "Zet video of audio aan: een profiel moet iets omzetten.",
  "transcoding.refusal.profileInUse": "Een kwaliteitsprofiel gebruikt dit transcodeerprofiel. Maak die keuze eerst leeg.",
  "transcoding.refusal.profileNameTaken": "Er bestaat al een transcodeerprofiel met deze naam.",
  "transcoding.refusal.profileNotFound": "Dit transcodeerprofiel bestaat niet meer.",
  "transcoding.refusal.qualityOutOfRange": "De kwaliteit moet tussen 1 en 10 liggen.",
  "transcoding.refusal.qualityProfileNotFound": "Dit kwaliteitsprofiel bestaat niet meer.",
  "transcoding.refusal.qualityProfileNotSaved": "Sla dit kwaliteitsprofiel op voordat je er een transcodeerprofiel voor kiest.",
  "transcoding.refusal.settingNotAtLevel": "{{field}} is op dit niveau niet beschikbaar.",
  "transcoding.refusal.settingRequired": "{{field}} is verplicht.",
  "transcoding.refusal.tooManyWindows": "Een schema kan maximaal {{max}} tijdvakken bevatten.",
  "transcoding.refusal.unnamedSetting": "Een instelling",
  "transcoding.refusal.windowTimeInvalid": "Tijdvak {{window}} heeft een ongeldige begin- of eindtijd.",
  "transcoding.refusal.windowWithoutDays": "Voor tijdvak {{window}} zijn geen dagen gekozen.",
  "transcoding.refusal.workerAlreadyRevoked": "Deze worker is al ingetrokken.",
  "transcoding.refusal.workerLimitReached": "Je kunt maximaal {{max}} workers registreren.",
  "transcoding.refusal.workerNameTaken": "Er bestaat al een worker met deze naam.",
  "transcoding.refusal.workerNotFound": "Deze worker bestaat niet meer.",
  "transcoding.health.scratchNotWritable": "De werkmap is niet door de schrijftest gekomen.",
  "transcoding.health.scratchBelowFloor": "De werkmap heeft minder vrije ruimte dan de worker nodig heeft.",
  "transcoding.health.ffmpegMissing": "ffmpeg is niet gevonden.",
  "transcoding.health.noUsableEncoder": "De ffmpeg van de worker biedt geen encoder die Scryer kan gebruiken.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder": "De worker is ingesteld op alleen hardware, maar geen enkele hardware-encoder is door de test gekomen.",
  "transcoding.health.clockSkew": "De klok van de worker wijkt meer van die van Scryer af dan de verbinding toestaat.",
  "transcoding.health.sourceGuardUnavailable": "De worker kon niet beveiligen hoe ffmpeg bronbestanden leest en neemt daarom geen taken aan.",
  "transcoding.health.ffmpegTooOld": "De ffmpeg {{release}} van de worker is ouder dan {{minimum}}, de oudste versie die Scryer gebruikt, dus krijgt hij geen taken.",
  "transcoding.health.ffmpegReleaseUnknown": "De ffmpeg van de worker meldt geen versienummer. Scryer heeft ffmpeg {{minimum}} of nieuwer nodig, dus krijgt hij geen taken.",
  "transcoding.workers.title": "Workers",
  "transcoding.workers.help": "Een worker is een machine die ffmpeg-encodes voor Scryer uitvoert. Registreer hem hier en geef hem daarna zijn token.",
  "transcoding.workers.empty": "Geen workers geregistreerd.",
  "transcoding.workers.register": "Worker registreren",
  "transcoding.workers.registerHelp": "Geef de worker een naam. Scryer toont daarna eenmalig een token om hem te verbinden.",
  "transcoding.workers.tokenTitle": "Token voor {{name}}",
  "transcoding.workers.tokenHelp": "Geef dit token aan de worker om hem te verbinden. Het wordt alleen nu getoond, werkt één keer en verloopt als het niet wordt gebruikt.",
  "transcoding.workers.enrolmentHelp": "Geef deze registratiereeks aan de worker om hem te verbinden. Ze bevat het linkadres van Scryer, de vingerafdruk van zijn sleutel en een token. Ze wordt alleen nu getoond, werkt één keer en verloopt als ze niet wordt gebruikt.",
  "transcoding.workers.linkNotListening": "De workerlink luistert niet, dus alleen het token wordt getoond. Stel SCRYER_TRANSCODE_LINK_BIND en SCRYER_TRANSCODE_LINK_ADDRESS in en herstart Scryer om registratiereeksen uit te geven.",
  "transcoding.workers.connected": "Verbonden",
  "transcoding.workers.disconnected": "Niet verbonden",
  "transcoding.workers.tokenExpires": "Token verloopt {{time}}",
  "transcoding.workers.lastSeen": "Laatst gezien {{time}}",
  "transcoding.workers.busy": "Bezig met encoderen",
  "transcoding.workers.idle": "Inactief",
  "transcoding.workers.takesNoJobs": "Krijgt geen taken",
  "transcoding.workers.rename": "Hernoemen",
  "transcoding.workers.revoke": "Intrekken",
  "transcoding.workers.revokeTitle": "{{name}} intrekken?",
  "transcoding.workers.revokeHelp": "De worker kan niet meer verbinden. Hij blijft in deze lijst tot je hem verwijdert.",
  "transcoding.workers.removeTitle": "{{name}} verwijderen?",
  "transcoding.workers.removeHelp": "De worker verdwijnt uit deze lijst en kan niet meer verbinden.",
  "transcoding.workers.runtime": "Draait als",
  "transcoding.workers.runtime.CONTAINER": "Container",
  "transcoding.workers.runtime.NATIVE": "Native",
  "transcoding.workers.runtime.UNKNOWN": "Onbekend",
  "transcoding.workers.status.REVOKED": "Ingetrokken",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Wacht op verbinding",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Token verlopen",
  "transcoding.workers.status.NEVER_CONNECTED": "Verbonden, nog niet gemeld",
  "transcoding.workers.status.SEEN": "Gemeld",
  "transcoding.workers.system": "Systeem",
  "transcoding.workers.cpu": "Processor",
  "transcoding.workers.cpuWithThreads": "{{model}} ({{threads}} threads)",
  "transcoding.workers.memory": "Geheugen",
  "transcoding.workers.scratch": "Werkruimte",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} vrij van {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Gevonden",
  "transcoding.workers.ffmpegNotFound": "Niet gevonden",
  "transcoding.workers.ffmpegNoRelease": "Geen versienummer",
  "transcoding.workers.ffmpegSource.BUNDLED": "Meegeleverd met de worker",
  "transcoding.workers.ffmpegSource.OPERATOR": "Gekozen in de worker-instellingen",
  "transcoding.workers.ffmpegSource.PATH": "Gevonden in het systeempad",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin-build",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Herkomst onbekend",
  "transcoding.workers.encoders": "Encoders",
  "transcoding.workers.hardwareEncoders": "Hardware-encoders",
  "transcoding.workers.standing.current": "Up-to-date",
  "transcoding.workers.standing.behind": "Update beschikbaar: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Update beschikbaar",
  "transcoding.workers.standing.refused": "Te oud om te verbinden; werk hem bij",
  "transcoding.workers.standing.tooNew": "Te nieuw voor deze Scryer; werk Scryer bij",
  "transcoding.workers.standing.latestUnknown": "Nieuwste versie onbekend",
  "transcoding.refusal.tooManyParkedJobs": "Krijgt geen taken: deze worker houdt te veel geparkeerde taken vast. Geef ze vrij zodat hij weer taken kan krijgen.",
  "transcoding.refusal.parkedAfterFailedPasses": "Krijgt geen taken: deze worker faalde meerdere passes achter elkaar bij verschillende taken. Na zijn volgende aanmelding krijgt hij weer taken.",
  "transcoding.refusal.parkedJobNotFound": "De worker houdt deze geparkeerde taak niet meer vast.",
  "transcoding.workers.parkedBadge": "Geparkeerde taken: {{count}}",
  "transcoding.workers.parkedJobs": "Geparkeerde taken",
  "transcoding.workers.parkedTitle": "Geparkeerde taken op {{name}}",
  "transcoding.workers.parkedHelp": "De worker heeft deze taken geparkeerd nadat hij er steeds op dezelfde manier op vastliep. Geef een taak vrij zodat die weer kan worden opgepakt.",
  "transcoding.workers.parkedEmpty": "Deze worker houdt geen geparkeerde taken vast.",
  "transcoding.workers.parkedJob": "Taak",
  "transcoding.workers.parkedJobGone": "Een taak die niet meer bestaat",
  "transcoding.workers.parkedRun": "Uitvoering",
  "transcoding.workers.parkedReason": "Reden",
  "transcoding.workers.parkedStrikes": "Mislukkingen op rij",
  "transcoding.workers.parkedAt": "Geparkeerd",
  "transcoding.workers.parkedRelease": "Vrijgeven",
  "transcoding.workers.parkedReleaseTitle": "Deze taak vrijgeven?",
  "transcoding.workers.parkedReleaseHelp": "De taak telt niet meer mee voor {{name}}, en de worker mag hem weer oppakken.",
  "transcoding.workers.parkedReason.panicLoop": "De worker kreeg er steeds weer een panic op.",
  "transcoding.workers.parkedReason.crashLoop": "De worker crashte er steeds weer op.",
  "transcoding.workers.parkedReason.unknown": "Een reden die deze Scryer niet kent.",
  "transcoding.workers.capabilities": "Mogelijkheden",
  "transcoding.capabilities.title": "Mogelijkheden van {{name}}",
  "transcoding.capabilities.help": "Wat de ffmpeg en hardware van deze worker bij de laatste check-in meldden.",
  "transcoding.capabilities.none": "Deze worker heeft zijn mogelijkheden nog niet gemeld.",
  "transcoding.capabilities.unavailable": "De worker kon deze ffmpeg-lijsten niet lezen: {{listings}}",
  "transcoding.capabilities.build": "ffmpeg-build",
  "transcoding.capabilities.licence": "Licentie",
  "transcoding.capabilities.compiler": "Compiler",
  "transcoding.capabilities.libraries": "Bibliotheken",
  "transcoding.capabilities.libraryBuiltLinked": "gebouwd met {{built}}, draait met {{linked}}",
  "transcoding.capabilities.configuration": "Configure-opties ({{count}})",
  "transcoding.capabilities.videoEncoders": "Video-encoders",
  "transcoding.capabilities.videoEncodersEmpty": "Deze ffmpeg heeft geen van de video-encoders die Scryer gebruikt.",
  "transcoding.capabilities.hardware": "Hardware",
  "transcoding.capabilities.software": "Software",
  "transcoding.capabilities.bitDepths": "Bitdieptes",
  "transcoding.capabilities.pixelFormats": "Pixelformaten",
  "transcoding.capabilities.profiles": "Profielen",
  "transcoding.capabilities.hardwareDevices": "Apparaattypen",
  "transcoding.capabilities.gpus": "GPU's",
  "transcoding.capabilities.gpusEmpty": "Geen GPU gevonden.",
  "transcoding.capabilities.driver": "Stuurprogramma",
  "transcoding.capabilities.families": "Families",
  "transcoding.capabilities.encodersPassed": "Geslaagde encoders",
  "transcoding.capabilities.decodersPassed": "Geslaagde decoders",
  "transcoding.capabilities.probes": "Hardwaretests",
  "transcoding.capabilities.probesEmpty": "Er is geen hardwaretest uitgevoerd.",
  "transcoding.capabilities.probePassed": "Geslaagd",
  "transcoding.capabilities.probeFailed": "Mislukt",
  "transcoding.capabilities.probeKind.ENCODE": "Coderen",
  "transcoding.capabilities.probeKind.DECODE": "Decoderen",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING": "Geen apparaat gevonden",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED": "ffmpeg kon niet starten",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO": "ffmpeg stopte met een fout",
  "transcoding.capabilities.probeFailure.TIMEOUT": "Time-out",
  "transcoding.capabilities.probeFailure.NO_OUTPUT": "ffmpeg leverde niets op",
  "transcoding.capabilities.probeFailure.UNKNOWN": "Onbekende reden",
  "transcoding.capabilities.hwaccels": "Hardwaredecodeermethoden",
  "transcoding.capabilities.listings": "ffmpeg-lijsten",
  "transcoding.capabilities.decoders": "Decoders ({{count}})",
  "transcoding.capabilities.encoders": "Encoders ({{count}})",
  "transcoding.capabilities.demuxers": "Demuxers ({{count}})",
  "transcoding.capabilities.muxers": "Muxers ({{count}})",
  "transcoding.capabilities.filters": "Filters ({{count}})",
  "transcoding.capabilities.bitstreamFilters": "Bitstreamfilters ({{count}})",
  "transcoding.capabilities.inputProtocols": "Invoerprotocollen ({{count}})",
  "transcoding.capabilities.outputProtocols": "Uitvoerprotocollen ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 of later",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 of later",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 of later",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 of later",
  "transcoding.capabilities.licence.NONFREE": "Niet vrij: mag niet worden verspreid",
  "transcoding.capabilities.listing.DECODERS": "Decoders",
  "transcoding.capabilities.listing.ENCODERS": "Encoders",
  "transcoding.capabilities.listing.ENCODER_HELP": "Encoderdetails",
  "transcoding.capabilities.listing.HWACCELS": "Hardwaredecodeermethoden",
  "transcoding.capabilities.listing.DEMUXERS": "Demuxers",
  "transcoding.capabilities.listing.MUXERS": "Muxers",
  "transcoding.capabilities.listing.FILTERS": "Filters",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "Bitstreamfilters",
  "transcoding.capabilities.listing.PROTOCOLS": "Protocollen",
  "transcoding.capabilities.listing.BUILD_CONF": "Buildconfiguratie",
  "transcoding.capabilities.listing.UNKNOWN": "Onbekende lijst",
  "transcoding.capabilities.vendor.virtio": "Virtuele GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS": "Via deze proxy worden SSH-transcodeerhosts bereikt.",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS": "Via deze proxy worden ingeschakelde SSH-transcodeerhosts bereikt.",
  "error.proxyUsedByTranscodeSshHostsNamed": "De SSH-transcodeerhost {{name}} wordt via deze proxy bereikt. Kies er eerst een andere proxy voor, of verwijder hem.",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed": "De ingeschakelde SSH-transcodeerhost {{name}} wordt via deze proxy bereikt. Schakel hem eerst uit of kies er een andere proxy voor.",
  "transcoding.refusal.mappingTooMany": "Een worker of SSH-host heeft hoogstens {{max}} opslagkoppelingen.",
  "transcoding.refusal.mappingPathRequired": "Koppeling {{row}}, {{side}}: voer een pad in.",
  "transcoding.refusal.mappingPathTooLong": "Koppeling {{row}}, {{side}}: het pad is langer dan {{max}} tekens.",
  "transcoding.refusal.mappingPathNotAbsolute": "Koppeling {{row}}, {{side}}: voer een volledig pad in, vanaf de basis van een schijf of share.",
  "transcoding.refusal.mappingPathInvalid": "Koppeling {{row}}, {{side}}: dit pad kan niet gekoppeld worden.",
  "transcoding.refusal.mappingDuplicate": "Koppeling {{row}} koppelt een Scryer-pad dat een andere koppeling al koppelt.",
  "transcoding.refusal.sshHostNameTaken": "Er bestaat al een SSH-host met deze naam.",
  "transcoding.refusal.sshHostNotFound": "Deze SSH-host bestaat niet meer.",
  "transcoding.refusal.sshHostLimitReached": "Je kunt hoogstens {{max}} SSH-hosts toevoegen.",
  "transcoding.refusal.sshHostProxyRequired": "Kies de SSH-tunnelproxy waarmee deze host wordt bereikt.",
  "transcoding.refusal.sshHostProxyNotFound": "Die proxy bestaat niet meer.",
  "transcoding.refusal.sshHostProxyNotSshTunnel": "Een SSH-host wordt bereikt via een SSH-tunnelproxy. Kies er een.",
  "transcoding.refusal.sshHostProxyDisabled": "Schakel de proxy in voordat je deze host inschakelt.",
  "transcoding.refusal.sshHostFfmpegPathInvalid": "Voer een programmanaam in, zoals ffmpeg, of een volledig pad van hoogstens {{max}} tekens.",
  "transcoding.refusal.sshHostScratchDirRequired": "Voer een map op de host in voor de uitvoer van de codering.",
  "transcoding.refusal.sshHostScratchDirInvalid": "De werkmap moet een volledig pad op de host zijn van hoogstens {{max}} tekens.",
  "transcoding.refusal.sshHostProxyUnusable": "De proxy van deze host mist een instelling die Scryer nodig heeft om te verbinden. Controleer de proxy.",
  "transcoding.refusal.sshHostKeyMismatch": "De SSH-sleutel van de host komt niet overeen met de sleutel die in de proxy is vastgezet.",
  "transcoding.refusal.sshHostConnectFailed": "Scryer kon geen verbinding maken met de host.",
  "transcoding.refusal.sshHostAuthFailed": "De host accepteerde de gebruiker en sleutel van de proxy niet.",
  "transcoding.refusal.sshHostExecRefused": "De host weigerde de opdracht uit te voeren.",
  "transcoding.refusal.sshHostForwardRefused": "De host weigerde een poort door te sturen.",
  "transcoding.refusal.sshHostChannelClosed": "De host sloot de opdracht voordat die klaar was.",
  "transcoding.refusal.sshHostConnectionLost": "De verbinding met de host is verbroken.",
  "transcoding.refusal.sshHostFfmpegNotFound": "ffmpeg is niet gevonden op het ingestelde pad.",
  "transcoding.refusal.sshHostFfmpegNotExecutable": "Het ffmpeg-pad bestaat, maar kan niet worden uitgevoerd.",
  "transcoding.refusal.sshHostFfmpegExited": "ffmpeg stopte met exitstatus {{status}}.",
  "transcoding.refusal.sshHostFfmpegSignalled": "ffmpeg is gestopt door signaal {{signal}}.",
  "transcoding.refusal.sshHostFfmpegNoVersion": "ffmpeg meldde geen versie.",
  "transcoding.refusal.sshHostProbeOutputTooLarge": "Een testopdracht gaf meer dan {{max}} bytes uitvoer.",
  "transcoding.refusal.sshHostProbeTimedOut": "De test was niet binnen {{seconds}} seconden klaar.",
  "transcoding.refusal.sshHostScratchDirMissing": "De werkmap bestaat niet op de host.",
  "transcoding.refusal.sshHostScratchDirNotWritable": "Scryer kan niet schrijven in de werkmap op de host.",
  "transcoding.refusal.sshHostScratchDirUnsafe": "De werkmap mag geen % of besturingstekens bevatten.",
  "transcoding.refusal.sshHostScratchDirUnverified": "Scryer kon niet bevestigen dat het bestanden kan maken in de werkmap op de host.",
  "transcoding.refusal.sshHostFfmpegTooOld": "De ffmpeg op de host is te oud voor transcoderen, of de versie is niet te lezen.",
  "transcoding.refusal.sshHostShellUnsupported": "De loginshell van de host voerde een testopdracht niet zuiver uit. Het moet een POSIX-shell zijn waarvan de opstartbestanden niets uitvoeren.",
  "transcoding.refusal.sshHostOsUnsupported": "Transcoderen via SSH ondersteunt alleen Linux en andere POSIX-hosts. Windows-hosts worden nog niet ondersteund.",
  "transcoding.mappings.open": "Opslagkoppelingen",
  "transcoding.mappings.title": "Opslagkoppelingen voor {{name}}",
  "transcoding.mappings.help": "Als deze machine de mediaopslag van Scryer heeft gekoppeld, koppel dan elke map zoals Scryer die ziet aan dezelfde map zoals deze machine die ziet. Coderingen lezen het bestand dan daar, in plaats van het via de verbinding te ontvangen.",
  "transcoding.mappings.checkHelp": "Voordat een gekoppeld bestand wordt gebruikt, controleert de machine of het hetzelfde bestand is dat Scryer heeft. Wijkt het af of is het niet leesbaar, dan wordt het bestand via de verbinding verstuurd.",
  "transcoding.mappings.empty": "Geen opslagkoppelingen. Bestanden worden via de verbinding verstuurd.",
  "transcoding.mappings.add": "Koppeling toevoegen",
  "transcoding.mappings.removeRow": "Koppeling {{row}} verwijderen",
  "transcoding.mappings.scryerPath": "Pad in Scryer",
  "transcoding.mappings.hostPath": "Pad op deze machine",
  "transcoding.mappings.path": "Pad",
  "transcoding.sshHosts.title": "SSH-hosts",
  "transcoding.sshHosts.help": "Een machine die Scryer via een SSH-tunnelproxy bereikt om er ffmpeg te draaien. Elke host voert net als een worker één codering tegelijk uit.",
  "transcoding.sshHosts.add": "SSH-host toevoegen",
  "transcoding.sshHosts.edit": "SSH-host bewerken",
  "transcoding.sshHosts.empty": "Geen SSH-hosts toegevoegd.",
  "transcoding.sshHosts.noProxies": "Een SSH-host wordt bereikt via een SSH-tunnelproxy, en er is er nog geen ingesteld.",
  "transcoding.sshHosts.openProxies": "Proxy's instellen",
  "transcoding.sshHosts.enabledFor": "{{name}} ingeschakeld",
  "transcoding.sshHosts.through": "Via {{proxy}}",
  "transcoding.sshHosts.proxyMissing": "een proxy die niet meer bestaat",
  "transcoding.sshHosts.proxyMissingHelp": "De proxy die deze host gebruikte bestaat niet meer. Bewerk de host en kies een andere.",
  "transcoding.sshHosts.proxyOffHelp": "De proxy van deze host staat uit, dus de host wordt niet gebruikt.",
  "transcoding.sshHosts.dialogHelp": "Scryer maakt verbinding met de eigen gebruiker, sleutel en vastgezette hostsleutel van de proxy.",
  "transcoding.sshHosts.proxy": "SSH-tunnelproxy",
  "transcoding.sshHosts.proxyPlaceholder": "Kies een proxy",
  "transcoding.sshHosts.proxyOffOption": "{{name}} (uit)",
  "transcoding.sshHosts.proxyHelp": "Alleen SSH-tunnelproxy's worden getoond.",
  "transcoding.sshHosts.ffmpegPath": "ffmpeg-pad",
  "transcoding.sshHosts.ffmpegPathHelp": "Een programmanaam in het PATH van de host, of een volledig pad. Laat leeg voor ffmpeg.",
  "transcoding.sshHosts.scratchDir": "Werkmap",
  "transcoding.sshHosts.scratchDirHelp": "Een map op de host waarin coderingen hun uitvoer schrijven.",
  "transcoding.sshHosts.removeTitle": "{{name}} verwijderen?",
  "transcoding.sshHosts.removeHelp": "De host en zijn opslagkoppelingen verdwijnen uit deze lijst. Op de host verandert niets.",
  "transcoding.sshHosts.test": "Testen",
  "transcoding.sshHosts.capabilitiesHelp": "Wat de ffmpeg van deze host bij de laatste test meldde: de build, de lijsten en de encoderopties. Hardware wordt op SSH-hosts niet onderzocht.",
  "transcoding.sshHosts.neverTested": "Nog niet getest.",
  "transcoding.sshHosts.lastTestPassed": "Laatste test geslaagd {{time}}: {{version}}",
  "transcoding.sshHosts.lastTestFailed": "Laatste test mislukt {{time}}: {{problem}}",
  "transcoding.sshHosts.scratchNotChecked": "De werkmap kon niet worden gecontroleerd.",
};

export default nl;

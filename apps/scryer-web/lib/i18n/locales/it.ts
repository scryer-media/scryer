import type { LocaleDictionary } from "../types";

const it: LocaleDictionary = {
  "settings.defaultMonitorType": "Monitoraggio predefinito per i nuovi titoli",
  "settings.defaultMonitorTypeHelp": "Selezione iniziale quando aggiungi o richiedi un titolo. I titoli esistenti e le sottoscrizioni alle liste non cambiano.",
  "settings.libraryDefaultTitleTags": "Tag per i nuovi titoli",
  "settings.libraryDefaultTitleTagsHelp": "Aggiunti a ogni titolo inserito in questa libreria, a mano, da una lista o approvando una richiesta. I titoli trovati da una scansione della libreria e quelli già presenti non cambiano.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Questa versione di Prowlarr non è supportata. Aggiorna Prowlarr alla 2.0 o successiva.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND": "Impossibile trovare la configurazione del proxy.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE": "Al client di download è assegnato un proxy, ma l'archivio dei proxy non è collegato.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND": "Job di ricerca di recupero non trovato.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID": "L'URL di download della release non è valido.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED": "Flag della release non supportato.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID": "Il nome e l'origine della release sono obbligatori e devono rispettare i limiti.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED": "Un client selezionato richiede un protocollo per la release.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE": "La dimensione della release non può essere negativa.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT": "L'URL della release o l'elenco dei flag supera il limite di input.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID": "L'URL della release deve usare HTTP, HTTPS o un magnet valido.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED": "La password sostitutiva è obbligatoria.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID": "I byte dell'NZB risolto non sono validi.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND": "Impossibile trovare il client di download instradato.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED": "SABnzbd richiede una chiave API o nome utente e password.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Impossibile trovare questo elemento cercato. Aggiorna la pagina.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED": "L'autore della ricerca è disattivato.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS": "L'autore della ricerca non esiste più.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE": "L'autore della ricerca non è disponibile.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID": "Tipo di media della ricerca salvata non valido.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "Il tipo di media della ricerca è obbligatorio.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED": "Tipo di media della ricerca non supportato.",
  "error.reason.ACQUISITION_SEARCH_RUNNING": "È già in corso una ricerca di acquisizione.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED": "Versione della ricerca salvata non supportata.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID": "Stagione ed episodio devono includere valori numerici.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED": "Stagione ed episodio sono obbligatori.",
  "error.reason.ACQUISITION_SEASON_INVALID": "La stagione deve essere un numero intero.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS": "Il soggetto della ricerca del pacchetto stagione non ha un titolo ricercabile né ID esterni.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Valore della stagione non valido.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT": "Esiste già un profilo di seeding con questo nome.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND": "Impossibile trovare il profilo di seeding.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT": "La libreria selezionata non è disponibile o non è compatibile con questo endpoint.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE": "La stagione selezionata non corrisponde più a questo titolo. Aggiorna il titolo e riprova.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE": "Il soggetto della ricerca del film della serie non ha un titolo ricercabile.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE": "Il contenuto supera il limite di dimensione per la preparazione.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE": "Questo titolo è in fase di spostamento. La ricerca sarà disponibile al termine dello spostamento.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Titolo non trovato.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND": "Il titolo selezionato non è stato trovato.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS": "Il titolo non ha un nome né ID esterni.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID": "La configurazione del proxy di trasporto assegnato non è valida.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND": "Elemento ricercato non trovato.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID": "Tipo di elemento ricercato salvato non valido.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID": "Identità del job Weaver non valida.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "ID del job Weaver non valido.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED": "Questo Weaver è troppo vecchio per i torrent. Aggiorna Weaver per usarlo con i torrent.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS": "Le chiavi API sono riservate agli utenti che gestiscono le impostazioni di sistema.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID": "Le dichiarazioni delle chiavi API di sviluppo devono avere ID di ricerca univoci.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID": "Dichiarazione della chiave API di sviluppo non valida.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY": "L'ID di ricerca della chiave API di sviluppo è in conflitto con una chiave gestita da un utente.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET": "L'ID di ricerca della chiave API di sviluppo ha un segreto diverso.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST": "Il proprietario della chiave API di sviluppo non esiste.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS": "Le chiavi API create dall'ambiente sono gestite da SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED": "La chiave API è scaduta o revocata.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER": "L'etichetta della chiave API non può contenere caratteri di controllo.",
  "error.reason.API_KEY_LABEL_REQUIRED": "L'etichetta della chiave API è obbligatoria.",
  "error.reason.API_KEY_LABEL_TOO_LONG": "L'etichetta della chiave API non può superare 120 caratteri.",
  "error.reason.API_KEY_OWNER_DISABLED": "Il proprietario della chiave API è disattivato.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS": "Il proprietario della chiave API non esiste più.",
  "error.reason.API_KEY_VALUE_INVALID": "Chiave API non valida.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE": "L'avviso di aggiornamento dell'applicazione non è disponibile.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS": "Sovrascrittura di un backup esistente dell'applicazione rifiutata.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE": "ExpectedTag non corrisponde all'avviso di aggiornamento attuale dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED": "ExpectedTag non può essere vuoto.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE": "ExpectedVersion non corrisponde all'avviso di aggiornamento attuale dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID": "ExpectedVersion deve essere strettamente più recente della versione in esecuzione.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED": "ExpectedVersion non può essere vuoto.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE": "Questa installazione non è idonea all'aggiornamento dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID": "Digest del programma di installazione non valido.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE": "Lo spazio libero non è sufficiente per l'aggiornamento dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING": "È già in corso un job di aggiornamento dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED": "Il journal dell'aggiornamento dell'applicazione registra una fase non supportata.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED": "Il journal dell'aggiornamento dell'applicazione usa uno schema non supportato.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE": "Nessun avviso di aggiornamento dell'applicazione disponibile.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY": "L'eseguibile in esecuzione non ha una directory padre.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND": "Esecuzione dell'aggiornamento dell'applicazione non trovata.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG": "Il tag del manifest di aggiornamento non corrisponde a expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION": "La versione del manifest di aggiornamento non corrisponde a expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED": "Non hai il permesso di eseguire questa azione.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED": "Non hai accesso a questa libreria.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA": "L'accodamento di file aggiuntivi non può sostituire i media esistenti.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET": "L'accodamento di file aggiuntivi non supporta ancora gli ambiti di collezione.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE": "L'accodamento di file aggiuntivi richiede un ambito di titolo o di episodio.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES": "L'accodamento di file aggiuntivi supporta solo ambiti di titolo e di singolo episodio.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES": "L'accodamento di file aggiuntivi per titolo supporta solo i titoli di film.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED": "La ricerca della release migliore non è supportata per gli ambiti di collezione.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND": "Voce della lista di blocco non trovata.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED": "Non è possibile cambiare il tipo di un titolo, perché i titoli non possono spostarsi tra librerie.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED": "Devi fornire almeno un campo della collezione.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED": "L'indice della collezione è obbligatorio.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "Collezione non trovata.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "Il tipo di collezione è obbligatorio.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Tipo di collezione sconosciuto.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG": "Un profilo qualità configurato manca dal catalogo.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK": "È necessario confermare l'anteprima di eliminazione prima di eliminare i file dal disco.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE": "C'è già un download in coda per questo titolo.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED": "Il client di download selezionato è disattivato.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST": "Il client di download selezionato non esiste.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE": "Il client di download selezionato non è idoneo.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED": "Devi fornire almeno un campo dell'episodio.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER": "All'episodio manca il numero di episodio.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER": "All'episodio manca il numero di stagione.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "Episodio non trovato.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON": "Le ricerche di episodi richiedono una stagione.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Il tipo di episodio è obbligatorio.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Tipo di episodio sconosciuto.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE": "Non è più sicuro sostituire il download esistente.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE": "Questo ID esterno è già assegnato a un altro titolo.",
  "error.reason.CATALOG_INDEXER_UNKNOWN": "Uno degli indexer selezionati è sconosciuto.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND": "Ricerca interattiva di release non trovata.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "Libreria non trovata.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE": "Un tag è indicato sia da aggiungere sia da rimuovere; scegline una.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD": "Questa release è un link magnet e non ha alcun file da scaricare.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING": "È già in corso un'eliminazione per questo file multimediale.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "File multimediale non trovato.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID": "La lingua dei metadati deve essere una tra eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces o rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "La disponibilità minima deve essere announced, in_cinemas o released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES": "La disponibilità minima è valida solo per i titoli di film.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE": "Si possono scaricare al massimo 50 release alla volta.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "Entità film non trovata.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG non ha restituito metadati per questo film.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE": "Le ricerche di film non possono includere stagione o episodio.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH": "Il titolo del film non ha un percorso di cartella canonico.",
  "error.reason.CATALOG_NOT_DEFINED_TAG": "Questo non è un tag definito; un amministratore deve aggiungerlo nelle Impostazioni prima che possa essere applicato.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED": "Nessun profilo qualità configurato; scegli un profilo globale, di categoria, di libreria o di titolo.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE": "Questa release non ha un'origine di download utilizzabile.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG": "Una rinomina in sospeso fa riferimento a un tag del titolo che non esiste più.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES": "Il file principale del film può essere impostato solo per titoli di film, file di film di serie o file di episodi.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY": "Fornisci esattamente uno tra ID del titolo e query.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED": "Seleziona almeno una release da scaricare.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Questa release non è più nei risultati della ricerca. Esegui di nuovo la ricerca.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "La release non ha un protocollo.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE": "La release non ha un'origine di download utilizzabile.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE": "La dimensione della release non corrisponde al candidato firmato.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY": "RootFolderId deve fare riferimento a una radice della libreria del titolo.",
  "error.reason.CATALOG_ROOT_REQUIRED": "La libreria del titolo deve avere almeno una cartella radice.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "La query di ricerca è obbligatoria.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER": "Il file selezionato si trova fuori dalla cartella canonica del film del titolo.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT": "I file delle release selezionate superano il limite di 64 MiB del pacchetto di download.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE": "Il film della serie non appartiene al titolo.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND": "Collegamento del film della serie non trovato.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND": "Film della serie non trovato.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED": "Devi fornire almeno un film della serie.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE": "Le ricerche di film di serie non possono includere stagione o episodio.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "L'ID SMG deve essere un numero positivo.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND": "SMG non ha una serie per questo titolo.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID": "JSON dello snapshot non valido.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS": "Il titolo dello snapshot manca o è ambiguo.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS": "Il titolo dello snapshot non esiste più.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED": "Devi fornire almeno un tag da aggiungere o rimuovere.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA": "I titoli di questo tipo non hanno metadati di serie.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS": "Un titolo può avere al massimo 50 tag; questa modifica lo lascerebbe con un numero maggiore.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED": "Tipo di titolo non supportato.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED": "Devi fornire almeno un campo del titolo.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED": "È richiesta un'identità del titolo.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Il nome del titolo è obbligatorio.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Devi fornire almeno un titolo.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING": "Un tag del titolo è cambiato mentre la sua rinomina era in sospeso.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES": "Troppe ricerche interattive simultanee.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "L'ID TVDB deve essere un numero.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED": "Una transizione del candidato deve indicare gli stati che si aspetta.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED": "Il completamento di un passaggio di azione del ciclo di vita deve includere l'esito del tentativo.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE": "La regola del ciclo di vita ha già un candidato attivo per il titolo.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE": "L'avanzamento della sequenza del ciclo di vita accetta al massimo 100 candidati per pagina.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID": "L'invio di un job generico del ciclo di vita deve iniziare nello stato di invio.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED": "Al marcatore della sequenza del ciclo di vita non riuscita manca l'ID del passaggio fallito.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED": "Le ricevute accettate dei job del ciclo di vita richiedono un ID di esecuzione reale.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL": "L'appartenenza alla sequenza del ciclo di vita è terminale fino a una mancata corrispondenza confermata.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED": "Una transizione della ricevuta di un job del ciclo di vita deve indicare gli stati attesi.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE": "La proiezione delle ricevute della sequenza del ciclo di vita accetta al massimo 700 passaggi.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED": "Un passaggio di azione del ciclo di vita ritentato deve far avanzare il proprio tentativo.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY": "Questa regola del ciclo di vita ha candidati attivi o una cronologia di azioni; disattivala invece di eliminarla.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH": "Il passaggio di azione del ciclo di vita non corrisponde all'identità della sequenza salvata.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID": "La presa in carico di un passaggio di azione del ciclo di vita deve avviare un tentativo in esecuzione non negativo.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH": "Il marcatore della sequenza del ciclo di vita non riuscita non conserva il prefisso dei passaggi.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID": "La presa in carico di un passaggio di azione del ciclo di vita ha un'identità di destinazione non valida.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE": "Al marcatore della sequenza del ciclo di vita riuscita mancano prove complete dei passaggi.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH": "Il marcatore terminale del ciclo di vita non corrisponde alle prove dei passaggi salvate.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH": "Il marcatore terminale della sequenza del ciclo di vita e lo stato terminale del candidato non concordano.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID": "Il marcatore terminale della sequenza del ciclo di vita ha ID dei passaggi attesi non validi.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED": "Il plugin non è più installato.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED": "Le impostazioni del plugin richiedono un plugin installato.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED": "L'ambito è obbligatorio per sostituire i profili qualità.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED": "L'ambito è obbligatorio per elencare i profili qualità.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE": "I set di regole copiati devono essere normali regole dell'utente.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH": "Il set di regole non appartiene al pacchetto richiesto.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Per eliminare una sostituzione di un'impostazione servono ambito e chiave dell'impostazione.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Questa chiave di impostazione esiste in più di una categoria.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Per leggere un'impostazione servono ambito e chiave dell'impostazione.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Per aggiornare un'impostazione servono ambito e chiave dell'impostazione.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY": "Il valore dell'impostazione non può essere vuoto.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND": "Impossibile trovare la configurazione del provider di sottotitoli.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY": "Devi fornire almeno un campo di configurazione del provider di sottotitoli.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "Chiave di impostazione sconosciuta.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID": "Il contenuto del blob di backup non è base64 valido.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING": "Nel contenuto del blob di backup mancano i byte base64.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED": "La riga di backup contiene un valore bytea di PostgreSQL non supportato.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID": "Il database ripristinato non ha superato la convalida delle chiavi esterne.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE": "La riga di backup contiene un intero fuori dall'intervallo i64 di SQLite.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED": "La riga di backup contiene un valore numerico non supportato.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING": "Nella riga di backup manca una colonna obbligatoria.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL": "La riga di backup contiene null in una colonna obbligatoria.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED": "Impossibile importare una riga di backup.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Riga di backup non valida.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT": "La riga di backup deve essere un oggetto.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE": "Impossibile leggere la riga di backup.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING": "Manca il contenuto di una tabella del backup.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH": "L'insieme delle tabelle del backup non corrisponde al catalogo di ripristino attuale.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK": "La riga di backup contiene un timestamp obbligatorio vuoto.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED": "Controllo delle migrazioni del database non riuscito; ci sono migrazioni in sospeso.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED": "Il ripristino da una directory di backup preparata è supportato solo per PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY": "SCRYER_DB_PASSWORD_FILE non conteneva una password.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE": "Impossibile leggere SCRYER_DB_PASSWORD_FILE.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED": "L'URL del datastore PostgreSQL deve includere un nome di database.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED": "L'URL del datastore PostgreSQL deve includere un host.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID": "Impossibile impostare la password di PostgreSQL nell'URL del datastore.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED": "Il datastore PostgreSQL richiede SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE o una password nell'URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED": "L'URL del datastore PostgreSQL deve includere un sslmode esplicito.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED": "La modalità SSL di PostgreSQL non è supportata.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID": "Impossibile impostare il nome utente di PostgreSQL nell'URL del datastore.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED": "Il datastore PostgreSQL richiede SCRYER_DB_USER o un nome utente nell'URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID": "Impossibile codificare il contenuto dell'evento di dominio ripristinato.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED": "Impossibile compattare la spiegazione della release ripristinata.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID": "Impossibile codificare la spiegazione della release ripristinata.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL": "La spiegazione della release ripristinata è presente ma codificata come null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID": "Il valore ripristinato contiene JSON non valido.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Le mappature dei percorsi remoti salvate non sono valide.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Non è in corso alcuna installazione di questo plugin.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Impossibile trovare la verifica WebAuthn.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "Impossibile trovare la credenziale WebAuthn.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "I risultati del controllo di importazione da Sonarr o Radarr non sono più disponibili. Avvia di nuovo il controllo.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Una mappatura di importazione manuale può puntare a un episodio o a un film collegato, non a entrambi.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Una mappatura di importazione manuale deve puntare a un episodio o a un film collegato.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "I dati di pulizia di NZBGet per questo download non sono più disponibili.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "I risultati del controllo di importazione da Prowlarr non sono più disponibili. Avvia di nuovo il controllo.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Le impostazioni dell'indexer devono essere un oggetto JSON.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Il plugin dell'indexer dichiara più di un campo URL di connessione.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Ogni voce di indexer figlio gestito richiede una chiave figlio.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "L'URL di base del proxy non è valido. Inserisci un URL completo con uno schema supportato, un host e una porta.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Gli schemi socks5h:// e socks4a:// risolvono i nomi sul proxy. Usa socks5:// o socks4:// per risolverli in locale.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Questo tipo di media non ha una libreria predefinita.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "La rinomina è disattivata per questo tipo di media.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "I file sono cambiati dopo l'anteprima della rinomina. Genera di nuovo l'anteprima.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "L'account di questo elenco è cambiato durante la richiesta. Aggiorna la pagina e riprova.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Nessuna delle cartelle superiori della destinazione di ripristino esiste.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Nessun file di destinazione corrisponde all'hash del contenuto completo dell'origine mancante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Il piano di ripristino non ha una destinazione.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "La radice della libreria per questo ripristino non è più configurata.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Mancano sia l'origine sia la destinazione.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Questa cartella radice non è una radice configurata della libreria.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG non ha restituito metadati per questo film.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "L'immagine del titolo supera la dimensione massima consentita.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Nessun plugin di notifica installato supporta questo tipo di canale.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "Impossibile trovare il client OAuth.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "Il parametro code_challenge deve essere un valore S256 base64url valido.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "Il parametro code_challenge_method deve essere S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "Il parametro code_verifier deve contenere da 43 a 128 caratteri non riservati secondo RFC 7636.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "Il parametro redirect_uri non deve contenere un frammento.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Questo redirect_uri non è consentito per questo client OAuth.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "Il valore catalog_version di un reindirizzamento del catalogo dei plugin deve essere maggiore di zero.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Le impostazioni del client di download non sono valide.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Questo plugin non è disponibile nel catalogo dei plugin.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Questo plugin non è più installato.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Il plugin ufficiale NZBgeek non è disponibile per la migrazione dall'indexer integrato.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Questo plugin non è installato.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Le impostazioni del provider di sottotitoli devono essere un oggetto JSON.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Per disattivare la regola originale serve una regola da cui copiare.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Questo file multimediale non è stato trovato nel titolo.",
  "error.reason.STANDBY_NOT_FOUND": "Questo candidato salvato non esiste più.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Questo candidato salvato non è più disponibile. Aggiorna l'elenco e riprova.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "La release salvata non è stata messa in coda. Resta disponibile per un nuovo tentativo.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Questa release è nella lista di blocco del titolo. Rimuovila dalla lista di blocco per metterla in coda.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Questa release è già nella coda di download.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Un'altra ricerca o azione di coda è in corso su questo titolo. Riprova quando sarà terminata.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "La verifica TOTP è scaduta o non esiste. Accedi di nuovo.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Cambia la tua password dal tuo profilo, non dalla gestione utenti.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Questo client di download usa un proxy che non esiste più. Scegline un altro.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG non ha restituito metadati per questo film.",
  "wanted.standby": "Riserva · {{count}}",
  "wanted.standbyTooltip":
    "{{count}} candidati salvati verranno provati se il grab corrente fallisce.",
  "wanted.standbyScopeNote":
    "Conta le righe di questo ambito; i pacchetti di stagione sono conteggiati sull'episodio di ancoraggio della stagione.",
  "wanted.loadingStandby": "Caricamento dei candidati salvati…",
  "wanted.standbyCandidates": "Candidati di riserva · {{count}}",
  "wanted.downloadStandby": "Scarica",
  "wanted.downloadStandbyLabel": "Scarica {{name}}",
  "wanted.standbyConflictTitle": "Download già in corso",
  "wanted.standbyConflictDescription":
    "Metti {{name}} in coda accanto a questi download, oppure annullali e metti in coda questo al loro posto.",
  "wanted.standbyQueue": "Metti in coda",
  "wanted.standbyQueuedRefreshFailed":
    "La release è stata messa in coda, ma l'elenco non è stato aggiornato. Ricarica la pagina per vedere lo stato attuale.",
  "wanted.standbyCancelAndQueue": "Annulla e metti in coda",
  "wanted.standbyQueuedCancelFailed":
    "La release è stata messa in coda, ma {{count}} download in conflitto non sono stati annullati e sono ancora in corso.",
  "wanted.standbyRank": "Posizione {{rank}}",
  "wanted.standbyIndexer": "Indexer",
  "wanted.standbySize": "Dimensione",
  "wanted.standbySeeders": "Seeder",
  "wanted.standbyScore": "Punteggio",
  "wanted.standbyAge": "Età",
  "wanted.seasonPack": "Pacchetto stagione",
  "wanted.noStandbyCandidates": "nessun candidato di riserva",
  "settings.oauthJellyfinCallbackCopied":
    "URL di callback di Jellyfin copiato.",
  "settings.oauthClientIdCopied": "ID client OAuth copiato.",
  "status.copyFailedSelected":
    "Copia non riuscita. Il testo è selezionato; premi Ctrl+C o ⌘C.",
  "status.copyFailed":
    "Copia non riuscita: il browser ha negato l'accesso agli appunti.",
  "pendingImports.conflict.returnToConflicts": "Torna ai conflitti di cartelle",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED": "Questa rinomina della cartella lascerebbe un file di film aggiuntivo fuori dalla cartella del titolo. Mantieni il nome della cartella oppure sposta il titolo con i suoi file aggiuntivi prima di rinominarlo.",
  "pendingImports.conflict.taskMissing": "Questa attività di risoluzione non è più disponibile. Controlla Attività per le sue operazioni di posizione o chiudi questo pannello di avanzamento.",
  "pendingImports.conflict.hideProgress": "Nascondi avanzamento",
  "pendingImports.conflict.showFiles": "Mostra file",
  "pendingImports.conflict.sampledFiles": "Viene mostrato solo un campione dei percorsi; i conteggi includono tutti i file.",
  "pendingImports.conflict.ownershipHelp": "Questo titolo possiede già {{folder}}. Visualizza l'anteprima di Adotta tutte o Mantieni una per sistemare le sue cartelle, oppure usa Correggi abbinamento se questa cartella appartiene a un altro titolo.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID": "Seleziona i conflitti di cartelle in sospeso da risolvere.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND": "Un conflitto selezionato non esiste più. Aggiorna la pagina.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED": "Questo conflitto non può essere risolto con questa procedura.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING": "Un file o una cartella del conflitto non esiste più. Ripristina l'accesso o esegui di nuovo la scansione della libreria.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY": "Il percorso di una cartella del conflitto punta a un file anziché a una directory.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED": "Scryer non ha il permesso di leggere un file o una cartella del conflitto.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED": "Impossibile leggere un file o una cartella del conflitto. Controlla l'accesso all'archiviazione e aggiorna l'anteprima.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED": "Impossibile preparare l'anteprima del conflitto. Aggiorna l'anteprima e, se l'errore persiste, controlla i log del server.",
  "pendingImports.conflict.actionableCount": "{{failed}} non possono essere risolti e verranno saltati.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE": "Una cartella si trova fuori dalle radici consentite o non è accessibile in modo sicuro.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED": "La proprietà della cartella è cambiata. Aggiorna l'anteprima.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING": "Mancano i media necessari per risolvere questo conflitto.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED": "I file o la proprietà delle cartelle sono cambiati. Aggiorna l'anteprima prima di applicare.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED": "Conferma le eliminazioni definitive elencate prima di continuare.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED": "Un file è cambiato dopo l'anteprima. Aggiorna l'anteprima.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE": "La destinazione del cestino non è disponibile. Ripristina l'accesso e riprova.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS": "Una cartella del conflitto contiene un film che indica un titolo diverso. Sposta ogni film nella propria cartella, quindi aggiorna l'anteprima.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA": "Questo titolo è diviso in parti, quindi mantenere un solo file rimuoverebbe gli altri. Usa invece Adotta tutte.",
  "pendingImports.conflict.select": "Seleziona conflitto",
  "pendingImports.conflict.adoptAll": "Adotta tutte",
  "pendingImports.conflict.keepOne": "Mantieni una",
  "pendingImports.conflict.title": "Risolvi i conflitti di cartelle",
  "pendingImports.conflict.policy": "Criterio per i media",
  "pendingImports.conflict.leftovers": "File rimanenti",
  "pendingImports.conflict.preserveAll": "Conserva tutti i file",
  "pendingImports.conflict.mediaOnly": "Conserva solo i file multimediali",
  "pendingImports.conflict.preview": "Aggiorna anteprima",
  "pendingImports.conflict.sampled": "Questo è un campione. I conteggi includono l'intera selezione.",
  "pendingImports.conflict.titleColumn": "Titolo",
  "pendingImports.conflict.primary": "File principale",
  "pendingImports.conflict.moveBytes": "Da spostare",
  "pendingImports.conflict.recycleBytes": "Da cestinare",
  "pendingImports.conflict.leftoverFiles": "File rimanenti",
  "pendingImports.conflict.renamedFiles": "{{count}} rinominati",
  "pendingImports.conflict.filesBytes": "{{count}} file · {{bytes}}",
  "pendingImports.conflict.apply": "Applica risoluzione",
  "pendingImports.conflict.permanentTitle": "Eliminare i file definitivamente?",
  "pendingImports.conflict.permanentDescription": "Nessun cestino è configurato. I {{count}} file in anteprima ({{bytes}}) verranno eliminati definitivamente. L'operazione non può essere annullata.",
  "pendingImports.conflict.permanentConfirm": "Elimina definitivamente",
  "pendingImports.conflict.previewFailed": "Impossibile visualizzare l'anteprima di questi conflitti. Riprova.",
  "pendingImports.conflict.applyFailed": "Impossibile avviare la risoluzione dei conflitti. Aggiorna l'anteprima e riprova.",
  "pendingImports.conflict.progress": "Risolti {{settled}} conflitti su {{total}}; {{failed}} non riusciti.",
  "pendingImports.conflict.completed": "Risoluzione terminata: {{settled}} su {{total}} risolti; {{failed}} non riusciti.",
  "pendingImports.conflict.progressUnavailable": "L'avanzamento non è temporaneamente disponibile. L'attività in background può proseguire; controlla Attività.",
  "pendingImports.conflict.operation": "Visualizza operazione {{id}}",
  "pendingImports.conflict.selectPage": "Seleziona i conflitti in questa pagina",
  "pendingImports.conflict.selected": "{{count}} selezionati",
  "pendingImports.conflict.selectedConflicts": "{{count}} sono conflitti di cartelle",
  "pendingImports.conflict.resolveSelected": "Risolvi selezionati",
  "move.operationType.FOLDER_CONSOLIDATION": "Consolidamento cartelle",
  "move.operationType.FOLDER_KEEP_ONE": "Mantieni una cartella",
  "settings.copyVerificationTitle": "Verifica della copia",
  "settings.copyVerificationScope": "Si applica alle importazioni dai client di download e agli spostamenti di librerie e radici. Rapida è l'impostazione predefinita. Scegli Completa quando sposti i dati da un disco che intendi cancellare.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Il file multimediale non è stato verificato e non può sostituire un file già presente nella libreria.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Questa playlist o questo file complementare richiede una verifica perché potrebbe dipendere da altri file.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Impossibile leggere il file multimediale. Controlla l’accesso alla sorgente e riprova.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "La struttura del file multimediale non è valida. Controlla il file sorgente prima di importarlo.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "Il file multimediale è crittografato e non è stato possibile verificarlo.",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE": "Questo file è contrassegnato come difettoso per il titolo, quindi non è stato importato.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED": "Impossibile controllare i file difettosi del titolo, quindi l'importazione attende una revisione.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer non può connettersi al gateway dei metadati perché l’orologio di sistema ha uno scarto superiore a 5 minuti. Sincronizza l’orologio di sistema e riavvia Scryer.",
  "initialAuth.title": "Configura l'accesso a Scryer",
  "initialAuth.description": "Prima di continuare, scegli se questa istanza richiede l'accesso.",
  "initialAuth.choose": "Come devono accedere le persone a Scryer?",
  "initialAuth.passwordMode": "Richiedi una password di amministratore",
  "initialAuth.noAuthMode": "Continua senza autenticazione",
  "initialAuth.environment": "L'ambiente di avvio limita la modalità di autenticazione disponibile.",
  "initialAuth.admin": "Imposta la password per admin. Usa almeno {{minLength}} caratteri.",
  "initialAuth.password": "Nuova password",
  "initialAuth.confirm": "Conferma password",
  "initialAuth.mismatch": "Le password non corrispondono.",
  "initialAuth.acknowledge": "Capisco che chiunque possa raggiungere questa istanza non autenticata può agire come amministratore. Le restrizioni di rete esistenti restano valide.",
  "initialAuth.networkHeading": "Chi può raggiungere Scryer?",
  "initialAuth.networkLocal": "Solo questo computer",
  "initialAuth.networkLocalBody": "Raggiungibile su localhost.",
  "initialAuth.networkOther": "Altri computer possono comunicare con Scryer",
  "initialAuth.networkOtherBody": "Altri dispositivi della tua rete possono raggiungere Scryer. Ha effetto dopo un riavvio.",
  "initialAuth.networkContainer": "L'accesso di rete dipende dalle porte pubblicate dal container.",
  "initialAuth.networkEnvironment": "Questa installazione fissa l'indirizzo di Scryer con SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning": "Senza autenticazione, chiunque nella tua rete possa raggiungere Scryer ottiene l'accesso completo da amministratore, e l'accesso non autenticato da altri computer è deprecato. Se altri computer devono usare Scryer, scegli invece “Richiedi una password di amministratore”.",
  "initialAuth.restartTitle": "Riavvia Scryer",
  "initialAuth.restartBody": "La configurazione è stata salvata. Gli altri computer potranno raggiungere Scryer dopo il riavvio.",
  "initialAuth.restartNow": "Riavvia ora",
  "initialAuth.restartLater": "Riavvia più tardi",
  "initialAuth.restarting": "Riavvio di Scryer…",
  "initialAuth.restartUnreachable": "Scryer non risponde da 45 secondi. Controlla l'output del server, quindi ricarica questa pagina.",
  "initialAuth.code": "Codice di configurazione",
  "initialAuth.codeHelp": "Trova il codice monouso nella console del server o nell'output del container/servizio. Sul desktop, apri logs/console.log nella cartella dei dati di Scryer. Il riavvio di Scryer sostituisce il codice.",
  "initialAuth.continue": "Salva password e continua",
  "initialAuth.continueWithout": "Conferma l'assenza di autenticazione e continua",
  "initialAuth.saving": "Salvataggio…",
  "initialAuth.loadFailed": "Impossibile caricare lo stato della configurazione dell'autenticazione. Riprova per continuare.",
  "initialAuth.retry": "Riprova",
  "initialAuth.saveFailed": "Impossibile salvare la configurazione dell'autenticazione.",
  "initialAuth.required": "Completa la configurazione dell'autenticazione prima di continuare.",
  "initialAuth.alreadyCompleted": "La configurazione dell'autenticazione è già stata completata. Aggiorna per continuare.",
  "initialAuth.replaceRequired": "Accedi con la password temporanea di amministratore e sostituiscila.",
  "initialAuth.invalidCode": "Inserisci il codice di configurazione dalla console del server o, sul desktop, da logs/console.log nella cartella dei dati di Scryer.",
  "initialAuth.rateLimited": "Troppi codici di configurazione errati. Attendi un minuto e riprova.",
  "initialAuth.modeConflict": "Questa scelta è in conflitto con l'ambiente di avvio o con la password fornita.",
  "initialAuth.acknowledgeRequired": "Conferma di voler continuare senza autenticazione.",
  "initialAuth.sessionExpired": "Questa sessione temporanea è scaduta. Accedi di nuovo per continuare.",
  "initialAuth.replacementTitle": "Scegli una nuova password",
  "initialAuth.replacementDescription": "L'accesso ha usato una password temporanea di amministratore. Sostituiscila con una password diversa che conosci solo tu.",
  "initialAuth.showPasswords": "Mostra password",
  "initialAuth.signOut": "Esci",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED": "Impossibile collegare l'account esterno.",
  "error.reason.CATALOG_TAG_INVALID": "Il tag del titolo non è valido.",
  "error.reason.NETWORK_BIND_HOST_INVALID": "Inserisci un indirizzo IP, come 127.0.0.1 o 192.168.1.20, senza porta.",
  "error.reason.NETWORK_BIND_ENV_PINNED": "SCRYER_BIND imposta l'indirizzo di Scryer su questa installazione, quindi non può essere modificato qui.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET": "Scegli un indirizzo o quello predefinito, non entrambi.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED": "Scryer usa già questa impostazione di rete, quindi non è necessario riavviare.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE": "Scryer non può riavviarsi da solo qui. Riavvialo nello stesso modo in cui lo hai avviato.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID": "Il catalogo dei profili di ritardo non è valido.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID": "Il criterio dei proxy attendibili non è valido.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID": "Il profilo di seeding non è valido.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE": "Il descrittore del plugin non è compatibile con questo SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID": "Il descrittore del plugin richiede permessi host non validi.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED": "Le chiavi API non sono supportate per le connessioni WebSocket.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED": "Per l'accesso WebSocket non autenticato è richiesta la prova del client web di Scryer.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID": "Un nome host consentito non è valido. Inserisci fino a 64 nomi host senza schema, porta o percorso.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT": "Questo elenco esclude il nome host usato da questa pagina, quindi salvarlo bloccherebbe l'accesso a questa pagina. Aggiungi prima quel nome.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY": "Aggiungi un proxy attendibile prima di considerare attendibili gli indirizzi inoltrati solo dai proxy attendibili.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED": "Scryer è stato raggiunto tramite un nome host che non è nell'elenco dei nomi host consentiti.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN": "L'URL dell'artefatto si risolve in una destinazione privata o comunque vietata.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE": "Impossibile risolvere l'host dell'artefatto.",
  "error.reason.INDEXER_CATEGORY_MISMATCH": "La categoria dell'indexer non corrisponde al soggetto della release.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING": "I sottotitoli scene sono ancora in preparazione",
  "importHistory.skipReason.ALREADY_IMPORTED": "Già importato",
  "importHistory.skipReason.DUPLICATE_FILE": "File duplicato",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED": "Bloccato da una regola post-download",
  "importHistory.skipReason.POLICY_MISMATCH": "Non corrisponde al criterio di importazione",
  "importHistory.skipReason.UNRESOLVED_IDENTITY": "Impossibile determinare l'identità del titolo",
  "importHistory.skipReason.UNPARSEABLE_EPISODE": "Impossibile identificare l'episodio",
  "importHistory.skipReason.NO_VIDEO_FILES": "Nessun file video trovato",
  "importHistory.skipReason.UNWANTED_EXECUTABLES": "Il download contiene eseguibili indesiderati",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "Il download è ancora in corso",
  "importHistory.skipReason.SOURCE_CHANGED": "L'origine è cambiata dopo l'ispezione",
  "importHistory.skipReason.SOURCE_UNAVAILABLE": "L'origine non è temporaneamente disponibile",
  "importHistory.skipReason.DISK_FULL": "Spazio su disco insufficiente",
  "importHistory.skipReason.PERMISSION_DENIED": "Permesso negato",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Password dell'archivio richiesta",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED": "Estrattore di archivi richiesto",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT": "Tempo scaduto per l'estrazione dell'archivio",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED": "L'estrazione dell'archivio è bloccata finché non riprovi",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT": "La cartella del titolo richiede attenzione",
  "error.reason.LIST_SOURCE_RATE_LIMITED": "Il provider della lista ha chiesto di ridurre le richieste.",
  "error.reason.LIST_SOURCE_UNAVAILABLE": "Impossibile raggiungere il provider della lista.",
  "error.reason.LIST_SOURCE_FAILED": "Il provider non ha restituito una lista leggibile.",
  "error.fallback.accountSecurityVerificationFailed": "Verifica di sicurezza dell'account non riuscita.",
  "error.fallback.connectedAppCouldNotBeRevoked": "Impossibile revocare l'app collegata.",
  "error.fallback.connectedAppsCouldNotBeLoaded": "Impossibile caricare le app collegate.",
  "error.fallback.connectionFailed": "Connessione non riuscita",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart": "Connessione riuscita, ma impossibile avviare il rilevamento di Prowlarr",
  "error.fallback.connectionTestFailed": "Test di connessione non riuscito",
  "error.fallback.embyConnectTestFailed": "Test di Emby Connect non riuscito",
  "error.fallback.failedToCompleteSetup": "Impossibile completare la configurazione",
  "error.fallback.failedToCreateLibrary": "Impossibile creare la libreria",
  "error.fallback.failedToFinalizeImport": "Impossibile finalizzare l'importazione",
  "error.fallback.failedToLoadImportActivity": "Impossibile caricare l'attività di importazione.",
  "error.fallback.failedToLoadImportProgress": "Impossibile caricare l'avanzamento dell'importazione",
  "error.fallback.failedToLoadPreview": "Impossibile caricare l'anteprima",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus": "Impossibile caricare lo stato del rilevamento di Prowlarr",
  "error.fallback.failedToLoadQueue": "Impossibile caricare la coda.",
  "error.fallback.failedToLoadWarmupProgress": "Impossibile caricare l'avanzamento del controllo preliminare",
  "error.fallback.failedToRestartProwlarrDiscovery": "Impossibile riavviare il rilevamento di Prowlarr",
  "error.fallback.failedToSave": "Impossibile salvare",
  "error.fallback.failedToUpdateFacetVisibility": "Impossibile aggiornare i tipi di media mostrati.",
  "error.fallback.failedToUpdateSponsorPreference": "Impossibile aggiornare la preferenza Sponsor.",
  "error.fallback.importFailed": "Importazione non riuscita",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain": "L'esito della creazione è incerto. Ricarica le applicazioni OAuth prima di riprovare.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI": "Questa richiesta OAuth ha un client o un URI di reindirizzamento non valido.",
  "error.fallback.unableToAuthorizeThisIntegration": "Impossibile autorizzare questa integrazione.",
  "error.fallback.unableToCancelImport": "Impossibile annullare l'importazione.",
  "error.fallback.unableToCreateAPIKey": "Impossibile creare la chiave API.",
  "error.fallback.unableToDeleteOAuthApplication": "Impossibile eliminare l'applicazione OAuth.",
  "error.fallback.unableToLoadAPIKeys": "Impossibile caricare le chiavi API.",
  "error.fallback.unableToLoadOAuthApplications": "Impossibile caricare le applicazioni OAuth.",
  "error.fallback.unableToRevokeAPIKey": "Impossibile revocare la chiave API.",
  "error.fallback.unableToSaveOAuthApplication": "Impossibile salvare l'applicazione OAuth.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING": "È in corso un'altra ricerca. Attendi che finisca o annullala prima di avviare questa ricerca.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED": "Il ciclo di reindirizzamenti dell'artefatto di download si è esaurito.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED": "L'artefatto di download ha superato il limite di reindirizzamenti.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP": "Il reindirizzamento dell'artefatto di download è entrato in un ciclo.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED": "I reindirizzamenti degli artefatti di download devono usare URL HTTP(S) o magnet.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE": "Il download dell'artefatto non è supportato: non è collegato alcun risolutore di artefatti dell'indexer.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE": "La ricerca automatica richiede un titolo.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM": "La ricerca automatica richiede un titolo e non può selezionare un elemento ricercato.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE": "Il limite di banda deve essere zero o superiore.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID": "L'invio canonico del download richiede un ID di download.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "L'ID del client è obbligatorio.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED": "Il test di connessione non è supportato per questo tipo di client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID": "La destinazione del reindirizzamento dell'artefatto di download non era valida.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION": "Il reindirizzamento dell'artefatto di download non indicava una destinazione.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED": "La release non ha un artefatto di download da recuperare.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED": "L'URL di download è stato risolto, ma il risultato non era un NZB, un URI magnet o un file torrent.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID": "L'URL dell'artefatto di download non è valido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID": "Il client di download non ha un URL di base valido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID": "JSON di configurazione del client di download non valido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND": "Impossibile trovare la configurazione del client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd richiede una chiave API oppure nome utente e password.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED": "Il client di download è disattivato.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED": "Impossibile calcolare l'URL di base dalla configurazione: l'host è obbligatorio.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND": "Impossibile trovare l'elemento del client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND": "Impossibile trovare il client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND": "Nessun client di download configurato per questo tipo.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED": "Questo tipo di client di download non è supportato.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE": "Il client di download manca o è disattivato.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY": "Devi fornire almeno un campo di configurazione del client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN": "L'URL non deve includere credenziali incorporate.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED": "L'URL deve includere un host.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "URL non valido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED": "L'URL deve usare http o https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE": "Il downloader HTTP richiede un percorso assoluto per la directory di download.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY": "La directory di download non è una directory.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE": "La directory di download non è scrivibile.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED": "Il downloader HTTP richiede una directory di download.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE": "La directory di download non è raggiungibile.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE": "Un download non può essere messo in pausa.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE": "Un download non può essere ripreso.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH": "L'URL di download tramite proxy non corrisponde all'origine dell'indexer assegnata.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED": "Il proxy assegnato al client di download è disattivato.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND": "Impossibile trovare il proxy di download.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE": "Il client di download selezionato non è più idoneo. Aggiorna l'instradamento e riprova.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL": "L'origine del download deve essere un URL NZB.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED": "Per mettere in coda un download serve un'indicazione dell'origine.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND": "Invio del download non trovato.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "Valore dell'episodio non valido.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED": "I reindirizzamenti degli artefatti di download devono usare URL HTTP(S).",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED": "Questo download è già stato inviato al downloader HTTP.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND": "Impossibile trovare il download HTTP.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE": "La coda del downloader HTTP non è scrivibile.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE": "Impossibile esaminare la coda del downloader HTTP.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE": "Un'impostazione del downloader HTTP è fuori dall'intervallo consentito.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED": "Tipo di media non supportato per la ricerca per ID.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED": "È richiesta un'origine dell'artefatto dell'indexer.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "L'URL di base dell'indexer non è valido.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Per aggiornare le funzionalità dell'indexer serve il suo URL di base.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED": "All'aggiornamento delle capacità dell'indexer non è stato fornito il proxy assegnato; l'invio diretto viene rifiutato.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Le impostazioni dell'indexer non sono valide.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND": "Impossibile trovare la configurazione dell'indexer.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID": "Cursore degli errori dell'indexer non valido.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED": "La mappatura dell'indexer è cambiata; aggiorna l'instradamento e riprova.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "Impossibile trovare l'indexer.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED": "Questo provider di indexer non è supportato.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED": "Il proxy è disattivato per questo indexer.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND": "Impossibile trovare il proxy dell'indexer.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM": "L'indexer ha restituito un elemento diverso; l'invio viene rifiutato.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE": "L'indexer ha restituito una pagina diversa; l'invio viene rifiutato.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE": "L'instradamento degli indexer non è disponibile.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE": "Le impostazioni dell'indexer sono cambiate durante la convalida; ricarica e riprova.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY": "Devi fornire almeno un campo di configurazione dell'indexer.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL": "Un magnet richiede il protocollo torrent.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT": "L'invio della ricerca del ciclo di vita richiede un intento di ricevuta accettato.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID": "L'invio della ricerca del ciclo di vita richiede un ID di esecuzione del job preallocato.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND": "Titolo abbinato non trovato.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING": "Gli episodi corrispondenti sono in pausa o già in download. Riprendi l'acquisizione in pausa o attendi il termine del download.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT": "L'instradamento non consente alcun client di download compatibile e attivo.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "L'ID del job NZBGet non è valido.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED": "L'impostazione KeepHistory di NZBGet è 0, quindi i download completati vengono rimossi prima che Scryer possa importarli. Imposta KeepHistory ad almeno 1 in NZBGet.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE": "NZBGet non supporta la firma di questa richiesta.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "L'ID della coda NZBGet non è valido.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED": "Questa versione di NZBGet è troppo vecchia. Scryer richiede NZBGet 12.0 o successivo.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE": "L'artefatto NZB risolto supera il limite di dimensione.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED": "Il contenuto del download NZB è un file compresso non supportato; si possono preparare solo NZB semplici, gzip, zlib o zstd.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED": "Impossibile decomprimere il contenuto NZB compresso.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML": "Il contenuto del download NZB non sembrava XML.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID": "L'elemento radice del contenuto del download NZB deve essere <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED": "Decodifica del testo XML dell'NZB non riuscita.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT": "Il contenuto del download NZB include dati fuori dal suo elemento radice.",
  "error.reason.ACQUISITION_NZB_XML_INVALID": "Il contenuto del download NZB non era XML valido: fine del file inattesa.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID": "Il nome di output non è un semplice nome di file.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED": "Sono obbligatori l'ID del job e la password sostitutiva.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE": "L'acquisizione è in pausa per i contenuti coperti da questa release. Riprendila prima di cercare.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING": "L'acquisizione è stata messa in pausa mentre questa ricerca era in attesa. Riprendila prima di cercare.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED": "Prowlarr ha rifiutato le credenziali configurate.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID": "La configurazione di Prowlarr non è valida.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED": "Le configurazioni padre di Prowlarr servono solo alla gestione; cerca tramite gli indexer figli sincronizzati.",
  "httpRelease.refusal.detailsUnavailable":
    "I dettagli di questa release non sono più disponibili. Ripeti la ricerca per scaricarla.",
  "httpRelease.refusal.live":
    "Questa release è una diretta e non può essere scaricata.",
  "httpRelease.refusal.upcoming":
    "Questa release non è ancora stata pubblicata.",
  "httpRelease.refusal.removed":
    "Questa release è stata rimossa dal fornitore.",
  "httpRelease.refusal.unsupportedTransport":
    "Questa release non è offerta in una forma che il downloader HTTP può scaricare.",
  "httpRelease.refusal.separateTracks":
    "Questa release è offerta solo come tracce audio e video separate, che non possono essere unite.",
  "httpRelease.refusal.noMediaResource":
    "Questa release non ha alcun file multimediale da scaricare.",
  "httpRelease.refusal.noSubtitleResource":
    "Per questa release non sono offerti sottotitoli in una lingua desiderata.",
  "titleDelete.refusal.selection": "Seleziona titoli senza duplicati.",
  "titleDelete.refusal.busy": "È già in corso un’eliminazione.",
  "titleDelete.refusal.preview":
    "Aggiorna e conferma l’anteprima di eliminazione.",
  "titleDelete.refusal.confirmation":
    "Digita DELETE per confermare l’eliminazione.",
  "titleDelete.refusal.boundary":
    "La cartella del titolo deve trovarsi all’interno di una radice della libreria, non essere la radice stessa.",
  "titleDelete.refusal.ownership":
    "Impossibile verificare a quale titolo appartiene la cartella. I file sono stati conservati.",
  "titleDelete.refusal.layout":
    "La cartella o il suo contenuto non possono essere eliminati in sicurezza come un solo titolo.",
  "titleDelete.refusal.unavailable":
    "Una radice della libreria non è disponibile. Ripristina l’accesso e aggiorna l’anteprima.",
  "titleDelete.refusal.outsideRoots":
    "Il percorso del file è esterno a tutte le radici della libreria configurate. Correggi le radici della libreria o la cartella del titolo e aggiorna l’anteprima.",
  "queue.attention.downloadPasswordRetry":
    "Un nuovo tentativo con password del download è in attesa di riconciliazione. Rimuovi questo download se il client non ha più il processo.",
  "titleDelete.refusal.recycle":
    "Il titolo è stato eliminato, ma alcune voci del cestino non sono state rimosse.",
  "titleDelete.refusal.retry":
    "Pulizia del catalogo non riuscita. Ottieni una nuova anteprima prima di riprovare.",
  "settings.downloadClientHttpDownloadDir": "Cartella di download",
  "settings.downloadClientHttpDownloadDirHelp":
    "Dove vengono scritti i file completati e le loro parti, come Scryer vede il percorso. Scryer conserva la coda di questo downloader in una cartella .scryer-http al suo interno.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "Download simultanei",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Quante release vengono scaricate contemporaneamente (da 1 a 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Connessioni per host",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Quanti download possono leggere dallo stesso server contemporaneamente (da 1 a 8).",
  "settings.downloadClientHttpBandwidthLimit": "Limite di banda (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Limita il download verso questo computer, condiviso da tutti i download di questo client. Vuoto o 0 significa illimitato.",
  "settings.downloadClientTorboxApiKey": "Token API",
  "settings.downloadClientTorboxApiKeyHelp":
    "Il token API dell'account TorBox.",
  "settings.downloadClientTorboxCachedOnly": "Solo in cache",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Rifiuta i download che TorBox non ha già in cache.",
  "httpRelease.refusal.filePathInvalid":
    "Un file di questo download ha un percorso che non può essere salvato nella sua cartella di download.",
  "httpRelease.refusal.tooManyFiles":
    "Questo download ha più file di quanti un download possa contenerne.",
  "httpRelease.refusal.linkKeyInvalid":
    "Un file di questo download non ha un riferimento di link utilizzabile.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Un file di questo download richiede un link che questo downloader non può ottenere.",
  "httpRelease.refusal.linkRefused":
    "Il server ha continuato a rifiutare i link di download di un file.",
  "httpRelease.refusal.linkUnavailable":
    "Nessun link di download è diventato disponibile per un file.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox ha rifiutato il token API.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "Il piano TorBox non include questa funzione.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "L'account TorBox ha raggiunto il limite di download attivi.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "L'account TorBox è in un periodo di attesa e non accetta ancora nuovi download.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "L'account TorBox ha raggiunto il limite mensile di download.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "È stato raggiunto il limite orario di nuovi download TorBox.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Questo download è più grande di quanto consenta il piano TorBox.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox non ha questo download in cache e questo client accetta solo download in cache.",
  "error.reason.TORBOX_INVALID_TORRENT":
    "TorBox non è riuscito a leggere il torrent.",
  "error.reason.TORBOX_INVALID_NZB": "Impossibile leggere l'NZB.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "Questo download è già nell'account TorBox.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox non ha questo elemento.",
  "error.reason.TORBOX_LINK_OFFLINE": "Il link di download TorBox è offline.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox sta limitando la frequenza con cui accetta richieste.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox non è disponibile.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox ha segnalato un file di questo download come infetto.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox offre un file di questo download solo come archivio zip.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Questo download TorBox non contiene file video.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox segnala che questo download non è riuscito.",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox non ha più questo download.",
  "error.reason.TORBOX_STALLED": "Questo download è bloccato su TorBox.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "I nomi dei file di questo download TorBox non possono essere salvati su questo sistema.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Questa release non ha link magnet, file torrent o NZB da inviare a TorBox.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox non supporta questa azione per questo download.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Questo client TorBox non ha questo download.",
  "error.reason.TORBOX_TOKEN_REQUIRED": "Il client TorBox non ha un token API.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "L’account TorBox contiene più elementi di quanti Scryer ne controlli per un nuovo download. Rimuovi alcuni elementi in TorBox.",
  "settings.publicUrlTitle": "URL pubblico",
  "settings.publicUrlHelp":
    "L’indirizzo che persone e servizi usano per raggiungere Scryer, ad esempio https://scryer.example.com. Il collegamento degli account e OAuth applicano una modifica subito; le passkey dopo il riavvio di Scryer.",
  "settings.publicUrlLabel": "URL pubblico",
  "settings.publicUrlEnvironmentLocked":
    "Impostato da SCRYER_PUBLIC_URL. Modifica la variabile d’ambiente per cambiarlo.",
  "settings.publicUrlInvalid":
    "L’URL pubblico configurato non è valido e non viene usato: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Inserisci un URL http o https assoluto, ad esempio https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "L’URL pubblico deve indicare un solo host, non un carattere jolly.",
  "settings.publicUrlError.credentials":
    "L’URL pubblico non deve includere nome utente o password.",
  "settings.publicUrlError.query_or_fragment":
    "L’URL pubblico non deve includere una query string o un frammento.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer è servito alla radice, quindi l’URL pubblico non deve includere un percorso.",
  "settings.publicUrlError.path_mismatch":
    "Il percorso dell’URL pubblico deve essere vuoto o corrispondere al percorso base di Scryer.",
  "settings.publicUrlError.environment_locked":
    "L’URL pubblico è impostato da SCRYER_PUBLIC_URL e non può essere modificato qui.",
  "settings.publicUrlError.save_and_reset":
    "Salva un URL pubblico oppure cancellalo, non entrambe le cose.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Questa modifica fa smettere di funzionare le passkey registrate. Confermala per salvare.",
  "settings.publicUrlPasskeyRestart":
    "Le passkey adottano una modifica dell’URL pubblico dopo il riavvio di Scryer.",
  "settings.publicUrlClear": "Cancella URL pubblico",
  "settings.publicUrlSaved": "URL pubblico salvato.",
  "settings.publicUrlLoadError": "Impossibile caricare l’URL pubblico.",
  "settings.publicUrlSaveError": "Impossibile salvare l’URL pubblico.",
  "settings.publicUrlEffectiveValues": "Valori effettivi",
  "settings.publicUrlColumnSetting": "Impostazione",
  "settings.publicUrlColumnValue": "Valore",
  "settings.publicUrlColumnSource": "Origine",
  "settings.publicUrlEffective": "URL pubblico",
  "settings.publicUrlBasePath": "Percorso base",
  "settings.publicUrlBindAddress": "Indirizzo di ascolto",
  "settings.publicUrlTrustedProxies": "Proxy attendibili",
  "settings.publicUrlPasskeyRpId": "ID relying party delle passkey",
  "settings.publicUrlPasskeyRpOrigin": "Origine delle passkey",
  "settings.publicUrlNotSet": "Non impostato",
  "settings.publicUrlSourceEnvironment": "Ambiente",
  "settings.publicUrlSourceSettings": "Impostazioni salvate",
  "settings.publicUrlSourceDefault": "Predefinito",
  "settings.publicUrlSourcePublicUrl": "URL pubblico",
  "settings.publicUrlPasskeyWarningTitle":
    "Le passkey esistenti smetteranno di funzionare",
  "settings.publicUrlPasskeyWarningChanged":
    "Ci sono passkey registrate per {{rpId}}. Dopo il prossimo riavvio le passkey passano a {{nextRpId}} e nessuna passkey esistente potrà più accedere.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Ci sono passkey registrate per {{rpId}}. Questo URL pubblico non supporta le passkey (serve un nome di dominio https, oppure localhost), quindi dopo il prossimo riavvio le passkey vengono disattivate e nessuna passkey esistente potrà più accedere.",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}} utenti hanno passkey. {{passkeyOnly}} di loro non hanno un’app di autenticazione come secondo fattore e resteranno bloccati: non potranno accedere finché i loro fattori non verranno reimpostati.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer non è riuscito a contare le passkey registrate; considera che alcuni utenti resteranno bloccati.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Per ripristinare l’accesso, un amministratore che può ancora accedere può aprire {{users}} e usare {{reset}} per ogni utente bloccato; oppure ripristina l’URL pubblico e riavvia Scryer; oppure avvia Scryer con SCRYER_RECOVERY_ADMIN_PASSWORD per accedere come amministratore di ripristino.",
  "settings.publicUrlPasskeyWarningConfirm": "Salva comunque",
  "scoring.mandatoryRejection": "Requisito obbligatorio non soddisfatto",
  "scoring.finalScoreRejection": "Punteggio finale rifiutato",
  "settings.refFnBlockScore":
    "Restituisce -10000 come penalità compensabile da altri punteggi",
  "label.ready": "Pronto",
  "label.moreInfo": "Altre informazioni",
  "label.search": "Ricerca",
  "label.autoSearch": "Ricerca automatica",
  "label.interactiveSearch": "Ricerca interattiva",
  "label.interactive": "Interattiva",
  "label.searching": "Ricerca in corso",
  "help.autoSearchTooltip":
    "Cerca automaticamente e accoda l'ultima release corrispondente per questo elemento.",
  "help.interactiveSearchTooltip":
    "Cerca ora e apri il selettore di release per scegliere cosa accodare.",
  "series.searchSeason": "Cerca pack stagione",
  "help.seasonSearchTooltip":
    "Cerca negli indexer un pack stagione per questa stagione.",
  "label.refresh": "Aggiorna",
  "label.refreshing": "Aggiornamento…",
  "label.save": "Salva",
  "label.saving": "Salvataggio…",
  "label.loading": "Caricamento…",
  "label.moveUp": "Sposta su",
  "label.moveDown": "Sposta giù",
  "label.update": "Aggiorna",
  "label.name": "Nome",
  "label.load": "Carica",
  "label.edit": "Modifica",
  "label.delete": "Elimina",
  "label.actions": "Azioni",
  "label.create": "Crea",
  "label.cancel": "Annulla",
  "folderBrowser.selectPath": "Seleziona percorso",
  "folderBrowser.go": "Vai",
  "folderBrowser.descriptionFileOrFolder":
    "Sfoglia i percorsi sull'host Scryer e seleziona un file o una cartella.",
  "folderBrowser.descriptionFile":
    "Sfoglia i percorsi sull'host Scryer e seleziona un file.",
  "folderBrowser.descriptionFolder":
    "Sfoglia i percorsi sull'host Scryer e seleziona una cartella.",
  "folderBrowser.loading": "Caricamento cartelle",
  "folderBrowser.emptyFilesAndFolders": "Nessun file o sottodirectory",
  "folderBrowser.emptyFolders": "Nessuna sottodirectory",
  "folderBrowser.error": "Impossibile sfogliare il percorso.",
  "folderBrowser.browseRoot": "Sfoglia /",
  "folderBrowser.selectFolder": "Seleziona cartella",
  "folderBrowser.newFolder": "Nuova cartella",
  "folderBrowser.newFolderName": "Nome cartella",
  "folderBrowser.create": "Crea",
  "folderBrowser.newFolderFailed": "Impossibile creare la cartella.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED":
    "Inserisci un nome per la cartella.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Questo nome è riservato e non può essere usato per una cartella.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'I nomi delle cartelle non possono contenere / \\ : * ? " < > | né caratteri di controllo.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "I nomi delle cartelle non possono terminare con un punto.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "I nomi delle cartelle non possono iniziare con un punto, altrimenti la cartella sarebbe nascosta.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "Questo nome è troppo lungo per questa unità.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Questa unità non accetta questo nome. Prova con uno più semplice.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Scegli un percorso di cartella assoluto.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "La cartella corrente non esiste più o non è raggiungibile.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "Il percorso corrente è un file, non una cartella.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Qui esiste già un file o una cartella con questo nome. Alcune unità non distinguono tra maiuscole e minuscole.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer non ha il permesso di creare cartelle qui. Controlla i permessi della cartella per l'utente con cui viene eseguito Scryer (PUID e PGID in Docker).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Questa unità è di sola lettura. Se Scryer viene eseguito in Docker, verifica che il volume non sia montato in sola lettura (:ro).",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "L'unità è piena oppure la quota di spazio è esaurita.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Questa cartella contiene già il numero massimo di sottocartelle consentito dalla sua unità.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "In questa posizione non è possibile creare cartelle.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "L'unità o la condivisione di rete non risponde. Verifica che sia collegata e montata.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer non è riuscito a creare la cartella. I dettagli sono nel log del server.",
  "label.clear": "Cancella",
  "label.add": "Aggiungi",
  "label.remove": "Rimuovi",
  "label.yes": "Sì",
  "label.no": "No",
  "label.filter": "Filtro",
  "label.filters": "Filtri",
  "label.enabled": "Abilitato",
  "label.disabled": "Disabilitato",
  "label.createEnabled": "Crea abilitata",
  "label.createDisabled": "Crea disabilitata",
  "unit.seconds": "secondi",
  "label.enable": "Abilita",
  "label.disable": "Disabilita",
  "label.version": "Versione",
  "label.type": "Tipo",
  "label.title": "Titolo",
  "label.status": "Stato",
  "label.testConnection": "Prova connessione",
  "external.openOn": "Apri su {{site}}",
  "label.unknown": "Sconosciuto",
  "label.deleting": "Eliminazione…",
  "label.default": "predefinito",
  "label.language": "Lingua",
  "label.unknownType": "tipo sconosciuto",
  "label.yearUnknown": "anno sconosciuto",
  "label.noArt": "nessuna copertina",
  "color.magenta": "Magenta",
  "nav.dashboard": "Dashboard",
  "nav.movies": "Film",
  "nav.series": "Serie",
  "nav.anime": "Anime",
  "nav.activity": "Attività",
  "nav.calendar": "Calendario",
  "nav.settings": "Impostazioni",
  "nav.library": "Libreria",
  "nav.import": "Importare",
  "nav.requests": "Richieste",
  "nav.logs": "Log",
  "nav.serviceLogs": "Log del servizio",
  "nav.auditLogs": "Log di audit",
  "nav.users": "Utenti",
  "nav.securityAccess": "Sicurezza e accesso",
  "nav.mobileTitle": "Navigazione Scryer",
  "nav.mobileDescription": "Navigazione principale di Scryer",
  "nav.mobileTrigger": "Apri navigazione",
  "nav.group.overview": "Panoramica",
  "nav.group.catalogs": "Cataloghi",
  "nav.group.requests": "Richieste",
  "nav.group.automation": "Automazione",
  "nav.group.integrations": "Integrazioni",
  "nav.group.system": "Sistema",
  "nav.group.more": "Altro",

  "dashboard.commandDescription": "Panoramica operativa",
  "dashboard.greetingMorning": "Buongiorno, {{name}}",
  "dashboard.greetingAfternoon": "Buon pomeriggio, {{name}}",
  "dashboard.greetingEvening": "Buonasera, {{name}}",
  "dashboard.attentionCount": "{{count}} elementi richiedono attenzione",
  "dashboard.attentionCountOne": "1 elemento richiede attenzione",
  "dashboard.allClear": "Tutto funziona correttamente.",
  "dashboard.sourceRequests": "richieste",
  "dashboard.sourceImports": "importazioni",
  "dashboard.sourcePlugins": "plugin",
  "dashboard.sourceIndexers": "indicizzatori",
  "dashboard.pluginUpdateCount": "{{count}} aggiornamenti dei plugin",
  "dashboard.pluginUpdateCountOne": "1 aggiornamento del plugin",
  "dashboard.pluginBreaking": "Incompatibile",
  "dashboard.pluginUpdateAll": "Aggiorna tutto",
  "dashboard.pluginManage": "Gestisci",
  "dashboard.statLibrary": "Libreria",
  "dashboard.statWindow": "24 h",
  "dashboard.metricMovies": "film",
  "dashboard.metricSeries": "serie",
  "dashboard.metricAnime": "anime",
  "dashboard.metricQueued": "in coda",
  "dashboard.metricUpgrades": "miglioramenti",
  "dashboard.metricImported": "importati",
  "dashboard.metricFailed": "falliti",
  "dashboard.deltaHint": "Variazione rispetto alle 24 ore precedenti",
  "dashboard.manualImports": "Importazioni manuali",
  "dashboard.recentlyImported": "Importati di recente",
  "dashboard.storage": "Archiviazione",
  "dashboard.activeQueue": "Coda attiva",
  "dashboard.viewAll": "Tutti",
  "dashboard.approveRequest": "Approva {{name}}",
  "dashboard.dismissRequest": "Ignora {{name}}",
  "dashboard.upgradeBadge": "Upgrade",
  "dashboard.emptyRequests": "Nessuna richiesta in attesa.",
  "dashboard.emptyImports": "Nessuna importazione richiede attenzione.",
  "dashboard.emptyImported": "Non è ancora stato importato nulla.",
  "dashboard.emptyIndexers": "Nessun indicizzatore configurato.",
  "dashboard.emptyClients": "Nessun client di download configurato.",
  "dashboard.emptyStorage": "Nessuna cartella radice configurata.",
  "dashboard.emptyQueue": "Nessun download in corso.",
  "dashboard.columnIndexer": "Indicizzatore",
  "dashboard.columnSearch": "Ricerche",
  "dashboard.columnGrab": "Acquisizioni",
  "dashboard.columnFail": "Errori",
  "dashboard.columnQuota": "Quota",
  "dashboard.columnStatus": "Stato",
  "dashboard.columnClient": "Client",
  "dashboard.columnActive": "Attivi",
  "dashboard.columnQueue": "Coda",
  "dashboard.healthCount": "{{healthy}}/{{total}} integri",
  "dashboard.erroringCount": "{{count}} in errore",
  "dashboard.erroringCountOne": "1 in errore",
  "dashboard.downCount": "{{count}} non attivi",
  "dashboard.downCountOne": "1 non attivo",
  "dashboard.unmetered": "Senza quota",
  "dashboard.statusOk": "OK",
  "dashboard.statusError": "Errore",
  "dashboard.rootCount": "{{count}} radici",
  "dashboard.rootCountOne": "1 radice",
  "dashboard.storageFree": "{{size}} liberi",
  "dashboard.storageUnavailable": "Utilizzo non disponibile",
  "dashboard.storageUsage": "{{used}}/{{total}} TB",
  "dashboard.tagLow": "BASSO",
  "dashboard.tagCrit": "CRIT",
  "dashboard.queueCount": "{{count}} attivi",
  "dashboard.queueCountOne": "1 attivo",
  "settings.profile": "Profilo",
  "settings.general": "Generali",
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
  "settings.users": "Utenti",
  "settings.indexers": "Indexer",
  "settings.indexerSearch": "Ricerca indexer",
  "settings.pluginBeta": "Beta",
  "settings.proxies": "Proxy",
  "settings.proxyUsername": "Nome utente",
  "settings.proxyPassword": "Password",
  "settings.proxyCredentialsStored": "Credenziali impostate",
  "settings.proxyCredentialUnchanged": "Invariato",
  "settings.proxyClearCredentials": "Cancella le credenziali salvate",
  "settings.proxyCredentialsHelp":
    "Le credenziali sono salvate cifrate e non vengono più mostrate. Lascia entrambi i campi vuoti se il proxy non ne richiede.",
  "settings.proxyCredentialsStoredHelp":
    "Per questo proxy sono salvate delle credenziali. Lascia i campi vuoti per mantenerle oppure inserisci nuovi valori per sostituirle.",
  "settings.proxyRemoteDns": "Risolvi il DNS sul proxy",
  "settings.proxyRemoteDnsHelp":
    "Risolvere il DNS sul proxy è il comportamento socks5h: è il proxy a risolvere i nomi host di destinazione, non questa macchina.",
  "settings.proxiesHelp":
    "I proxy trasportano il traffico degli indexer e dei client di download a cui vengono assegnati. Un solver risponde alle sfide del browser, un proxy standard è un hop HTTP o SOCKS e un tunnel stabilisce il proprio trasporto.",
  "settings.proxyFamilySolver": "Solver",
  "settings.proxyFamilyStandard": "Standard",
  "settings.proxyFamilyTunnel": "Tunnel",
  "settings.proxyFamilyOther": "Altro",
  "settings.proxyHealth": "Stato",
  "settings.proxyLastError": "Ultimo errore",
  "settings.proxyHealthHealthy": "Integro",
  "settings.proxyHealthUnhealthy": "Non integro",
  "settings.proxyEmpty": "Nessun proxy configurato.",
  "settings.proxyTest": "Prova",
  "settings.proxyTimeout": "Timeout",
  "settings.proxyCreateNew": "Collega proxy",
  "settings.proxyCreate": "Crea proxy",
  "settings.proxyUpdate": "Aggiorna proxy",
  "settings.proxyDeleteConfirmDescription": "Eliminare il proxy {{name}}?",
  "settings.proxyValidation": "Nome e URL di base sono obbligatori.",
  "settings.proxyEndpoint": "Endpoint",
  "settings.proxyEndpointHelp":
    "ssh://host:porta. Se la ometti viene usata la porta 22.",
  "settings.proxyAssignment": "Proxy",
  "settings.proxyDirect": "Diretto (nessun proxy)",
  "settings.proxyMissing": "Proxy mancante",
  "settings.proxyMissingHelp": "Il proxy assegnato non è stato trovato.",
  "settings.proxyDisabledHelp": "Il proxy assegnato è disattivato.",
  "settings.proxyDisabledSuffix": "(disattivato)",
  "settings.proxyClearPassword": "Rimuovi la password salvata",
  "settings.proxyTunnelAuthHelp":
    "SSH richiede un nome utente e una chiave privata Ed25519. L’autenticazione con password non è supportata.",
  "settings.proxyPrivateKey": "Chiave privata",
  "settings.proxyPrivateKeyHelp":
    "sono supportate solo chiavi private Ed25519; generane una con `ssh-keygen -t ed25519` e incolla qui la chiave privata OpenSSH",
  "settings.proxyPrivateKeyStored": "Chiave privata impostata",
  "settings.proxyPrivateKeyUnchanged":
    "È salvata una chiave privata. Incollane una nuova per sostituirla.",
  "settings.proxyClearPrivateKey": "Rimuovi la chiave privata salvata",
  "settings.proxyPrivateKeyPassphrase": "Passphrase della chiave",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Serve solo se la chiave privata è protetta da passphrase.",
  "settings.proxyHostKey": "Chiave host",
  "settings.proxyHostKeyPinnedAt": "Fissata il {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Non ancora fissata. La prima connessione riuscita fissa la chiave host del server.",
  "settings.proxyHostKeyReset": "Reimposta la chiave host",
  "settings.proxyHostKeyResetDescription":
    "Dimentica la chiave host fissata. La connessione successiva si fiderà di quella offerta dal server e la fisserà: fallo solo se sai che la chiave del server è davvero cambiata.",
  "settings.proxyValidationTunnelUsername":
    "Un tunnel richiede un nome utente.",
  "settings.proxyValidationTunnelAuth":
    "Un tunnel SSH richiede una chiave privata Ed25519.",
  "settings.downloadClientProxyHelp":
    "Si può assegnare qualsiasi tipo di proxy. Un solver non ha effetto su un client nativo, le cui richieste non partono da un plugin.",
  "status.proxyCreated": "Proxy creato.",
  "status.proxyUpdated": "Proxy aggiornato.",
  "status.proxyDeleted": "Proxy {{name}} eliminato.",
  "status.proxyTestPassed": "Prova del proxy riuscita.",
  "status.proxyTestFailed": "Prova del proxy fallita.",
  "status.editingProxy": "Modifica del proxy {{name}}.",
  "status.proxyHostKeyReset":
    "Chiave host reimpostata per {{name}}. La prossima connessione la fisserà di nuovo.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:porta. Se la ometti viene usata la porta 51820.",
  "settings.proxyPrivateKeyHelpWireguard":
    "Le chiavi WireGuard sono 32 byte in base64, esattamente come le stampa `wg genkey` (44 caratteri che terminano con `=`)",
  "settings.proxyPeerPublicKey": "Chiave pubblica del peer",
  "settings.proxyPeerPublicKeyHelp":
    "La riga `PublicKey` della sezione `[Peer]` del server. Una chiave pubblica è pubblica, quindi viene mostrata per intero.",
  "settings.proxyPresharedKey": "Chiave precondivisa",
  "settings.proxyPresharedKeyHelp":
    "Facoltativa. La riga `PresharedKey`, se il server ne usa una.",
  "settings.proxyPresharedKeyStored": "Chiave precondivisa impostata",
  "settings.proxyPresharedKeyUnchanged":
    "È memorizzata una chiave precondivisa. Incollane una nuova per sostituirla.",
  "settings.proxyClearPresharedKey":
    "Cancella la chiave precondivisa memorizzata",
  "settings.proxyTunnelAddresses": "Indirizzi",
  "settings.proxyTunnelAddressesHelp":
    "La riga `Address` della sezione `[Interface]`, ad esempio 10.6.0.2/32. Uno per riga oppure separati da virgole.",
  "settings.proxyTunnelDnsServers": "Server DNS",
  "settings.proxyTunnelDnsServersHelp":
    "Resolver facoltativi raggiunti attraverso il tunnel, uno per riga o separati da virgole. Senza di essi le destinazioni vanno indicate per IP.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Facoltativa, tra {{min}} e {{max}}. Lasciala vuota per il valore predefinito di {{default}}.",
  "settings.proxyTunnelKeepalive": "Keepalive",
  "settings.proxyTunnelKeepaliveHelp":
    "Facoltativo, in secondi. Lascialo vuoto per il valore predefinito di {{default}}, oppure imposta 0 per disattivare il keepalive.",
  "settings.proxyTunnelPublicKey": "Chiave pubblica di questo tunnel",
  "settings.proxyTunnelPublicKeyHelp":
    "Incolla questa riga nella sezione `[Peer]` del server come sua `PublicKey`.",
  "settings.proxyTunnelPublicKeyPending":
    "Verrà salvata quando la chiave privata sarà memorizzata.",
  "settings.proxyTunnelPublicKeyCopy": "Copia",
  "settings.proxyImportConfig": "Importa una configurazione WireGuard",
  "settings.proxyImportConfigHelp":
    "Incolla l'intera configurazione fornita dal tuo provider VPN, oppure scegli il file .conf: i campi qui sotto verranno compilati da essa. Ogni campo accetta anche una singola riga incollata.",
  "settings.proxyImportConfigApply": "Compila il modulo",
  "settings.proxyImportConfigFile": "Scegli un file",
  "status.proxyImportConfigFilled":
    "Modulo compilato dalla configurazione WireGuard.",
  "status.proxyImportConfigUnreadable":
    "Questo non sembra una configurazione WireGuard.",
  "status.proxyImportConfigFirstPeer":
    "Contiene {{count}} peer; è stato importato solo il primo.",
  "status.proxyImportConfigIgnored":
    "{{keys}} ignorato, perché un proxy tunnel non lo utilizza.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard richiede una chiave privata.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard richiede la chiave pubblica del peer.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard richiede almeno un indirizzo di interfaccia, ad esempio 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} non sembra una chiave WireGuard: sono 32 byte in base64, esattamente come le stampa `wg genkey` (44 caratteri che terminano con `=`).",
  "settings.proxyValidationWireguardMtu":
    "La MTU del tunnel deve essere compresa tra {{min}} e {{max}}.",
  "settings.proxyValidationWireguardKeepalive":
    "Il keepalive è un numero intero di secondi; 0 lo disattiva.",
  "status.proxyTunnelPublicKeyCopied": "Chiave pubblica copiata.",
  "settings.qualityProfiles": "Profili qualità",
  "settings.downloadClients": "Client di download",
  "settings.downloadClientRouting": "Routing client di download",
  "settings.moviesSettings": "Impostazioni film",
  "settings.seriesSettings": "Impostazioni serie",
  "settings.animeSettings": "Impostazioni anime",
  "facetSettings.general": "Generali",
  "facetSettings.quality": "Qualità",
  "facetSettings.renaming": "Rinomina",
  "facetSettings.routing": "Routing",
  "facetSettings.scoringPersona": "Persona di valutazione",
  "facetSettings.scoringPersonaOverrideLabel":
    "Override della persona di valutazione",
  "facetSettings.scoringPersonaUseDefault": "Usa predefinito del profilo",
  "facetSettings.scoringBehavior": "Comportamento di valutazione",
  "facetSettings.scoringBehaviorHint":
    "Come vengono valutate le release al momento della ricerca. Determinato dalla persona. Modifica il profilo qualità per un controllo più fine.",
  "persona.trait.balanced.source":
    "Sorgente: preferenze standard (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "Audio: pesi codec bilanciati",
  "persona.trait.balanced.x265": "x265: penalizzato sotto il 4K",
  "persona.trait.balanced.size":
    "Dimensione file: i file troppo grandi sono penalizzati",
  "persona.trait.balanced.remux":
    "Remux: non prioritizzato per impostazione predefinita",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision e HDR10 premiati",
  "persona.trait.audiophile.source": "Sorgente: BluRay fortemente preferito",
  "persona.trait.audiophile.audio":
    "Audio: codec lossless fortemente pesati (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: fortemente penalizzato sotto il 4K",
  "persona.trait.audiophile.size": "Dimensione file: file più grandi preferiti",
  "persona.trait.audiophile.remux": "Remux: bonus molto alto",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision altamente premiato",
  "persona.trait.efficient.source": "Sorgente: WEB-DL e WEB-Rip preferiti",
  "persona.trait.efficient.audio":
    "Audio: codec lossy accettabili (DDP preferito)",
  "persona.trait.efficient.x265": "x265: premiato a tutte le risoluzioni",
  "persona.trait.efficient.size":
    "Dimensione file: encode compatti preferiti, file troppo grandi fortemente penalizzati",
  "persona.trait.efficient.remux": "Remux: non prioritizzato",
  "persona.trait.efficient.hdr": "HDR: standard",
  "persona.trait.compatible.source": "Sorgente: WEB-DL preferito",
  "persona.trait.compatible.audio":
    "Audio: DDP e AAC prioritizzati per ampio supporto dispositivi",
  "persona.trait.compatible.x265": "x265: H.264 preferito rispetto a H.265",
  "persona.trait.compatible.size":
    "Dimensione file: i file troppo grandi sono penalizzati",
  "persona.trait.compatible.remux": "Remux: non prioritizzato",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision penalizzato (rischio compatibilità)",
  "settings.moviesLibrarySettings": "Impostazioni media film",
  "settings.seriesLibrarySettings": "Impostazioni media serie",
  "libraryFilter.all": "Tutte le librerie",
  "libraryFilter.selectedCount": "{{count}} librerie",
  "settings.rootFoldersLabel": "Cartelle radice",
  "settings.rootFoldersEmpty":
    "Nessuna cartella radice configurata. Aggiungi almeno un percorso.",
  "settings.rootFoldersHelp":
    "Le cartelle radice sono le directory principali in cui vengono archiviati i media. La cartella con la stella è quella predefinita per i nuovi titoli.",
  "settings.rootFolderAdd": "Aggiungi cartella radice",
  "settings.rootFolderEdit": "Modifica cartella radice",
  "settings.rootFolderConflict":
    "Questa cartella radice è già usata da {{libraries}}.",
  "settings.rootFolderSetDefault": "Imposta come predefinita",
  "settings.libraryScanTitle": "Scansione libreria",
  "settings.libraryScanButton": "Scansiona libreria",
  "settings.libraryScanRunning": "Scansione libreria…",
  "settings.libraryScanSummary":
    "{{imported}} importati, {{skipped}} saltati, {{unmatched}} senza corrispondenza.",
  "settings.libraryScanFailed": "Scansione libreria fallita.",
  "settings.libraryScanCancel": "Annulla",
  "settings.libraryScanRunInBackground": "Esegui in background",
  "settings.libraryScanCancelFailed":
    "Impossibile annullare la scansione della libreria.",
  "settings.libraryScanCanceledSummary":
    "Scansione della libreria annullata. {{imported}} importato, {{skipped}} saltato, {{unmatched}} senza corrispondenza.",
  "settings.libraryScanToastTitle": "Scansione libreria {{facet}}",
  "settings.libraryScanDiscovering": "Rilevamento titoli…",
  "settings.libraryScanProgressPending": "In attesa del rilevamento…",
  "settings.libraryScanProgressCalculatingTotal": "Calcolo del totale…",
  "settings.libraryScanProgressScannedCount": "{{count}} analizzati",
  "settings.libraryScanTitleMatch": "Abbinamento titoli",
  "settings.libraryScanFilesScanned": "Analisi media",
  "settings.libraryScanNoTitleMatchNeeded":
    "Nessun abbinamento titoli necessario",
  "settings.libraryScanNoFilesToScan": "Nessuna analisi media necessaria",
  "settings.libraryScanAlreadyRunning":
    "La scansione della libreria {{facet}} è già in esecuzione.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "jobs.title": "Lavori",
  "jobs.schedule": "Pianificazione",
  "jobs.never": "Mai",
  "jobs.runSummaryCompleted": "Completato",
  "jobs.runSummaryRunning": "In esecuzione",
  "jobs.recentRuns": "Esecuzioni recenti",
  "jobs.loadingRecentRuns": "Caricamento esecuzioni recenti…",
  "jobs.noRunsYet": "Nessuna esecuzione registrata.",
  "jobs.healthCheckIssues": "Problemi dei controlli di integrità",
  "jobs.fullHashBackfillFailures":
    "File di cui non è stato possibile calcolare l'hash",
  "jobs.fullHashBackfillFailuresMore": "…e altri {{count}} non elencati",
  "jobs.nextRunPrefix": "Prossima esecuzione: {{value}}",
  "jobs.startedAt": "Avviato {{value}}",
  "jobs.completedAt": "Completato {{value}}",
  "jobs.failedToTrigger": "Impossibile avviare il job",
  "jobs.column.name": "Nome",
  "jobs.column.schedule": "Pianificazione",
  "jobs.column.nextRun": "Prossima esecuzione",
  "jobs.column.lastRun": "Ultima esecuzione",
  "jobs.column.status": "Stato",
  "jobs.action.run": "Esegui",
  "jobs.action.runNow": "Esegui ora",
  "jobs.cancelSearchRequested":
    "Annullamento richiesto. Il passaggio di ricerca corrente terminerà prima di fermare i successivi.",
  "jobs.cancelSearchNotRunning": "Questa ricerca non è più in corso.",
  "jobs.cancelSearchFailed": "Impossibile annullare la ricerca.",
  "jobs.status.idle": "Inattivo",
  "jobs.status.queued": "In coda",
  "jobs.status.discovering": "Rilevamento",
  "jobs.status.running": "In esecuzione",
  "jobs.status.completed": "Completato",
  "jobs.status.warning": "Avviso",
  "jobs.status.failed": "Fallito",
  "jobs.triggerSource.manual": "Manuale",
  "jobs.triggerSource.scheduledStartup": "Avvio pianificato",
  "jobs.triggerSource.scheduledInterval": "Intervallo pianificato",
  "jobs.triggerSource.systemInternal": "Interno al sistema",
  "deletePreview.counting": "Conteggio dei file da eliminare...",
  "deletePreview.error": "Impossibile preparare l'anteprima di eliminazione.",
  "deletePreview.folderUnknown":
    "Scryer non riesce a capire quale cartella contiene i file di questo titolo, quindi non eliminerà nulla dal disco.",
  "deletePreview.removeFromCatalogOnly": "Rimuovi solo dal catalogo",
  "deletePreview.files": "File",
  "deletePreview.media": "Media",
  "deletePreview.subtitles": "Sottotitoli",
  "deletePreview.images": "Immagini",
  "deletePreview.other": "Altri",
  "deletePreview.folders": "Cartelle",
  "deletePreview.samplePaths": "Percorsi campione",
  "deletePreview.confirmPrompt":
    "Digita DELETE per confermare questa eliminazione.",
  "deletePreview.linkedFilm.heading":
    "Questo file del film è condiviso con {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "un altro titolo",
  "deletePreview.linkedFilm.thisNameOnly": "Rimuovi solo questo nome",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} mantiene il suo nome e il file resta sul disco.",
  "deletePreview.linkedFilm.bothNames": "Rimuovi entrambi i nomi",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Elimina anche il file del film di {{names}}; {{names}} resta nella libreria. Il file lascia il disco.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Elimina anche il file del film di {{names}}. Entrambi i titoli restano.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · file: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Non puoi rimuovere il nome dell'altro titolo, quindi si può rimuovere solo il nome di questo titolo.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} titoli fuori da questa selezione",
  "settings.movieSettingsSaved": "Impostazioni film salvate.",
  "settings.seriesSettingsSaved": "Impostazioni serie salvate.",
  "settings.qualityProfileSection": "Profilo qualità",
  "settings.qualityProfileGlobalLabel": "Profilo qualità predefinito (globale)",
  "settings.qualityProfileNameRequired":
    "Il nome del profilo qualità è obbligatorio.",
  "settings.qualityProfileGlobalHelp":
    "Usato quando una categoria non lo sovrascrive.",
  "settings.qualityProfileOverrideLabel": "Override qualità per {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Override profilo qualità per categoria",
  "settings.qualityProfileOverrideHelp":
    "Usa eredita per tornare al predefinito globale per questa categoria di contenuti.",
  "settings.qualityProfileInheritLabel": "Eredita dal globale",
  "settings.qualityProfileCatalogInvalid":
    "Il catalogo profili qualità non è un JSON valido.",
  "settings.qualityProfileUnknown": 'ID profilo qualità sconosciuto "{{id}}".',
  "settings.qualitySettingsSaved": "Impostazioni qualità salvate.",
  "settings.audioLanguagePreferences": "Preferenze lingua audio",
  "settings.audioLanguagePreferencesInfo":
    "Ordina le release per lingua audio senza scartarne nessuna. A differenza delle lingue obbligatorie, una release senza queste lingue viene presa se non c’è di meglio e sostituita appena ne compare una migliore.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Valori specifici di questa libreria. Un elenco vuoto o la scelta di ereditare usa il valore predefinito del catalogo.",
  "settings.audioPreferredLanguages": "Lingue preferite",
  "settings.audioPreferredLanguagesHint":
    "In ordine di preferenza. Una release con la prima lingua si classifica sopra una che ha solo la seconda, e così via. Un file senza nessuna di esse resta un obiettivo di upgrade.",
  "settings.audioPreferredMoveUp": "Sposta {{language}} in alto",
  "settings.audioPreferredMoveDown": "Sposta {{language}} in basso",
  "settings.audioOptionalLanguages": "Lingue facoltative",
  "settings.audioOptionalLanguagesHint":
    "Gradite ma non necessarie. A parità di qualità vince la release con più di queste lingue.",
  "settings.audioOptionalKeepSearching":
    "Continua a cercare le lingue facoltative",
  "settings.audioOptionalKeepSearchingHint":
    "Se attivo, un file a cui mancano lingue facoltative resta un obiettivo di upgrade. Se disattivo, tali release lo sostituiscono comunque quando vengono trovate, ma non vengono cercate.",
  "settings.downloadClientRoutingSaved": "Routing client di download salvato.",
  "settings.downloadClientRoutingSavedFor":
    'Routing client di download salvato per "{{name}}".',
  "settings.delayProfiles": "Profili di ritardo",
  "settings.acquisition": "Acquisizione",
  "settings.acquisitionSaved": "Impostazioni di acquisizione salvate.",
  "settings.acquisitionIntro":
    "RSS è il percorso di acquisizione a regime: ogni elemento cercato viene cercato attivamente una volta per indicizzatore, poi monitorato via RSS. Il recupero attivo è cadenzato e finito.",
  "settings.acquisitionEnabled": "Abilita l'acquisizione automatica",
  "settings.acquisitionEnabledHelp":
    "Esegue il ciclo di acquisizione in background: scansioni di ricerca di convergenza e abbinamento RSS.",
  "qualityProfile.minUpgradeScoreDelta":
    "Delta minimo di punteggio nello stesso livello",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Una release dello stesso livello di qualità deve superare il punteggio del file attuale almeno di questo valore.",
  "qualityProfile.minMissingEpisodesForPack":
    "Minimo di episodi mancanti per un pack",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Un pack di stagione viene cercato solo quando mancano almeno questo numero di episodi della stagione. Predefinito 2. Con 1, una ricerca automatica per un solo episodio mancante può prendere anche un pack, scaricando episodi già presenti.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Minimo di episodi mancanti per un pack multi-stagione (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Un pack multi-stagione viene considerato solo quando manca più di questa percentuale degli episodi della serie. Predefinito 30. Con 0 basta un qualsiasi episodio mancante; con 100 i pack multi-stagione non vengono mai presi.",
  "settings.acquisitionConvergence": "Convergenza e ritmo",
  "settings.acquisitionPollIntervalSeconds": "Intervallo di polling (secondi)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Frequenza con cui i client di download vengono controllati per individuare i download non riusciti.",
  "settings.acquisitionWalkIntervalSeconds":
    "Intervallo del giro di ricerca (secondi)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Frequenza con cui la libreria viene controllata per i contenuti mancanti o migliorabili e viene cercato un gruppo di titoli. L'aggiunta di un titolo, la modifica di un profilo di qualità e modifiche simili avviano subito un giro. Un giro non viene mai eseguito più spesso dell'intervallo di polling.",
  "settings.acquisitionMaxScopesPerCycle":
    "Numero massimo di elementi valutati per ciclo",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Tetto di valutazione per ciclo di recupero. I limiti degli indicizzatori, non questo valore, determinano la frequenza effettiva delle richieste.",
  "settings.acquisitionReconvergeDays": "Riconvergenza dopo (giorni)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 lo disattiva (consigliato): gli elementi convergenti sono monitorati via RSS. Attivalo solo come ricontrollo di emergenza se un feed risulta incompleto.",
  "settings.delayProfileExisting": "Profili di ritardo esistenti",
  "settings.delayProfileNone":
    "Nessun profilo di ritardo configurato. Le release verranno scaricate immediatamente.",
  "settings.delayProfileCreate": "Crea profilo",
  "settings.delayProfileEdit": "Modifica profilo",
  "settings.delayProfileNameLabel": "Nome",
  "settings.delayProfileNamePlaceholder": "es. Attendi qualità migliore",
  "settings.delayProfileNameRequired":
    "Il nome del profilo di ritardo è obbligatorio.",
  "settings.delayProfileUsenetDelay": "Ritardo Usenet (minuti)",
  "settings.delayProfileUsenetDelayHelp":
    "Per quanto tempo trattenere le release Usenet prima di acquisirle. 0 = acquisire immediatamente.",
  "settings.delayProfileTorrentDelay": "Ritardo Torrent (minuti)",
  "settings.delayProfileTorrentDelayHelp":
    "Per quanto tempo trattenere le release torrent prima di acquisirle. 0 = acquisire immediatamente.",
  "settings.delayProfileProtocolModeLabel": "Modalità protocollo",
  "settings.delayProfileProtocolModeHelp":
    "I ritardi vengono misurati dal momento in cui l'indicizzatore pubblica la release. Il protocollo preferito sceglie tra release equivalenti e controlla l'idoneità al bypass.",
  "settings.delayProfileProtocolMode.preferUsenet": "Preferisci Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "Preferisci Torrent",
  "settings.delayProfileProtocolMode.onlyUsenet": "Solo Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Solo Torrent",
  "settings.delayProfileMinAge": "Età minima (minuti)",
  "settings.delayProfileMinAgeHelp":
    "Solo Usenet. Blocco rigido — le release più recenti vengono trattenute indipendentemente dal punteggio. Impedisce l'acquisizione di NZB incompleti. 0 = disattivato.",
  "settings.delayProfileBypassLabel": "Soglia di bypass punteggio",
  "settings.delayProfileBypassPlaceholder":
    "Lascia vuoto per non bypassare mai",
  "settings.delayProfileBypassHelp":
    "Se una release del protocollo preferito raggiunge o supera questa soglia di punteggio, viene acquisita immediatamente indipendentemente dal ritardo.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Ignora ritardo per qualità più alta",
  "settings.delayProfileBypassHighestQualityHelp":
    "Acquisisci subito la release idonea di qualità più alta se usa il protocollo preferito.",
  "settings.delayProfileFacetsLabel": "Si applica a",
  "settings.delayProfileFacetsHelp":
    "A quali tipi di contenuto si applica questo profilo. Lascia tutto deselezionato per tutti i tipi.",
  "settings.delayProfileLibrariesLabel": "Librerie",
  "settings.delayProfileLibrariesHelp":
    "Librerie a cui si applica questo profilo. Lascia tutte selezionate per applicarlo a ogni libreria. Eliminando l'ultima libreria di un profilo, il profilo viene disattivato.",
  "settings.delayProfileUnknownLibrary": "Libreria sconosciuta",
  "settings.delayProfileAllFacets": "Tutti",
  "settings.delayProfileTagsLabel": "Tag",
  "settings.delayProfileTagsPlaceholder":
    "Tag separati da virgola (vuoto = catch-all predefinito)",
  "settings.delayProfileTagsHelp":
    "Abbina i titoli per tag. Vuoto significa che questo profilo è il catch-all predefinito.",
  "settings.delayProfilePriorityLabel": "Priorità",
  "settings.delayProfilePriorityHelp":
    "Numero più basso = priorità più alta. Il primo profilo corrispondente vince.",
  "settings.delayProfileEnabledLabel": "Abilitato",
  "settings.delayProfilesSaved": "Profili di ritardo salvati.",
  "settings.delayProfileSaveError": "Salvataggio profili di ritardo fallito.",
  "settings.downloadClientCreate": "Salva client di download",
  "settings.downloadClientUpdate": "Aggiorna client di download",
  "settings.downloadClientUseSsl": "Usa SSL",
  "settings.downloadClientUrlBase": "URL base",
  "settings.downloadClientUrlPreview": "URL base calcolato",
  "settings.downloadClientCategory": "Categoria",
  "settings.downloadClientRecentPriority": "Priorità coda recenti",
  "settings.downloadClientOlderPriority": "Priorità coda più vecchi",
  "settings.downloadClientPriorityForce": "Forzata",
  "settings.downloadClientPriorityVeryHigh": "Molto alta",
  "settings.downloadClientPriorityHigh": "Alta",
  "settings.downloadClientPriorityNormal": "Normale",
  "settings.downloadClientPriorityLow": "Bassa",
  "settings.downloadClientPriorityVeryLow": "Molto bassa",
  "settings.downloadClientPriority": "Priorità",
  "settings.downloadClientRemoveCompleted": "Rimuovi completati",
  "settings.downloadClientRemoveFailed": "Rimuovi falliti",
  "settings.downloadClientRemoveFailedTorrentHelp":
    '"Rimuovi falliti" vale per i download falliti nel client. Un torrent di cui Scryer ha rifiutato l\'importazione viene sempre gestito come uno importato: condivide fino al suo obiettivo, poi il client lo rimuove.',
  "settings.downloadClientUseSslInfo":
    "Usa SSL/TLS quando si connette a questo client di download.",
  "settings.downloadClientRemotePathMappings": "Mappature percorsi remoti",
  "settings.downloadClientRemotePathMappingsHelp":
    "Mappa i percorsi segnalati dal client di download nel suo container o host verso percorsi locali che Scryer può leggere. Inserisci una regola per riga come REMOTE => LOCAL.",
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
  "settings.downloadClientNamePlaceholder": "Il mio client di download",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "es. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Stato",
  "settings.downloadClientRoutingScope":
    "Metadati client di download per {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Abilitato globalmente",
  "settings.downloadClientRoutingEnabled": "Abilitato",
  "settings.noDownloadClientsFound": "Nessun client di download trovato.",
  "settings.indexerRoutingScope": "Metadati indexer per {{scope}}",
  "settings.indexerRoutingCategories": "Categorie",
  "settings.indexerRoutingGloballyEnabled": "Abilitato globalmente",
  "settings.indexerRoutingEnabled": "Abilitato",
  "settings.indexerRoutingCategoriesPlaceholder": "Seleziona categorie",
  "settings.indexerRoutingNoIndexers": "Nessun indexer trovato.",
  "settings.indexerRoutingCustomCategories": "Codici personalizzati",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "ID numerico dalle caps dell'indexer",
  "settings.indexerRoutingCustomCategoryAdd": "Aggiungi",
  "settings.indexerRoutingIndexerCategories": "Anche su questo indexer",
  "settings.indexerCategorySeries": "Series",
  "settings.indexerCategoryMovies": "Film",
  "settings.indexerCategoryOther": "Altro",
  "settings.indexerCategoryForeign": "Straniero",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Sport",
  "settings.indexerCategoryAnime": "Anime",
  "settings.indexerCategoryDocumentary": "Documentario",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Varie",
  "indexerCategory.labelCategory": "Categoria",
  "settings.downloadClientValidation": "Nome e host sono obbligatori.",
  "settings.downloadClientBaseUrlRequired":
    "Un host e una porta validi sono obbligatori.",
  "settings.renameTemplateLabel": "Template di rinomina",
  "settings.renameTemplatePlaceholder": "Segnaposto",
  "settings.renameTemplateRequired": "Il template di rinomina è obbligatorio.",
  "settings.renameCollisionPolicyLabel": "Politica di collisione",
  "settings.renameCollisionPolicySkip": "Salta",
  "settings.renameCollisionPolicyError": "Errore",
  "settings.renameCollisionPolicyReplaceIfBetter": "Sostituisci se migliore",
  "settings.renameMissingMetadataPolicyLabel": "Politica metadati mancanti",
  "settings.renameMissingMetadataPolicyFallbackTitle": "Ritorna al titolo",
  "settings.renameMissingMetadataPolicySkip": "Salta",
  "settings.renameSectionTitle": "Rinomina file",
  "settings.renameTokenTitle": "Nome del titolo",
  "settings.renameTokenYear": "Anno di uscita",
  "settings.renameTokenTitleWithYear":
    "Nome del titolo seguito dall'anno, aggiunto solo se il nome non termina già con esso",
  "settings.renameTokenTitleWithoutYear":
    "Nome del titolo senza l'eventuale anno finale",
  "settings.renameTokenQuality": "Qualità (es. 1080p)",
  "settings.renameTokenEdition": "Edizione (es. Director's Cut)",
  "settings.renameTokenImdbId": "ID IMDb",
  "settings.renameTokenTmdbId": "ID TMDb",
  "settings.renameTokenTvdbId": "ID TVDb",
  "settings.renameTokenAnidbId": "ID AniDB",
  "settings.renameTokenMalId": "ID MAL",
  "settings.renameTokenAnilistId": "ID AniList",
  "settings.renameTokenSource": "Sorgente (es. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange": "Gamma dinamica (es. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Revisione release (Proper/REPACK)",
  "settings.renameTokenIs3d": "Indicatore 3D",
  "settings.renameTokenVideoCodec": "Codec video (es. x265)",
  "settings.renameTokenAudioCodec": "Codec audio (es. DTS)",
  "settings.renameTokenAudioChannels": "Canali audio (es. 5.1)",
  "settings.renameTokenSeason": "Numero stagione",
  "settings.renameTokenSeasonOrder": "Ordine stagione (posizione narrativa)",
  "settings.renameTokenSeasonName":
    "Nome stagione con numerazione della community",
  "settings.renameTokenEpisode": "Numero episodio",
  "settings.renameTokenAbsoluteEpisode": "Numero episodio assoluto",
  "settings.renameTokenEpisodeTitle": "Titolo episodio",
  "settings.renameTokenGroup": "Gruppo release",
  "settings.renameTokenExt": "Estensione file",
  "settings.renameValidationUnmatchedOpen": "Parentesi aperta '{' non chiusa",
  "settings.renameValidationUnmatchedClose": "Parentesi chiusa '}' non aperta",
  "settings.renameValidationUnknownToken": "Token sconosciuto: {{token}}",
  "settings.folderValidationUnknownToken":
    "I template delle cartelle supportano {title}, {year} e i token ID esterni. Token non valido: {{token}}",
  "settings.renameValidationEmpty":
    "Il template di rinomina non può essere vuoto",
  "settings.mediaSettingsSaved": "Impostazioni media salvate.",
  "rename.previewButton": "Anteprima rinomina",
  "rename.previewing": "Anteprima…",
  "rename.applyButton": "Applica rinomina",
  "rename.applying": "Applicazione…",
  "rename.currentPath": "Attuale",
  "rename.proposedPath": "Proposto",
  "rename.planSummary":
    "{{total}} elemento/i, {{renamable}} rinominabili, {{noop}} invariati, {{conflicts}} conflitti, {{errors}} errori",
  "settings.sectionTitle": "Impostazioni • {{section}}",
  "settings.generalText": "Impostazioni generali dell'applicazione.",
  "settings.verificationDepthHelp":
    "Con quanto rigore Scryer verifica un file copiato prima di toccare l'origine.",
  "settings.verificationDepthLabel": "Profondità di verifica",
  "settings.verificationDepthFull": "Rilettura completa",
  "settings.verificationDepthFullHelp":
    "Rilegge per intero la copia e la confronta con il checksum calcolato durante la copia.",
  "settings.verificationDepthQuick": "Controllo rapido (predefinito)",
  "settings.verificationDepthQuickHelp":
    "Confronta la dimensione del file e un campione di inizio e fine. Più veloce, con una garanzia più debole.",
  "settings.verificationDepthSaved": "Profondità di verifica salvata.",
  "settings.generalPlaceholder": "Configura lingua e altre preferenze globali.",
  "settings.historyRetentionTitle": "Conservazione cronologia",
  "settings.historyRetentionHelp":
    "Questo conserva la cronologia visibile all’utente e il registro di controllo di Scryer. Le modifiche avranno effetto alla prossima esecuzione della manutenzione.",
  "settings.historyRetentionExternalHelp":
    "La pulizia operativa dei dati temporanei di acquisizione continua comunque e questa impostazione non controlla la cronologia conservata da SABnzbd, NZBGet o Weaver.",
  "settings.featuresHeader": "Funzionalità",
  "settings.experimentalFeaturesLabel": "Abilita le funzionalità sperimentali",
  "settings.experimentalFeaturesHelp":
    "Mostra le funzionalità ancora in fase di completamento per tutti su questa istanza: lo spostamento dei titoli tra librerie e radici e le regole del ciclo di vita.",
  "settings.personalizedDiscoveryLabel": "Scoperta personalizzata",
  "settings.personalizedDiscoveryHelp":
    "Invia un riepilogo della tua libreria al gateway dei metadati in modo che Scoperta possa consigliare titoli in base a ciò che possiedi. Disattivala per limitare Scoperta ai feed pubblici.",
  "settings.srrdbFilenameRecoveryLabel":
    "Recupera i nomi file offuscati da srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Quando un'importazione automatica da SABnzbd o NZBGet contiene file video con nomi offuscati, Scryer invia il checksum CRC-32 e la dimensione di ogni file a srrdb.com, un servizio di terze parti, per cercare il nome originale. Non viene inviato nient'altro sulla tua libreria o sul file. I file sul disco non vengono mai rinominati.",
  "discovery.personalizedDisabled":
    "La scoperta personalizzata è disattivata per questa istanza.",
  "discovery.section.fromYourWatchlist": "Dalla tua lista da guardare",
  "discovery.rail.becauseYouLike.action": "Perché ti piace l'azione",
  "discovery.rail.becauseYouLike.adventure": "Perché ti piace l'avventura",
  "discovery.rail.becauseYouLike.comedy": "Perché ti piacciono le commedie",
  "discovery.rail.becauseYouLike.crime": "Perché ti piacciono i polizieschi",
  "discovery.rail.becauseYouLike.documentary":
    "Perché ti piacciono i documentari",
  "discovery.rail.becauseYouLike.drama": "Perché ti piacciono i drammi",
  "discovery.rail.becauseYouLike.family":
    "Perché ti piace l'intrattenimento per famiglie",
  "discovery.rail.becauseYouLike.fantasy": "Perché ti piace il fantasy",
  "discovery.rail.becauseYouLike.history": "Perché ti piace la storia",
  "discovery.rail.becauseYouLike.horror": "Perché ti piace l'horror",
  "discovery.rail.becauseYouLike.mystery": "Perché ti piacciono i misteri",
  "discovery.rail.becauseYouLike.romance":
    "Perché ti piacciono le storie d'amore",
  "discovery.rail.becauseYouLike.science-fiction":
    "Perché ti piace la fantascienza",
  "discovery.rail.becauseYouLike.thriller": "Perché ti piacciono i thriller",
  "discovery.rail.becauseYouLike.war":
    "Perché ti piacciono le storie di guerra",
  "discovery.rail.becauseYouLike.western": "Perché ti piacciono i western",
  "discovery.rail.becauseYouLike.sports":
    "Perché ti piacciono le storie di sport",
  "discovery.rail.becauseYouLike.supernatural":
    "Perché ti piace il soprannaturale",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Perché ti piacciono le storie di formazione",
  "discovery.rail.becauseYouLike.found-family":
    "Perché ti piacciono le famiglie scelte",
  "discovery.rail.becauseYouLike.revenge":
    "Perché ti piacciono le storie di vendetta",
  "discovery.rail.becauseYouLike.heist": "Perché ti piacciono le rapine",
  "discovery.rail.becauseYouLike.time-travel":
    "Perché ti piacciono i viaggi nel tempo",
  "discovery.rail.becauseYouLike.dystopia": "Perché ti piacciono le distopie",
  "discovery.rail.becauseYouLike.cyberpunk": "Perché ti piace il cyberpunk",
  "discovery.rail.becauseYouLike.superhero": "Perché ti piacciono i supereroi",
  "discovery.rail.becauseYouLike.vampire": "Perché ti piacciono i vampiri",
  "discovery.rail.becauseYouLike.zombie": "Perché ti piacciono gli zombie",
  "discovery.rail.becauseYouLike.survival":
    "Perché ti piacciono le storie di sopravvivenza",
  "discovery.rail.becauseYouLike.space":
    "Perché ti piacciono le avventure spaziali",
  "discovery.rail.becauseYouLike.detective":
    "Perché ti piacciono le storie di detective",
  "discovery.rail.becauseYouLike.organized-crime":
    "Perché ti piace la criminalità organizzata",
  "discovery.rail.becauseYouLike.period-drama":
    "Perché ti piacciono i drammi in costume",
  "discovery.rail.becauseYouLike.psychological":
    "Perché ti piacciono le storie psicologiche",
  "discovery.rail.becauseYouLike.mythology": "Perché ti piace la mitologia",
  "discovery.rail.becauseYouLike.isekai": "Perché ti piace l'isekai",
  "discovery.rail.becauseYouLike.mecha": "Perché ti piacciono i mecha",
  "discovery.rail.becauseYouLike.martial-arts":
    "Perché ti piacciono le arti marziali",
  "discovery.rail.becauseYouLike.music":
    "Perché ti piacciono le storie musicali",
  "discovery.rail.becauseYouLike.workplace":
    "Perché ti piacciono le storie d'ufficio",
  "discovery.rail.becauseYouLike.medical":
    "Perché ti piacciono i medical drama",
  "discovery.rail.becauseYouLike.military":
    "Perché ti piacciono le storie militari",
  "discovery.rail.becauseYouLike.spy":
    "Perché ti piacciono le storie di spionaggio",
  "discovery.rail.becauseYouLike.royal-politics":
    "Perché ti piacciono gli intrighi di corte",
  "discovery.rail.becauseYouLike.first-love":
    "Perché ti piacciono le storie di primo amore",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Perché ti piacciono gli amori proibiti",
  "discovery.rail.becauseYouLike.lgbtq": "Perché ti piacciono le storie LGBTQ+",
  "discovery.rail.becauseYouLike.samurai": "Perché ti piacciono i samurai",
  "discovery.rail.becauseYouLike.magical-girl":
    "Perché ti piacciono le maghette",
  "settings.keepHistoryForever": "Conserva la cronologia per sempre",
  "settings.historyRetentionDaysHeader": "Conserva la cronologia per",
  "settings.historyRetentionDaysSuffix": "giorni",
  "settings.securitySessionDurationSuffix": "giorni",
  "settings.historyRetentionValidation":
    "I giorni di conservazione della cronologia devono essere almeno 1, a meno che la cronologia non venga conservata per sempre.",
  "settings.languageChangeTitle": "Cambia lingua",
  "settings.languageChangeWarning":
    "Il passaggio a {{language}} scaricherà nuovamente i metadati per tutti i titoli nella tua libreria (nomi, descrizioni, ordinamento dei titoli) nella nuova lingua. L'operazione potrebbe richiedere diversi minuti a seconda delle dimensioni della libreria. L'interfaccia cambierà immediatamente.",
  "settings.languageChangeConfirm": "Cambia lingua",
  "settings.metadataRehydrationStarted":
    "È iniziata la reidratazione dei metadati. I titoli verranno aggiornati in background.",
  "theme.light": "Chiaro",
  "theme.dark": "Scuro",
  "theme.system": "Sistema",
  "search.globalPlaceholder": "Cerca film, serie, anime e impostazioni…",
  "search.globalPlaceholderNoLibrary":
    "Cerca film, serie, anime, impostazioni e azioni…",
  "search.overlayPlaceholder":
    "Cerca film, serie, anime, libreria e navigazione…",
  "search.overlayPlaceholderNoLibrary":
    "Cerca film, serie, anime, impostazioni e azioni…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Ricerca globale",
  "search.subtitle": "Cerca film, serie, anime, libreria e navigazione.",
  "search.subtitleNoLibrary":
    "Cerca film, serie, anime, impostazioni e azioni.",
  "search.subtitleWithQuery": "Risultati per “{{query}}”",
  "search.statusLoading": "Ricerca di “{{query}}”…",
  "search.statusResultOne": "1 risultato per “{{query}}”",
  "search.statusResultOther": "{{count}} risultati per “{{query}}”",
  "search.statusNoResults": "Nessuna corrispondenza per “{{query}}”",
  "search.tabAll": "Tutto",
  "search.tabLibrary": "In libreria",
  "search.inLibrary": "In libreria",
  "search.actionsAndSettings": "Azioni e impostazioni",
  "search.alreadyInCollection": "già nella tua raccolta",
  "search.resultCountOne": "1 risultato",
  "search.resultCountOther": "{{count}} risultati",
  "search.monitored": "Monitorato",
  "search.unmonitored": "Non monitorato",
  "search.view": "Visualizza",
  "search.viewAll": "Vedi tutto",
  "search.add": "Aggiungi",
  "search.addToAnotherLibrary": "Aggiungi a un'altra libreria",
  "search.requestForAnotherLibrary": "Richiedi per un'altra libreria",
  "search.chooseLibraryToView": "Scegli la libreria in cui vedere {{name}}",
  "search.footerTip":
    "Non lo trovi? Prova un altro termine o controlla gli indicizzatori.",
  "search.searchTips": "Suggerimenti di ricerca",
  "search.tipTitles":
    "Cerca per film, serie, anime, catalogo, sezione impostazioni o azione.",
  "search.tipTitlesNoLibrary":
    "Cerca per film, serie, anime, sezione impostazioni o azione.",
  "search.tipTabs":
    "Usa le schede per limitare i risultati alla libreria, alla navigazione o a un tipo di catalogo.",
  "search.tipTabsNoLibrary":
    "Usa le schede per limitare i risultati alla navigazione o a un tipo di catalogo.",
  "search.tipIndexers":
    "Usa un termine più ampio prima di controllare gli indicizzatori per titoli assenti dai metadati.",
  "search.noMatchesFor": "Nessuna corrispondenza per “{{query}}”",
  "search.emptyHint":
    "Prova un altro film, serie, anime, catalogo, sezione impostazioni o azione.",
  "search.emptyHintNoLibrary":
    "Prova un altro film, serie, anime, sezione impostazioni o azione.",
  "search.minimumQueryTitle": "Continua a digitare",
  "search.minimumQueryHint":
    "Digita almeno 2 caratteri per cercare nella libreria e nei metadati.",
  "search.minimumQueryHintNoLibrary":
    "Digita almeno 2 caratteri per cercare nei metadati.",
  "search.noCatalogMatches": "Nessuna corrispondenza nel catalogo gestito.",
  "search.noMetadataMatches":
    "Nessuna corrispondenza nei metadati per questa sezione.",
  "search.alreadyCataloged": "Già nel catalogo",
  "search.cataloged": "In catalogo",
  "search.unavailable": "Non disponibile",
  "search.configureAdd": "Configura opzioni di aggiunta",
  "search.request": "Richiedi",
  "search.requesting": "Richiesta…",
  "search.addConfigLibrary": "Libreria",
  "search.addConfigQualityProfile": "Profilo qualità",
  "search.addConfigRootFolder": "Cartella radice",
  "search.addConfigSeasonFolder": "Cartella stagione",
  "search.addConfigMonitorType": "Tipo di monitoraggio",
  "search.addConfigNoQualityProfiles": "Nessun profilo qualità configurato.",
  "search.seasonFolder.enabled": "Abilitato",
  "search.seasonFolder.disabled": "Disabilitato",
  "search.monitorType.monitored": "Monitorato",
  "search.monitorType.unmonitored": "Non monitorato",
  "search.monitorType.futureEpisodes": "Episodi futuri",
  "search.monitorType.missingAndFutureEpisodes": "Episodi mancanti + futuri",
  "search.monitorType.allEpisodes": "Tutti gli episodi",
  "search.monitorType.none": "Nessuno",
  "search.adding": "Aggiunta…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Series",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Ricerca metadati",

  "toast.catalogAdded": "Aggiunto al catalogo",
  "toast.catalogAddedAutoSearch": "Ricerca automatica in coda.",
  "toast.viewInCatalog": "Vedi nel catalogo",

  "label.back": "Indietro",
  "label.copy": "Copia",
  "label.copied": "Copiato",
  "label.dismiss": "Chiudi",
  "pwa.offline":
    "Sei offline. Alcune funzionalità potrebbero non essere disponibili.",
  "pwa.installApp": "Installa Scryer",
  "pwa.iosInstallHint":
    'Tocca il pulsante di condivisione e seleziona "Aggiungi alla schermata Home" per installare.',
  "title.addAndQueue": "Aggiungi titolo e accoda",
  "title.addToCatalog": "Aggiungi al catalogo",
  "title.name": "Nome titolo",
  "title.namePlaceholder": "Cerca su TVDB per titolo",
  "title.facet": "Tipo",
  "title.manageMovies": "Gestisci film",
  "title.manageSeries": "Gestisci serie",
  "title.manageAnime": "Gestisci anime",
  "title.monitored": "Monitorato",
  "title.ended": "Finito",
  "title.continuing": "In Corso",
  "title.upcoming": "In arrivo",
  "title.backToFacet": "Torna a {{facet}}",
  "title.notFound": "Titolo non trovato.",
  "title.noPoster": "Nessun poster",
  "title.addedAt": "Aggiunto il {{date}}",
  "title.monitorAction": "Monitora",
  "title.unmonitorAction": "Rimuovi monitoraggio",
  "title.filterPlaceholder": "Filtra titoli gestiti",
  "title.loading": "Nessun dato caricato",
  "title.noManaged": "Nessun titolo trovato per questa sezione.",
  "title.statusTemplate": "Caricati {{count}} titolo/i.",
  "title.contextPanelTitle": "Dettagli titolo",
  "title.contextForYouTitle": "Consigliati dalla tua libreria",
  "title.contextForYouTop": "Top",
  "title.contextForYouGenre": "Perché ti piace {{genre}}",
  "title.contextForYouEmptyTitle": "Ancora nessun consiglio",
  "title.contextForYouEmptyBody":
    "Aggiungi o scansiona titoli per creare questa vista libreria.",
  "title.topBilledCast": "Cast principale",
  "title.dubCast": "Cast di doppiaggio",
  "title.dubCastLanguage": "Lingua",
  "title.contextMoreLikeThis": "Titoli simili",
  "title.contextAdded": "Aggiunto",
  "title.table.facet": "Tipo",
  "title.table.monitored": "Monitorato",
  "title.table.qualityTier": "Qualità",
  "title.table.profile": "Profilo",
  "title.table.episodes": "Episodi",
  "title.table.status": "Stato",
  "title.table.size": "Dimensione",
  "title.viewModeToggle": "Modalità di visualizzazione",
  "title.viewModeCompact": "Compatta",
  "title.viewModePosterTable": "Lista",
  "title.viewModePoster": "Vista locandine",
  "title.viewModeGraph": "Vista grafo",
  "libraryGraph.regionLabel": "Grafo della libreria",
  "libraryGraph.resetView": "Adatta il grafo",
  "libraryGraph.clustersLabel": "Gruppi",
  "libraryGraph.clusterAroundTitle": "Attorno a {{title}}",
  "libraryGraph.unplaced": "Titoli non collocati",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}} titoli)",
  "libraryGraph.linkedBy": "Collegati da",
  "libraryGraph.empty":
    "Nessun titolo di questa vista è ancora nel grafo della libreria.",
  "libraryGraph.edgeKind.semantic": "Simile",
  "libraryGraph.edgeKind.sequel": "Seguito",
  "libraryGraph.edgeKind.prequel": "Prequel",
  "libraryGraph.edgeKind.coWatch": "Spesso guardati insieme",
  "libraryGraph.edgeKind.relation": "Correlato",
  "libraryGraph.edgeKind.affinity": "Interesse comune: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Interesse comune",
  "libraryGraph.edgeKind.other": "Collegato",
  "libraryGraph.edgeKind.recommendation": "Consigliato",
  "libraryGraph.notBuilt": "Il grafo della libreria non è ancora stato creato.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Questo titolo non può essere esplorato oltre.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Questo titolo non corrisponde al tipo di media di questa libreria, quindi non può essere esplorato qui.",
  "libraryGraph.moreLikeThisEmpty": "Ancora nessun titolo simile.",
  "libraryGraph.backToOverview": "Torna alla panoramica",
  "libraryGraph.findingMoreLikeThis": "Ricerca di titoli simili…",
  "libraryGraph.reason.recommendedBy": "Consigliato su {{sources}}",
  "libraryGraph.reason.similarOn": "Simile su {{sources}}",
  "libraryGraph.reason.shares": "In comune: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Gruppi di consigli",
  "libraryGraph.notInLibrary": "Non nella tua libreria",
  "libraryGraph.inLibrary": "Nella tua libreria",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, non nella tua libreria",
  "libraryGraph.trailLabel": "Esplorati",
  "libraryGraph.canvasLabel":
    "Grafo della libreria. Usa i tasti freccia per spostarti tra i titoli di un cluster e Invio per aprirne uno.",
  "title.seasonMonitored": "Stagione monitorata",
  "title.episodeMonitored": "Episodio monitorato",
  "title.seriesMovieMonitored": "Film della serie monitorato",
  "title.deleteFilesOnDisk": "Elimina file sul disco",
  "title.seasonsAndEpisodes": "Stagioni ed episodi",
  "title.noTrackedSeasons":
    "Nessuna stagione è ancora monitorata per questa serie.",
  "title.fetchingData": "Recupero dati",
  "title.noFilesTracked": "Nessun file tracciato.",
  "title.noFilesTrackedHint":
    "Esegui una scansione della libreria per rilevare i file presenti sul disco.",
  "title.configureRootFoldersHint":
    "Configura le cartelle radice dei dati nelle impostazioni di questa sezione prima di analizzare questa libreria.",
  "title.configureRootFoldersButton": "Configura cartelle radice",
  "title.descriptionUnavailable": "Nessuna descrizione disponibile.",
  "title.canon": "Canonico",
  "title.mixed": "Misto",
  "title.specials": "Speciali",
  "title.seasonNumber": "Stagione {{number}}",
  "title.episodeRange": "Episodi {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} episodio",
  "title.episodeCountOther": "{{count}} episodi",
  "title.noReleasesFound": "Nessun rilascio trovato per {{name}}.",
  "title.searchNeedsDownloadClientTitle":
    "La ricerca richiede un client di download",
  "title.searchNeedsDownloadClientDescription":
    "Configura almeno un client di download prima di usare la ricerca o la ricerca interattiva da questa pagina del titolo.",
  "title.searchNeedsDownloadClientAction": "Apri client di download",
  "title.qualityProfile": "Profilo qualità",
  "title.rootFolder": "Cartella radice",
  "title.defaultRootFolder": "Predefinita ({{path}})",
  "title.inheritDefault": "Eredita predefinito",
  "title.monitoredSection": "{{facet}} monitorati",
  "title.searchReleasesAction": "Search Releases",
  "title.queueLatest": "Accoda ultimo",
  "search.addConfigRequiredAudio": "Lingua audio richiesta",
  "search.addConfigPreferredAudio": "Lingua audio preferita",
  "search.addConfigAudioChoose": "Scegli le lingue",
  "search.addConfigAudioRequireNone": "Non richiederne nessuna",
  "title.preferredAudioLanguages": "Lingue audio preferite",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer non riconosce questa lingua audio.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "La chiave dei backup automatici non può essere cancellata mentre i backup automatici sono attivi. Disattiva prima i backup automatici.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Questo tipo di media non ha una libreria predefinita.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "La disponibilità predefinita dei film deve essere announced, in_cinemas o released.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Ogni voce di routing dei client di download deve indicare un client di download.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Ogni voce di routing degli indexer deve indicare un indexer.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "«Monitora speciali e OVA» è disponibile solo per le librerie anime.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Scegli una persona quando questa impostazione non eredita dal globale.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "«Scrivi .plexmatch all'importazione» è disponibile solo per serie e anime.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "«Scrivi .plexmatch all'importazione» è disponibile solo per le librerie di serie e anime.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED":
    "È richiesto un profilo di qualità.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Scegli un profilo di qualità quando questa impostazione non eredita dal globale.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Nessun plugin di sottotitoli installato supporta questo tipo di provider.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Le impostazioni del provider di sottotitoli devono essere un oggetto JSON valido.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Questo provider di sottotitoli non è configurato.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer non riconosce la lingua audio di un percorso.",
  "requests.requestedAudioLanguages": "Lingue audio richieste",
  "requests.requestedRequiredAudio": "Richieste: {{languages}}",
  "requests.requestedPreferredAudio": "Preferite: {{languages}}",
  "title.requiredAudioLanguages": "Lingue audio richieste",
  "title.originalAudioLanguagePerTitle": "Lingua originale (per titolo)",
  "title.requiredAudioLanguagesFacetInfo":
    "Queste lingue vengono applicate durante la selezione del rilascio e la convalida dell'importazione per questo aspetto.",
  "title.fixMatchHeading": "Correggi la corrispondenza dei metadati",
  "title.fixMatchAction": "Correggi la corrispondenza",
  "title.fixMatchDescriptionSeries":
    "Ripara la corrispondenza TVDB per questo titolo. Il titolo locale e la denominazione della cartella rimangono gli stessi.",
  "title.fixMatchDialogTitle": "Correggi la corrispondenza",
  "title.fixMatchDialogDescription":
    "Ripara la corrispondenza TVDB per {{name}}. Il titolo locale e il nome della cartella rimangono gli stessi. Serie e anime ricostruiranno stagioni ed episodi internamente.",
  "title.fixMatchUnnamed": "questo titolo",
  "title.fixMatchSearchPlaceholder": "Cerca titoli TVDB",
  "title.fixMatchCurrentTvdbId": "ID TVDB attuale",
  "title.fixMatchCurrentTvdbNone": "nessuno",
  "title.fixMatchSearching": "Ricerca metadati…",
  "title.fixMatchNoResults": "Nessuna corrispondenza di metadati trovata.",
  "title.fixMatchSelected": "Selezionato",
  "title.fixMatchChoose": "Scegliere",
  "title.fixMatchApplying": "Correzione della partita…",
  "title.fixMatchApply": "Applica corrispondenza",
  "title.fixMatchSearchFailed": "Impossibile cercare i metadati.",
  "title.fixMatchApplyFailed":
    "Impossibile correggere la corrispondenza del titolo.",
  "title.changeFolderHeading": "Cambia cartella",
  "title.changeFolderDescription":
    "Correggi quale cartella esistente appartiene a questo titolo. Nessun file viene spostato.",
  "title.changeFolderAction": "Cambia cartella",
  "title.changeFolderDialogTitle": "Cambia cartella",
  "title.changeFolderDialogDescription":
    "Scegli la cartella che appartiene a {{name}}. Scryer riassegna la proprietà e riesegue la scansione della cartella; nessun file viene spostato.",
  "title.changeFolderLibrary": "Libreria",
  "title.changeFolderCurrentFolder": "Cartella attuale",
  "title.changeFolderCurrentFolderUnknown":
    "Mostrata dopo aver selezionato una cartella",
  "title.changeFolderCurrentRoot": "Radice attuale",
  "title.changeFolderCurrentRootUnknown": "Sconosciuta",
  "title.changeFolderRootLabel": "Radice",
  "title.changeFolderRootScopeHelp":
    "È possibile selezionare solo cartelle all'interno delle radici della libreria di questo titolo.",
  "title.changeFolderNoRoots":
    "La libreria di questo titolo non ha radici da esplorare.",
  "title.changeFolderBrowseLoading": "Caricamento delle cartelle…",
  "title.changeFolderBrowseEmpty": "Nessuna sottocartella qui.",
  "title.changeFolderBrowseFailed": "Impossibile elencare le cartelle.",
  "title.changeFolderUp": "Sali di un livello",
  "title.changeFolderOpen": "Apri",
  "title.changeFolderSelectPrompt":
    "Seleziona una cartella per vedere l'anteprima della modifica.",
  "title.changeFolderPreviewLoading": "Verifica della cartella selezionata…",
  "title.changeFolderPreviewFailed":
    "Impossibile generare l'anteprima del cambio di cartella.",
  "title.changeFolderSelectedFolder": "Cartella selezionata",
  "title.changeFolderOwnershipUnowned":
    "Nessun titolo possiede questa cartella.",
  "title.changeFolderOwnershipThisTitle":
    "Questo titolo possiede già questa cartella.",
  "title.changeFolderOwnershipAnother": "{{name}} possiede questa cartella.",
  "title.changeFolderNoOpHelp":
    "Non verrà inviato nulla. Scegli un'altra cartella o chiudi questa finestra.",
  "title.changeFolderTrackedMediaCurrent":
    "Media tracciati nella cartella attuale: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Media tracciati nella cartella selezionata: {{count}}",
  "title.changeFolderNoFilesMoved":
    "Nessun file verrà spostato. Cambiano solo la corrispondenza della cartella e le associazioni dei media che ne derivano.",
  "title.changeFolderConflictHeading":
    "Questa cartella appartiene già a un altro titolo",
  "title.changeFolderChooseResolution":
    "Scegli «Scambia cartelle» o «Prendi la cartella» per continuare.",
  "title.changeFolderSwapAction": "Scambia cartelle",
  "title.changeFolderSwapExplanation":
    "{{owner}} prende la cartella attuale di questo titolo e questo titolo prende {{folder}}. Entrambi i titoli vengono riscansionati.",
  "title.changeFolderTakeOverAction": "Prendi la cartella",
  "title.changeFolderTakeOverExplanation":
    "Questo titolo prende {{folder}}. {{owner}} resta senza cartella, diventa non corrispondente e deve essere riparato in Importazioni in sospeso.",
  "title.changeFolderConfirm": "Cambia cartella",
  "title.changeFolderApplying": "Cambio della cartella…",
  "title.changeFolderApplyFailed":
    "Impossibile cambiare la corrispondenza della cartella.",
  "title.changeFolderOutcomeAssigned": "{{name}} ora possiede {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "{{name}} e {{other}} si sono scambiati le cartelle.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} possedeva già quella cartella; nulla è cambiato.",
  "title.changeFolderDetachedMedia":
    "{{count}} associazioni di media sono state staccate.",
  "title.changeFolderScanSummary":
    "Scansione: {{scanned}} analizzati • {{matched}} corrispondenti • {{imported}} importati • {{unmatched}} senza corrispondenza",
  "title.changeFolderDisplacedNote":
    "{{name}} ha perso {{folder}} e ora è senza corrispondenza. Riparalo in Importazioni in sospeso, dove compare con il motivo «Proprietà della cartella modificata dall'utente».",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Proprietà della cartella modificata dall'utente",
  "pendingImports.folderOwnershipChangedHelp":
    "Questa cartella è stata assegnata a un altro titolo, quindi questo titolo non ne ha più una. Apri il titolo e usa Cambia cartella per assegnargli quella giusta, oppure usa Ignora per nascondere questo elemento.",
  "pendingImports.title": "Importazioni in sospeso",
  "pendingImports.description":
    "Risolvi gli elementi su disco senza corrispondenza per {{facet}} selezionando la corrispondenza dei metadati corretta.",
  "pendingImports.loading": "Caricamento delle importazioni in sospeso…",
  "pendingImports.loadFailed":
    "Impossibile caricare le importazioni in sospeso.",
  "pendingImports.empty": "Nessuna importazione in sospeso per questo aspetto.",
  "pendingImports.path": "Percorso",
  "pendingImports.searchPlaceholder": "Cerca titoli di metadati",
  "pendingImports.searching": "Ricerca metadati…",
  "pendingImports.searchFailed": "Impossibile cercare i metadati.",
  "pendingImports.noSearchResults":
    "Nessuna corrispondenza di metadati trovata.",
  "pendingImports.searchAction": "Cerca e abbina",
  "pendingImports.match": "Abbina",
  "pendingImports.resolveSuccess":
    "Risolta l'importazione in sospeso per {{name}}.",
  "pendingImports.resolveFailed":
    "Impossibile risolvere l'importazione in sospeso.",
  "pendingImports.prev": "Precedente",
  "pendingImports.next": "Prossimo",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "tvdb.searchResults": "Risultati ricerca TVDB",
  "tvdb.searchPrompt": "Cerca su TVDB inserendo un titolo qui sopra.",
  "tvdb.searchByTvdb": "Cerca su TVDB",
  "nzb.searchResultsFor": "Risultati NZB per {{name}}",
  "nzb.audioLanguagePreferred": "Lingua preferita",
  "nzb.audioLanguagePreferredRank": "Lingua preferita n. {{rank}}",
  "nzb.audioLanguageNotPreferred": "Nessuna lingua preferita",
  "nzb.audioLanguageOptionalHits": "+{{count}} facoltative",
  "nzb.audioLanguageHint":
    "Come si classifica questa release rispetto alle preferenze lingua audio",
  "nzb.noResultsYet": "Ancora nessun risultato.",
  "nzb.searchFailed": "Ricerca release non riuscita.",
  "nzb.queue": "Coda",
  "nzb.queueAdditionalFile": "Accoda come file aggiuntivo",
  "nzb.noConsideredResults": "Nessuna release ha superato il profilo qualità.",
  "nzb.showScoringLog": "Mostra log valutazione",
  "nzb.hideScoringLog": "Nascondi log valutazione",
  "nzb.score": "Punteggio",
  "nzb.size": "Dimensione",
  "nzb.scoringLog": "Log valutazione",
  "nzb.total": "Totale",
  "media.posterAlt": "Locandina di {{name}}",
  "activity.history": "Storico",
  "activity.scryerSubmitted": "Inviato da Scryer",
  "queue.title": "Titolo",
  "queue.client": "Client",
  "queue.status": "Stato",
  "queue.source": "Sorgente",
  "queue.progress": "Progresso",
  "queue.size": "Dimensione",
  "queue.state.queued": "In coda",
  "queue.state.downloading": "Download in corso",
  "queue.state.verifying": "Verifica",
  "queue.state.repairing": "Riparazione",
  "queue.state.extracting": "Estrazione",
  "queue.state.postProcessing": "Post-elaborazione",
  "queue.state.paused": "In pausa",
  "queue.state.completed": "Completato",
  "queue.state.importing": "Importing",
  "queue.state.importPending": "Importazione in attesa",
  "queue.state.importBlocked": "Importazione bloccata",
  "queue.state.failed": "Fallito",
  "queue.state.ignored": "Ignorato",
  "queue.state.unknown": "Sconosciuto",
  "queue.manualImport": "Importazione manuale",
  "queue.manualImporting": "Aggiunta alla coda…",
  "queue.transfer.copying": "Copying",
  "queue.transfer.extracting": "Extracting",
  "queue.transfer.finalizing": "Finalizing",
  "queue.manualImportQueued": "Importazione manuale accodata.",
  "queue.manualImportFailed": "Importazione manuale non riuscita.",
  "queue.manualImportMultipleEpisodes": "Più episodi in questo file",
  "queue.manualImportMultipleEpisodesLabel":
    "Assegna più episodi a questo file",
  "queue.manualImportApplySuggestions": "Applica i suggerimenti a tutti",
  "queue.manualImportApplySuggestionsSelected":
    "Applica i suggerimenti alla selezione",
  "queue.manualImportSelectAll": "Seleziona tutto",
  "queue.manualImportSelectNone": "Deseleziona tutto",
  "queue.manualImportSelectInvert": "Inverti selezione",
  "queue.manualImportSelectMatching": "Seleziona corrispondenti",
  "queue.manualImportSelectMatchingLabel": "Il nome del file contiene…",
  "queue.manualImportSelectedCount": "{{count}} selezionati",
  "queue.manualImportSkipSelected": "Salta selezionati",
  "queue.manualImportAssignSelected": "Assegna destinazione ai selezionati…",
  "queue.manualImportVerdict.UPGRADE": "Miglioramento",
  "queue.manualImportVerdict.EQUAL": "Stessa qualità",
  "queue.manualImportVerdict.DOWNGRADE": "Peggioramento",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Nuovo file",
  "queue.manualImportVerdictEstimated": "stimato",
  "queue.removeFailed": "Rimozione non riuscita",
  "queue.manualImportTooltip":
    "L'importazione manuale è disponibile per gli elementi in coda che richiedono attenzione.",
  "queue.releaseTitle": "Release",
  "queue.blockReason": "Motivo del blocco",
  "queue.blockReasonFallbackUnassigned":
    "L’importazione automatica non ha identificato un titolo della libreria. Assegna un titolo per continuare.",
  "queue.blockReasonFallbackEpisodic":
    "L’importazione automatica non ha determinato un’associazione univoca di stagione ed episodio. Apri Importazione manuale e assegna la stagione e l’episodio corretti.",
  "queue.blockReasonFallbackReview":
    "L’importazione automatica richiede una verifica. Apri Importazione manuale e conferma l’associazione del file per continuare.",
  "queue.errorCode": "Codice errore",
  "queue.showDetails": "Mostra dettagli",
  "queue.hideDetails": "Nascondi dettagli",
  "queue.assignTitle": "Assegna titolo",
  "queue.reassignTitle": "Cambia titolo",
  "queue.assignTitleTitle": "Assegna titolo di download",
  "queue.assignTitleDescription":
    "Scegli il titolo della libreria a cui appartiene questo download bloccato. Scryer ricontrollerà l'importazione dopo l'assegnazione.",
  "queue.assignTitlePlaceholder": "Cerca titoli…",
  "queue.assignTitleResults": "Titoli corrispondenti",
  "queue.assignTitleEmpty": "Nessun titolo corrispondente trovato.",
  "queue.assignTitleQueued":
    "Titolo assegnato. L'importazione verrà rivalutata.",
  "queue.assignTitleFailed": "Impossibile assegnare il titolo.",
  "queue.assignTitleBeforeImport":
    "Assegnare un titolo prima di avviare l'importazione manuale.",
  "queue.ignore": "Ignorare",
  "queue.ignoreSuccess": "Download ignorato.",
  "queue.ignoreFailed": "Impossibile ignorare il download.",
  "queue.releaseHeldSources": "Rilascia le sorgenti trattenute",
  "queue.releaseHeldSourcesConfirmTitle": "Rilasciare le sorgenti trattenute?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} in {{client}} è stato importato, ma le sorgenti sono ancora trattenute. Il rilascio rimuove il blocco da ogni importazione di questo download. Le cartelle di estrazione temporanee vengono eliminate solo se ogni video al loro interno è stato importato e nient'altro le usa.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} è impostato per rimuovere i download completati. Quando Scryer conferma l'importazione, questo download e i suoi file verranno rimossi dal client di download.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} è impostato per conservare i download completati, quindi questo download resterà nel client di download.",
  "queue.releaseHeldSourcesSuccess": "Sorgenti trattenute rilasciate.",
  "queue.releaseHeldSourcesFailed":
    "Impossibile rilasciare le sorgenti trattenute.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "Le sorgenti vengono conservate per sottotitoli che richiedono ancora attenzione. Il rilascio interrompe l'attesa e rimuove l'avviso.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "Le sorgenti vengono conservate perché la rimozione dei file sostituiti da questa importazione non è terminata.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "L'estrazione degli archivi non è riuscita per questo download e i suoi archivi non estratti non sono mai stati importati. Il rilascio lo segna come importato, consentendo al client di download di rimuoverlo, solo se è dimostrato che ogni file previsto è stato importato; tutto ciò che non è mai stato importato viene rimosso con esso.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer non ha traccia del motivo per cui queste sorgenti sono trattenute. Il rilascio segna il download come importato, consentendo al client di download di rimuoverlo, solo se è dimostrato che ogni file previsto è stato importato; tutto ciò che non è mai stato importato viene rimosso con esso.",
  "queue.releaseHeldSourcesTitles": "Questo rilascio riguarda: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} rimuove i download completati una volta soddisfatti i requisiti di seeding. Quando Scryer conferma l'importazione, questo download e i suoi file verranno rimossi al termine del seeding.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer non è riuscito a determinare cosa farà {{client}} con questo download dopo il rilascio.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Sorgenti trattenute rilasciate. Il download non è stato importato completamente, quindi è tornato all'importazione e non è stato rimosso nulla.",
  "queue.releaseHeldSourcesNotSettled":
    "Sorgenti trattenute rilasciate, ma non è stato possibile aggiornare il download. Rilascia di nuovo per completare.",
  "queue.releaseHeldSourcesUnproven":
    "Sorgenti trattenute rilasciate, ma nulla dimostra che ogni file del download sia stato importato, quindi non è stato segnato come importato e nulla è stato ripulito. Importa il resto o rimuovilo tu.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Sorgenti trattenute rilasciate, ma il download non è stato finalizzato e non è stato ripulito nulla.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Alcune cartelle di estrazione temporanee sono state conservate: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "impossibile confermare la proprietà",
  "queue.releaseHeldSourcesPreservedUnsafe": "contenuto inatteso o illeggibile",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "contiene un video mai importato",
  "queue.releaseHeldSourcesPreservedInUse":
    "ancora necessaria a un'altra importazione",
  "queue.releaseHeldSourcesPreservedUnverified":
    "impossibile confermare i file importati",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "rimozione non riuscita",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "non è stato confermato che il download sia stato importato",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "non è stato possibile controllare tutte le cartelle",
  "queue.pause": "Pausa",
  "queue.pauseSuccess": "Download messo in pausa.",
  "queue.pauseFailed": "Pausa download fallita.",
  "queue.resume": "Riprendi",
  "queue.resumeSuccess": "Download ripreso.",
  "queue.resumeFailed": "Ripresa download fallita.",
  "queue.deleting": "Eliminazione…",
  "queue.deleteQueued": "Rimozione dal downloader accodata.",
  "queue.deleteFailed": "Impossibile rimuovere il download dal downloader.",
  "queue.removeFromDownloader": "Rimuovi dal downloader",
  "queue.deleteConfirmTitle": "Rimuovi dal downloader",
  "queue.deleteConfirmDescription":
    "Rimuovere questo download dal downloader? Verrà ignorato quando il downloader conferma la rimozione.",
  "queue.manualUnavailableForResult":
    "L'accodamento manuale non è disponibile per questo risultato.",
  "importHistory.retry": "Riprova importazione",
  "importHistory.retryHelp":
    "Rivaluta i file già scaricati con l’assegnazione e il profilo di qualità attuali. Non avvia un nuovo download.",
  "importHistory.retryWithPassword": "Riprova importazione con password",
  "importHistory.passwordRequired": "Password richiesta",
  "importHistory.passwordPlaceholder": "Password dell'archivio",
  "importHistory.retrySuccess": "Reimportazione avviata",
  "system.title": "Stato del sistema",
  "system.diagnosticsBundle.download": "Scarica pacchetto diagnostico",
  "system.diagnosticsBundle.preparing": "Preparazione della diagnostica…",
  "system.diagnosticsBundle.helper":
    "Log, metriche e un riepilogo delle impostazioni in un unico file per il manutentore. Il pacchetto viene ripulito al meglio delle possibilità e si può condividere in sicurezza in un ticket Discord, ma è sconsigliato condividerlo nelle issue di GitHub o nei canali Discord pubblici.",
  "system.diagnosticsBundle.failed":
    "Impossibile scaricare il pacchetto diagnostico.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Accedi di nuovo per scaricare la diagnostica.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Per scaricare la diagnostica serve il permesso delle impostazioni di sistema.",
  "system.diagnosticsBundle.refusal.failed":
    "Impossibile creare il pacchetto diagnostico. Controlla il log del server per i dettagli.",
  "system.jobsTitle": "Lavori",
  "system.loaded": "Stato del sistema caricato.",
  "system.notReady": "Servizio non pronto.",
  "system.serviceReady": "Servizio pronto",
  "system.monitoredTitlesLabel": "Titoli monitorati",
  "system.dbPathLabel": "Percorso DB",
  "system.totalTitlesLabel": "Titoli totali",
  "system.usersLabel": "Utenti",
  "system.facetLabel": "Tipi",
  "system.recentEventSample": "Campione eventi recenti",
  "system.sourcesTitle": "Sorgenti dati",
  "system.sourcesSupport":
    "Se questi servizi alimentano la tua libreria, considera una donazione se puoi.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Utenti noti",
  "settings.createUser": "Crea utente",
  "settings.username": "Nome utente",
  "settings.password": "Password",
  "settings.permissions": "Permessi",
  "settings.noUsers": "Nessun utente caricato.",
  "settings.apiKey": "Chiave API",
  "settings.existingIndexers": "Indexer esistenti",
  "settings.indexerProvider": "Provider",
  "settings.indexerInteractiveSearch": "Interattiva",
  "settings.indexerAutoSearch": "Automatica",
  "settings.indexerStatus": "Stato",
  "settings.indexerDisabledUntil": "Backoff {{time}}",
  "settings.indexerCoolingDownUntil": "In pausa · riprende {{time}}",
  "settings.indexerCoolingDownHelp":
    "L’indexer ha chiesto a Scryer di rallentare. La ricerca riprende automaticamente.",
  "settings.indexerLastError": "Errore {{time}}",
  "settings.indexerLastSearched": "Cercato {{time}}",
  "settings.indexerNoActivity": "Nessuna attività",
  "settings.indexerUpdate": "Aggiorna indexer",
  "settings.indexerCreate": "Crea indexer",
  "settings.indexerFilterPlaceholder": "Filtra per tipo di provider",
  "settings.noIndexersFound": "Nessun indexer trovato.",
  "settings.indexerConfig": "Configurazione plugin",
  "settings.indexerDynamicFieldsLoading":
    "Caricamento dei campi per questa selezione…",
  "settings.indexerDynamicFieldsError":
    "Impossibile caricare i campi per questa selezione: {{error}}",
  "settings.indexerLoginChallengeLoading":
    "Caricamento dell'immagine di accesso…",
  "settings.indexerLoginChallengeImageAlt": "Immagine di accesso",
  "settings.indexerLoginChallengeError":
    "Impossibile caricare l'immagine di accesso: {{error}}",
  "settings.indexerLoginChallengeRefresh": "Nuova immagine",
  "settings.indexerLoginChallengeRefusal.malformed":
    "Impossibile leggere l'immagine di accesso del plugin.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Questo indexer richiede un tipo di verifica di accesso che Scryer non può mostrare.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "L'immagine di accesso è in un formato che Scryer non mostra.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "L'immagine di accesso è troppo grande per essere mostrata.",
  "settings.rules": "Regole personalizzate",
  "settings.noRulesFound": "Nessuna regola personalizzata configurata.",
  "settings.trashPacksTitle": "Pacchetti lingua TRaSH Guides",
  "settings.trashPacksHelp":
    "Pacchetti di solo punteggio derivati dalle TRaSH Guides. Seleziona un pacchetto per applicare la relativa politica di lingua predefinita.",
  "settings.trashPackFrenchConflict":
    "«{{name}}» è già attivo. Disattivalo prima di attivare un altro pacchetto francese.",
  "settings.ruleCreate": "Crea regola",
  "settings.ruleUpdate": "Aggiorna regola",
  "settings.ruleDescription": "Descrizione",
  "settings.ruleRegoSource": "Sorgente Rego",
  "settings.ruleAppliedFacets": "Tipi applicati",
  "settings.ruleAppliedFacetsHelp":
    "Lascia vuoto per applicare a tutti i tipi di media.",
  "settings.ruleValidating": "Validazione…",
  "settings.ruleValid": "Regola valida.",
  "settings.ruleValidationRequired": "Nome e sorgente Rego sono obbligatori.",
  "settings.ruleLibrary": "Libreria regole",
  "settings.ruleLibraryDescription":
    "Regole predefinite aggiungibili con un clic. Seleziona un modello per compilare l'editor.",
  "settings.ruleLibraryAll": "Tutte",
  "settings.ruleLibraryCommunityEmpty":
    "Nessun pacchetto di regole della community disponibile. Aggiorna il registro dei plugin per verificare la presenza di nuovi pacchetti.",
  "settings.subtitles": "Sottotitoli",
  "settings.sub.languages": "Lingue dei Sottotitoli",
  "settings.sub.languagePickerAriaLabel": "Seleziona le lingue dei sottotitoli",
  "settings.sub.languagePickerSelect": "Seleziona le lingue...",
  "settings.sub.languagePickerSearch": "Cerca lingue...",
  "settings.sub.languagePickerEmpty": "Nessuna lingua trovata",
  "settings.sub.languagePickerRemove": "Rimuovi {{language}}",
  "settings.sub.hiPreference": "Non udenti",
  "settings.sub.forcedOnly": "Solo sottotitoli forzati",
  "settings.sub.minScoreSeries": "Punteggio minimo per le serie",
  "settings.sub.minScoreMovie": "Punteggio minimo per i film",
  "settings.sub.minScoreHelp":
    "I sottotitoli con punteggio inferiore vengono ignorati. Le serie richiedono una soglia più alta perché la corrispondenza a livello di episodio deve essere esatta.",
  "settings.sub.searchInterval": "Intervallo di ricerca (ore)",
  "settings.sub.autoDownload": "Download automatico all'importazione",
  "settings.sub.excludeAi": "Escludi i sottotitoli tradotti da AI",
  "settings.sub.excludeMachine":
    "Escludi i sottotitoli tradotti automaticamente",
  "settings.sub.syncEnabled":
    "Correggi automaticamente il timing dei sottotitoli",
  "settings.sub.syncEnabledHelp":
    "Usa l'analisi audio per correggere sfasamenti di timing nei sottotitoli scaricati.",
  "settings.sub.syncThresholdSeries":
    "Correzione automatica sotto questo punteggio (serie)",
  "settings.sub.syncThresholdMovie":
    "Correzione automatica sotto questo punteggio (film)",
  "settings.sub.syncThresholdHelp":
    "I sottotitoli con punteggio basso hanno maggiori probabilità di avere problemi di tempistica. Si presuppone che i sottotitoli al di sopra di questo punteggio siano tempestivi.",
  "settings.sub.syncMaxOffset": "Correzione massima (secondi)",
  "settings.sub.syncMaxOffsetHelp":
    "Ignora modifiche temporali maggiori di questo valore per evitare di danneggiare un sottotitolo che probabilmente è già abbastanza vicino.",
  "settings.postProcessing": "Post-elaborazione",
  "settings.pp.title": "Script di post-elaborazione",
  "settings.pp.description":
    'Gli script vengono eseguiti automaticamente dopo l\'importazione del supporto. Gli script di blocco vengono eseguiti in ordine di priorità. Gli script "fire-and-forget" vengono eseguiti in parallelo senza ritardare la pipeline di importazione.',
  "settings.pp.noScripts": "Nessuno script di post-elaborazione configurato.",
  "settings.pp.name": "Nome dello script",
  "settings.pp.namePlaceholder": "per esempio. Avvisare Plex",
  "settings.pp.descriptionLabel": "Descrizione",
  "settings.pp.descriptionPlaceholder": "Cosa fa questo script?",
  "settings.pp.scriptType": "Tipo di script",
  "settings.pp.filePath": "Percorso file",
  "settings.pp.filePathHelp": "Percorso di uno script eseguibile sul server.",
  "settings.pp.blocking": "Blocco",
  "settings.pp.fireAndForget": "Spara e dimentica",
  "settings.pp.executionMode": "Modalità di esecuzione",
  "settings.pp.timeout": "Timeout (secondi)",
  "settings.pp.timeoutLabel": "Timeout",
  "settings.pp.priority": "Priorità",
  "settings.pp.priorityHelp": "Il numero più basso viene eseguito per primo.",
  "settings.pp.facets": "Si applica a",
  "settings.pp.debug": "Cattura l'output dello script",
  "settings.pp.runHistory": "Esegui la cronologia",
  "settings.pp.noRuns": "Nessuna esecuzione ancora.",
  "settings.pp.outputNotCaptured":
    "Uscita non catturata. Abilita la modalità debug su questo script per vedere l'output.",
  "settings.pp.envHeading": "Variabili d'ambiente",
  "settings.pp.created": "Script creato.",
  "settings.pp.updated": "Scritto aggiornato.",
  "settings.pp.deleted": "Copione eliminato.",
  "settings.pp.toggled": "Script {{state}}.",
  "settings.plugins": "Plugin",
  "settings.scripts": "Script",
  "settings.pluginsRefresh": "Aggiorna registro",
  "settings.pluginAutoUpdateEnabled":
    "Aggiorna automaticamente le patch dei plugin",
  "settings.pluginAutoUpdateEnabledHelp":
    "Se attivo, l’attività pianificata «Plugin Catalog Refresh» (o la sua esecuzione manuale) aggiorna i plugin ufficiali all’ultima versione patch, ad es. 1.0.1 → 1.0.2, e installa build ottimizzate della versione installata quando ne è disponibile una. Le versioni minor e major restano a carico dell’operatore.",
  "settings.host": "Host",
  "settings.port": "Porta",
  "settings.baseUrl": "URL base",
  "settings.pluginsInstalled": "Installati",
  "settings.pluginsAvailable": "Disponibili",
  "settings.pluginsNoInstalled": "Nessun plugin installato.",
  "settings.pluginsNoAvailable": "Nessun plugin corrisponde al filtro attuale.",
  "settings.pluginsNoPlugins":
    "Nessun plugin trovato. Aggiorna il registro per controllare i plugin disponibili.",
  "settings.pluginAllCategories": "Tutte le categorie",
  "settings.pluginCategoryIndexer": "Indexer",
  "settings.pluginCategoryUsenetIndexer": "Indexer Usenet",
  "settings.pluginCategoryTorrentIndexer": "Indexer Torrent",
  "settings.pluginCategoryDownloadClient": "Client di Download",
  "settings.pluginCategoryArchiveExtractor": "Estrazione archivi",
  "settings.pluginCategoryNotification": "Notifica",
  "settings.pluginCategorySubtitleProvider": "Provider sottotitoli",
  "settings.pluginOfficialOnly": "Solo ufficiali",
  "settings.pluginInstall": "Installa",
  "settings.pluginInstalling": "Installazione…",
  "settings.pluginInstallDownloading": "Download",
  "settings.pluginInstallVerifying": "Verifica",
  "settings.pluginInstallInstalling": "Installazione",
  "settings.pluginUninstall": "Disinstalla",
  "settings.pluginRevertToBundled": "Ripristina l’integrato",
  "settings.pluginRevert": "Ripristina",
  "settings.pluginUninstallWarning":
    "La disinstallazione di questo plugin elimina definitivamente tutte le sue impostazioni. Per conservare le impostazioni, disattiva invece il plugin.",
  "settings.pluginRevertToBundledWarning":
    "Questo rimuove l’override scaricato per '{{name}}' e ripristina il plugin integrato.",
  "settings.pluginBuiltin": "Integrato",
  "settings.pluginInstalled": "Installato",
  "settings.pluginOfficial": "Ufficiale",
  "settings.pluginOverride": "Override",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Aggiornamento: v{{version}}",
  "settings.pluginUpgrade": "Aggiorna a v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "Build ottimizzata disponibile",
  "settings.pluginInstallOptimizedBuild": "Installa build ottimizzata",
  "status.pluginInstalled": "Plugin '{{name}}' installato.",
  "status.pluginInstallAlreadyInProgress":
    "Il plugin '{{name}}' è già in fase di installazione o aggiornamento.",
  "status.pluginInstallFailedWithReason":
    "Failed to install plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "Il plugin '{{name}}' è tornato alla versione integrata.",
  "status.pluginUninstalled": "Plugin '{{name}}' disinstallato.",
  "status.pluginUpgraded": "Plugin '{{name}}' aggiornato a v{{version}}.",
  "status.pluginAutoUpdateSettingsSaved":
    "Impostazione di aggiornamento automatico dei plugin salvata.",
  "status.pluginToggled": "Plugin '{{name}}' {{state}}.",
  "form.indexerNamePlaceholder": "Il mio indexer Newznab",
  "form.providerTypePlaceholder": "Tipo provider",
  "form.apiKeyInputPlaceholder": "chiave API",
  "form.apiKeyStoredPlaceholder": "memorizzata (lascia vuoto per mantenere)",
  "form.usernamePlaceholder": "nome utente",
  "form.passwordPlaceholder": "password",
  "form.newPasswordPlaceholder": "nuova password",
  "form.indexerValidation": "Nome, tipo provider e URL base sono obbligatori.",
  "qualityProfile.noProfilesFound": "Nessun profilo trovato.",
  "qualityProfile.editProfile": "Modifica profilo qualità",
  "qualityProfile.profileNameLabel": "Nome profilo",
  "qualityProfile.qualityTiersAndArchival":
    "Livelli di qualità e qualità archivistica",
  "qualityProfile.noQualityTiersSelected":
    "Nessun livello di qualità selezionato.",
  "qualityProfile.removeQualityTier": "Rimuovi livello qualità {{value}}",
  "qualityProfile.addQualityTier": "Aggiungi {{value}} alla selezione",
  "qualityProfile.availableQualityTiers": "Livelli di qualità disponibili",
  "qualityProfile.allQualityTiersSelected":
    "Tutti i livelli di qualità noti selezionati.",
  "qualityProfile.archivalQuality": "Qualità archivistica",
  "qualityProfile.archivalQualityInfo":
    "Il livello di qualità da conservare a lungo termine. Scryer potrebbe scaricare prima una qualità superiore se non esiste ancora una versione archivistica, per poi sostituirla quando viene trovata la release con qualità archivistica.",
  "qualityProfile.qualityTiers": "Livelli di qualità",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR consentito",
  "qualityProfile.detectedHdrAllowedInfo":
    "Consenti release rilevate come HDR (HDR10, HLG, Dolby Vision, ecc.). Nota: molti nomi di release non includono esplicitamente HDR, quindi questo non garantisce il filtraggio delle release HDR.",
  "qualityProfile.allowUnknownQuality": "Qualità sconosciuta consentita",
  "qualityProfile.allowUnknownQualityInfo":
    "Consenti release la cui qualità non può essere identificata dalle regole del parser. Può aiutare con encode insoliti ma potrebbe consentire corrispondenze a bassa confidenza.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Consenti release Dolby Vision. Alcuni display non sono in grado di renderizzare correttamente i contenuti Dolby Vision, quindi potrebbe non essere desiderabile per tutti.",
  "qualityProfile.preferRemux": "Remux preferito",
  "qualityProfile.preferRemuxInfo":
    "I remux sono copie in qualità piena dei media fisici. Utile principalmente con la persona Audiophile.",
  "qualityProfile.allowBdDisk": "Disco BD",
  "qualityProfile.allowBdDiskInfo":
    "Consenti release di immagini disco BD/Disc (release stile ISO/Blu-ray disc) di superare il profilo.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Upgrade consentiti",
  "qualityProfile.allowUpgradesInfo":
    "Consenti di sostituire le copie gestite con una corrispondenza migliore, mai al di sopra della qualità archivistica selezionata.",
  "qualityProfile.sourceAllowlist": "Sorgenti",
  "qualityProfile.videoCodecAllowlist": "Codec video",
  "qualityProfile.audioCodecAllowlist": "Codec audio",
  "qualityProfile.sourceAllowlistInfo":
    "Consenti solo release che corrispondono a uno dei valori di sorgente selezionati (ad esempio, WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "Nessun blocco sorgente applicato per impostazione predefinita.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Consenti solo release codificate con uno di questi codec video.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Nessun codec video bloccato per impostazione predefinita.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Consenti solo release con codec audio corrispondenti.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Nessun codec audio bloccato per impostazione predefinita.",
  "qualityProfile.noSelectedItems": "Nessuno selezionato.",
  "qualityProfile.aboutSection": "Informazioni su {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Usa fallback qualità predefinito",
  "qualityProfile.defaultCategoryProfiles": "Profili categoria predefiniti",
  "qualityProfile.scoringAndPreferences": "Valutazione e preferenze",
  "qualityProfile.scoringAndPreferencesInfo":
    "Controlla come vengono classificate e filtrate le release. Imposta una persona di valutazione, preferenze e comportamento di upgrade.",
  "qualityProfile.facetPersonaUseDefault": "Usa predefinito",
  "qualityProfile.scoringPersona": "Persona di valutazione",
  "qualityProfile.scoringPersonaInfo":
    "Pesi di valutazione predefiniti che prioritizzano diverse qualità di release. Balanced è consigliato per la maggior parte degli utenti.",
  "qualityProfile.personaBalanced": "Bilanciato",
  "qualityProfile.personaAudiophile": "Audiophile",
  "qualityProfile.personaEfficient": "Efficiente",
  "qualityProfile.personaCompatible": "Compatibile",
  "qualityProfile.scoringOverrides": "Override di valutazione",
  "qualityProfile.scoringOverridesInfo":
    "Sovrascrivi comportamenti di valutazione specifici indipendentemente dalla persona selezionata. Lascia come 'Predefinito' per usare l'impostazione della persona.",
  "qualityProfile.overrideAllowX265Non4k": "Consenti x265 a risoluzioni non 4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Consenti release codificate x265/HEVC a risoluzioni inferiori al 4K. Alcuni dispositivi hanno difficoltà con x265 a risoluzioni più basse.",
  "qualityProfile.overrideBlockDvNoFallback": "Blocca DV senza fallback",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Blocca release Dolby Vision prive di un layer di fallback HDR10, che possono apparire verdi/viola su display non DV.",
  "qualityProfile.overridePreferCompact": "Preferisci encode compatti",
  "qualityProfile.overridePreferCompactInfo":
    "Premia encode più piccoli e efficienti in banda. Utile per spazio di archiviazione limitato o streaming su connessioni lente.",
  "qualityProfile.overridePreferLossless": "Preferisci audio lossless",
  "qualityProfile.overridePreferLosslessInfo":
    "Dai punti bonus alle release con tracce audio lossless (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "Blocca AI upscaled",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Blocca release che sono state upscalate tramite AI. Queste release spesso hanno artefatti e non sono a risoluzione nativa reale.",
  "qualityProfile.cutoffTier": "Livello soglia",
  "qualityProfile.cutoffTierInfo":
    "Smetti di fare upgrade una volta raggiunto questo livello di qualità (o migliore). Previene download superflui.",
  "qualityProfile.cutoffNone": "Nessuna soglia",
  "qualityProfile.minScoreToGrab": "Punteggio minimo per il download",
  "qualityProfile.minScoreToGrabInfo":
    "Scarica solo release che raggiungono o superano questa soglia. Lascia vuoto per nessun minimo.",
  "qualityProfile.minScorePlaceholder": "Nessun minimo",
  "qualityProfile.confirmDeleteTitle": "Elimina Profilo Qualità",
  "qualityProfile.confirmDeleteDescription":
    'Sei sicuro di voler eliminare il profilo di qualità "{{name}}"? Questa operazione non può essere annullata.',
  "qualityProfile.deleteDisabledInUse":
    "Questo profilo è in uso. Rimuovilo da tutti i titoli e dalle categorie predefinite prima di eliminarlo.",
  "episode.details": "Dettagli",
  "episode.search": "Ricerca",
  "episode.blocklist": "Lista di blocco",
  "episode.overview": "Panoramica",
  "episode.fileOnDisk": "File su disco",
  "episode.airDate": "Data di messa in onda",
  "episode.numberLabel": "Episodio",
  "episode.quality": "Qualità",
  "episode.missing": "Mancante",
  "episode.noBlockedReleases":
    "Nessun rilascio bloccato registrato per questo episodio.",
  "episode.untitledRelease": "Rilascio senza titolo",
  "episode.filler": "Filler",
  "episode.recap": "Recap",
  "episode.titleTba": "Da annunciare",
  "episode.special": "Speciale",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternativo",
  "mediaFile.pendingScan": "Scansione in attesa",
  "mediaFile.scanFailed": "Scansione fallita",
  "mediaFile.primary": "Principale",
  "mediaFile.additional": "Aggiuntivo",
  "mediaFile.makePrimary": "Rendi principale",
  "mediaFile.audioCount": "{{count}} audio",
  "mediaFile.subtitleCount": "{{count}} sottotitoli",
  "mediaFile.delete": "Elimina file",
  "subtitle.search": "Cerca sottotitoli",
  "subtitle.searching": "Ricerca…",
  "subtitle.download": "Scaricamento",
  "subtitle.downloading": "Download in corso...",
  "subtitle.noResults": "Nessun sottotitolo trovato",
  "subtitle.score": "Punteggio",
  "subtitle.scoreWithValue": "Punteggio: {{score}}",
  "subtitle.hearingImpaired": "Non udenti",
  "subtitle.forced": "Forzato",
  "subtitle.aiTranslated": "Tradotto con IA",
  "subtitle.machineTranslated": "Tradotto automaticamente",
  "subtitle.external": "Esterno",
  "subtitle.manualSearch": "Ricerca manuale",
  "subtitle.providerUnavailableTitle": "Servizio sottotitoli non disponibile",
  "subtitle.providerUnavailableBody":
    "Il servizio sottotitoli non è disponibile per questo file in questo momento.",
  "subtitle.blocklist": "Elenco di blocco",
  "subtitle.blocklisted": "Sottotitolo aggiunto all'elenco di blocco",
  "subtitle.deleted": "Sottotitolo eliminato",
  "subtitle.onDisk": "Su disco",
  "subtitle.releaseInfo": "Pubblicazione",
  "subtitle.provider": "Fornitore",
  "subtitle.flags": "Indicatori",
  "subtitle.synced": "Sincronizzato",
  "settings.fillerPolicyLabel": "Politica episodi filler",
  "settings.fillerPolicyDownloadAll": "Scarica tutti gli episodi",
  "settings.fillerPolicySkipFiller": "Salta episodi filler",
  "settings.recapPolicyLabel": "Politica episodi recap",
  "settings.recapPolicyDownloadAll": "Scarica tutti gli episodi",
  "settings.recapPolicySkipRecap": "Salta episodi recap",
  "settings.monitorSpecialsLabel": "Monitora speciali e OVA",
  "settings.monitorSpecialsDescription":
    "Monitora automaticamente episodi speciali e OVA quando si aggiunge un anime",
  "settings.interSeasonMoviesLabel": "Film tra le stagioni",
  "settings.interSeasonMoviesDescription":
    "Crea voci narrative per i film canonici tra le stagioni",
  "settings.monitorFillerMoviesLabel": "Monitorare i filmati di riempimento",
  "settings.monitorFillerMoviesDescription":
    "Includi i film classificati come riempitivi nella coda di download",
  "settings.sidecarFilesTitle": "File sidecar",
  "settings.libraryFullHashBackfillTitle": "Hash in background",
  "settings.libraryFullHashBackfillLabel": "Calcola l'hash dei file di notte",
  "settings.libraryFullHashBackfillDescription":
    "Legge ogni file di questa libreria una volta, durante la notte, per registrarne l'hash completo del contenuto. Disattivalo per le librerie su dischi che tieni in standby; l'hash di un file verrà letto solo quando uno spostamento, un'importazione o un controllo ne ha bisogno.",
  "settings.libraryFullHashBackfillDisableTitle":
    "Disattivare l'hash notturno?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Disattivare questa opzione riduce la capacità di Scryer di garantire che alcuni spostamenti di file siano sicuri al 100%.",
  "settings.libraryFullHashBackfillDisableConfirm": "Disattiva",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Hash notturno attivato per questa libreria.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Hash notturno disattivato per questa libreria.",
  "settings.nfoWriteOnImportLabel": "Scrivi NFO all'importazione",
  "settings.nfoWriteOnImportDescription":
    "Scrivi file di metadati .nfo compatibili con Kodi/Jellyfin/Emby accanto ai media importati; un file .nfo esistente non viene mai sovrascritto",
  "settings.plexmatchWriteOnImportLabel": "Scrivi .plexmatch all'importazione",
  "settings.plexmatchWriteOnImportDescription":
    "Scrivi file di suggerimento Plex per un abbinamento serie preciso senza indovinare il nome",
  "settings.minAvailabilityLabel": "Disponibilità minima",
  "settings.minAvailability.announced": "Annunciato",
  "settings.minAvailability.in_cinemas": "Al cinema",
  "settings.minAvailability.released": "Uscito",
  "status.titleRequired": "Il titolo è obbligatorio.",
  "status.facetRequired": "Il tipo è obbligatorio.",
  "status.catalogAddSuccess": "{{name}} aggiunto al catalogo.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} aggiunto al catalogo. Ricerca automatica accodata.",
  "status.queueSuccess": "{{name}} accodato",
  "status.primaryMovieFileUpdated": "File principale del film aggiornato",
  "status.queuedLatest": "Accodata l'ultima release per {{name}}",
  "status.nothingFound": "Nessun risultato trovato.",
  "status.searchingTvdb": 'Ricerca metadati TVDB per "{{query}}".',
  "status.foundTvdb": "Trovati {{count}} risultato/i TVDB.",
  "status.foundNzb": "Trovati {{count}} risultato/i NZBGeek.",
  "status.renamePreviewGenerated":
    "Anteprima rinomina pronta: {{renamable}} di {{total}} file rinominabili.",
  "status.releaseMissingCandidateToken":
    "La release selezionata non dispone di un token candidato verificato.",
  "status.deleteCatalogConfirm":
    "Rimuovere {{name}} dal catalogo? Usa l'opzione qui sotto per rimuovere anche i file locali.",
  "status.titleMatchUpdated": "Corrispondenza aggiornata per {{name}}.",
  "status.languageChanged":
    "Lingua dell'interfaccia impostata su {{language}}.",
  "status.editingIndexer": "Modifica indexer {{name}}",
  "status.editingDownloadClient": "Modifica client di download {{name}}",
  "status.deletingUser": "Eliminare l'utente {{name}}?",
  "status.deletingUserListsWarning":
    "Anche le liste seguite da questo utente e la loro cronologia di sincronizzazione vengono eliminate.",
  "status.deletingIndexer": "Eliminare l'indexer {{name}}?",
  "status.userRequired": "Nome utente e password sono obbligatori.",
  "status.passwordRequired": "La password è obbligatoria.",
  "status.failedToCreate": "Creazione elemento fallita.",
  "status.failedToDelete": "Eliminazione elemento fallita.",
  "status.failedToLoad": "Caricamento dati fallito.",
  "status.failedToUpdate": "Aggiornamento elemento fallito.",
  "status.indexerCreated": "Indexer salvato.",
  "status.indexerUpdated": "Indexer aggiornato.",
  "status.mismatchRecoveryQueued":
    "Accodati {{count}} elemento/i di recupero delle discrepanze.",
  "status.titleScanSuccess":
    "Scansione completata. {{imported}} importati, {{skipped}} saltati, {{unmatched}} senza corrispondenza.",
  "status.titleMonitoringEnabled": "Monitoraggio titolo abilitato.",
  "status.titleMonitoringDisabled": "Monitoraggio titolo disabilitato.",
  "status.indexerDeleted": "Indexer {{name}} eliminato.",
  "plugins.failure.invalidConfig":
    "Il plugin non può usare queste impostazioni. Controllale e riprova.",
  "plugins.failure.authFailed":
    "Il servizio ha rifiutato le credenziali. Controlla la chiave API, il nome utente o la password.",
  "plugins.failure.rateLimited":
    "Il servizio ha chiesto a Scryer di rallentare. Riprova tra poco.",
  "plugins.failure.upstreamUnavailable":
    "Il servizio non è raggiungibile o non ha risposto. Controlla l’indirizzo e riprova.",
  "plugins.failure.unsupported": "Il plugin non supporta questa operazione.",
  "plugins.failure.temporary":
    "Il plugin ha avuto un problema temporaneo. Riprova tra poco.",
  "plugins.failure.permanent":
    "Il plugin non è riuscito a completare questa richiesta. Riprovare non servirà finché qualcosa non cambia.",
  "plugins.failure.hostFailure":
    "Il plugin si è interrotto in modo imprevisto. Il registro di Scryer contiene i dettagli.",
  "plugins.failure.timedOut":
    "Il plugin ha impiegato troppo tempo a rispondere.",
  "plugins.failure.resourceLimit": "Il plugin ha esaurito la memoria.",
  "plugins.failure.withDetail": "{{reason}} Dettagli: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "Il servizio ha rifiutato il nome utente o la password. Controllali e riprova.",
  "plugins.failure.invalidApiKey":
    "Il servizio ha rifiutato la chiave API. Controlla la chiave e riprova.",
  "plugins.failure.invalidPasskey":
    "Il servizio ha rifiutato la passkey. Controlla la passkey e riprova.",
  "plugins.failure.invalidCookie":
    "Il servizio ha rifiutato il cookie di sessione. Copia un nuovo cookie dal browser e riprova.",
  "plugins.failure.captchaRequired":
    "Il servizio richiede un CAPTCHA. Accedi una volta dal suo sito web, poi riprova.",
  "plugins.failure.twoFactorRequired":
    "Il servizio richiede un codice di autenticazione a due fattori per questo accesso. Usa invece una chiave API o una password per app.",
  "plugins.failure.accountBanned":
    "Il servizio ha bannato questo account. Contatta il servizio per risolvere il problema.",
  "plugins.failure.accountDisabled":
    "Il servizio ha disattivato questo account. Controlla l'account sul sito web del servizio.",
  "plugins.failure.endpointNotFound":
    "Il servizio non è stato trovato a questo indirizzo. Controlla l'URL e il percorso di base.",
  "plugins.failure.tlsError":
    "La connessione sicura al servizio non è riuscita. Controlla l'indirizzo e il suo certificato.",
  "plugins.failure.invalidResponse":
    "Il servizio ha inviato una risposta che il plugin non è riuscito a leggere. Controlla che l'indirizzo punti al servizio giusto.",
  "plugins.failure.quotaExceeded":
    "L'account ha esaurito la sua quota presso il servizio. Attendi che venga reimpostata o aumenta il limite.",
  "plugins.failure.itemNotFound": "Il servizio non ha più questo elemento.",
  "plugins.failure.downloadRejected":
    "Il client di download ha rifiutato questo download.",
  "plugins.failure.pathNotWritable":
    "Il plugin non è riuscito a scrivere nella cartella configurata. Controlla che esista e sia scrivibile.",
  "plugins.failure.unknown": "Il plugin ha segnalato un problema: {{code}}.",
  "status.testingIndexerConnection": "Test connessione…",
  "status.indexerConnectionTestPassed": "Test connessione indexer superato.",
  "status.indexerConnectionTestFailed": "Test connessione indexer fallito.",
  "status.ruleCreated": "Regola salvata.",
  "status.ruleUpdated": "Regola aggiornata.",
  "status.ruleDeleted": "Regola {{name}} eliminata.",
  "status.ruleToggled": "Regola {{name}} {{state}}.",
  "status.editingRule": "Modifica regola {{name}}",
  "status.deletingRule": "Eliminare la regola {{name}}?",
  "status.downloadClientCreated": "Client di download salvato.",
  "status.downloadClientUpdated": "Client di download aggiornato.",
  "status.testingDownloadClient": "Test connessione {{client}}…",
  "status.downloadClientConnectionTestPassed":
    "Test connessione {{client}} superato.",
  "status.downloadClientConnectionTestFailed":
    "Test connessione {{client}} fallito.",
  "status.autoSearchNoCandidates":
    "Nessuna release trovata per {{name}}: nessun indexer ha restituito candidati. Controlla le categorie di routing e lo stato degli indexer.",
  "status.autoSearchAllRejected":
    "Nessuna release trovata per {{name}}: la ricerca automatica ha rifiutato tutti i {{count}} candidati. {{reasons}}",
  "status.queueFailed": "Operazione di accodamento fallita.",
  "status.apiError": "Richiesta fallita",
  "user.created": "Utente {{name}} creato.",
  "user.permissionsUpdated": "Permessi aggiornati per {{name}}.",
  "user.passwordUpdated": "Password aggiornata per {{name}}.",
  "profile.accountInfo": "Account",
  "profile.changePassword": "Cambia password",
  "profile.currentPassword": "Password attuale",
  "profile.newPassword": "Nuova password",
  "profile.confirmPassword": "Conferma password",
  "profile.passwordMismatch": "Le password non coincidono",
  "profile.passwordUpdated": "Password aggiornata con successo.",
  "profile.passkeys": "Passkey",
  "profile.passkeysDescription":
    "Aggiungi o rimuovi passkey per accedere più velocemente dai tuoi dispositivi.",
  "profile.passkeyAdd": "Aggiungi passkey",
  "profile.passkeyAdding": "Aggiunta passkey…",
  "profile.passkeyLabel": "Passkey",
  "profile.passkeyCreatedAt": "Creata",
  "profile.passkeyLastUsedAt": "Ultimo utilizzo",
  "profile.passkeyNeverUsed": "Mai usata",
  "profile.passkeyAdded": "Passkey aggiunta.",
  "profile.passkeyDeleted": "Passkey rimossa.",
  "profile.passkeyDeleteFailed": "Impossibile rimuovere la passkey.",
  "profile.passkeyOperationFailed": "La richiesta passkey non è riuscita.",
  "auth.signIn": "Accedi",
  "auth.signingIn": "Accesso in corso…",
  "auth.username": "Nome utente",
  "auth.password": "Password",
  "auth.passkeySigningIn": "Accesso con passkey…",
  "auth.passkeyUnsupported": "Questo browser non supporta le passkey.",
  "auth.passkeyCancelled": "La richiesta della passkey è stata annullata.",
  "auth.logoutButton": "Esci",
  "nav.wanted": "Ricercati",
  "wanted.title": "Elementi ricercati",
  "wanted.refreshing": "Aggiornamento…",
  "wanted.colLatestDecision": "Ultima decisione",
  "wanted.totalCount": "{{count}} elementi",
  "wanted.colTitle": "Titolo",
  "wanted.colType": "Tipo",
  "wanted.colStatus": "Stato",
  "wanted.colConvergence": "Convergenza",
  "wanted.colLastSearch": "Ultima ricerca",
  "wanted.colIndexers": "Indicizzatori",
  "wanted.convergence.searching": "Ricerca {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Monitoraggio RSS",
  "wanted.convergence.convergedHint":
    "Tutti gli indicizzatori sono stati cercati: le nuove release arrivano via RSS. Avvia una ricerca per ricontrollare.",
  "wanted.convergence.deferred": "In attesa della quota dell'indicizzatore",
  "wanted.convergence.deferredHint":
    "Tutti gli indicizzatori rimanenti sono in raffreddamento o senza quota; la ricerca riprende automaticamente.",
  "wanted.convergence.queuedHot": "In coda · recente",
  "wanted.convergence.queuedCold": "In coda · lungo periodo",
  "wanted.searchJobStarted": "Ricerca avviata.",
  "wanted.searchJobComplete":
    "Ricerca completata: {{processed}} cercati, {{grabbed}} prelevati, {{failed}} falliti.",
  "wanted.searchJobCancelled":
    "Ricerca annullata dopo {{processed}} elementi; {{grabbed}} prelevati.",
  "wanted.colPhase": "Fase",
  "wanted.colScore": "Punteggio",
  "wanted.searchNow": "Cerca ora",
  "wanted.pause": "Pausa",
  "wanted.resume": "Riprendi",
  "wanted.actionRecoverMismatch": "Recupera discrepanza",
  "wanted.status.wanted": "Ricercato",
  "wanted.status.grabbed": "Acquisito",
  "wanted.status.completed": "Completato",
  "wanted.status.paused": "In pausa",
  "wanted.type.movie": "Film",
  "wanted.type.episode": "Episodio",
  "wanted.type.seriesMovie": "Film di serie",
  "wanted.decision.eligible": "Idoneo",
  "wanted.decision.titleMismatch": "Titolo non corrispondente",
  "wanted.decision.qualityBlocked": "Bloccato dalla qualità",
  "wanted.decision.episodeAvailabilityBlocked":
    "In attesa della data di messa in onda",
  "wanted.decision.upgradeRejected": "Aggiornamento rifiutato",
  "wanted.decision.pendingDelay": "Ritardo in attesa",
  "wanted.decision.alreadyActive": "Già attivo",
  "wanted.decision.acceptInitial": "Accetta iniziale",
  "wanted.decision.acceptUpgrade": "Accetta aggiornamento",
  "wanted.decision.rejectInsufficientDelta": "Delta insufficiente",
  "wanted.decision.rejectCooldown": "Tempo di attesa",
  "wanted.decision.rejectNotAllowed": "Non consentito",
  "wanted.loadingDecisions": "Caricamento decisioni release…",
  "wanted.noDecisions": "Nessuna decisione release ancora registrata.",
  "wanted.noItems": "Nessun elemento ricercato trovato.",
  "wanted.context.movie": "Oggetto ricercato nel film",
  "wanted.context.episode": "Oggetto ricercato dall'episodio",
  "wanted.context.seasonEpisode":
    "Articolo ricercato per l'episodio della stagione {{seasonNumber}}.",
  "wanted.context.seriesMovie": "Articolo ricercato per un film di serie",
  "wanted.prev": "Precedente",
  "wanted.next": "Successivo",
  "wanted.timeNow": "ora",
  "wanted.timeHoursMinutes": "{{hours}}h {{minutes}}m",
  "wanted.timeMinutes": "{{minutes}}m",
  "wanted.decRelease": "Release",
  "wanted.decDecision": "Decisione",
  "wanted.decScore": "Punteggio",
  "wanted.decDelta": "Delta",
  "wanted.decSize": "Dimensione",
  "wanted.decDate": "Data",
  "wanted.tabWanted": "Elementi ricercati",
  "wanted.tabCutoff": "Soglia non raggiunta",
  "cutoff.title": "Upgrade",
  "cutoff.searchAll": "Cerca tutti",
  "cutoff.searchProgress": "Ricerca {{current}} di {{total}}…",
  "cutoff.colTitleEpisode": "Titolo / Episodio",
  "cutoff.colCurrentQuality": "Attuale",
  "cutoff.colTargetQuality": "Obiettivo",
  "cutoff.noItems":
    "Tutti i film e gli episodi monitorati soddisfano la soglia del profilo qualità.",
  "cutoff.totalCount": "{{count}} elementi sotto la soglia",
  "cutoff.filterFacet": "Tipo",
  "cutoff.allFacets": "Tutti i tipi",
  "settings.notifications": "Notifiche",
  "settings.notificationChannels": "Canali",
  "settings.notificationSubscriptions": "Sottoscrizioni",
  "settings.notificationChannelCreate": "Aggiungi canale",
  "settings.notificationChannelUpdate": "Aggiorna canale",
  "settings.notificationSubscriptionCreate": "Aggiungi sottoscrizione",
  "settings.notificationSubscriptionUpdate": "Aggiorna sottoscrizione",
  "settings.notificationNoChannels": "Nessun canale di notifica configurato.",
  "settings.notificationNoSubscriptions":
    "Nessuna sottoscrizione di notifica configurata.",
  "settings.notificationEventType": "Tipo di evento",
  "settings.notificationScope": "Ambito",
  "settings.notificationScope.global": "Globale",
  "settings.notificationScope.facet": "Sfaccettatura",
  "settings.notificationScope.title": "Titolo",
  "settings.notificationScopeId": "ID dell'ambito",
  "settings.notificationScopeIdPlaceholderTitle": "Titolo identificativo",
  "settings.notificationChannel": "Canale",
  "settings.notificationTest": "Prova",
  "settings.notificationTestSuccess": "Notifica di prova inviata con successo.",
  "settings.notificationTestFailed": "Notifica di prova fallita.",
  "settings.notificationProviderType": "Tipo provider",
  "settings.notificationNoProviders":
    "Nessun plugin di notifica installato. Installa prima un plugin di notifica dalla pagina Plugin.",
  "settings.notificationJellyfinSubscriptionHint":
    "Import Complete is the usual post-import Jellyfin / Silo scan trigger. Only Jellyfin / Silo events that can refresh the library are available here.",
  "settings.notificationEvent.grab": "Release acquisita",
  "settings.notificationEvent.download": "Download Fallito",
  "settings.notificationEvent.upgrade": "Aggiornamento importato",
  "settings.notificationEvent.importComplete": "Importazione completata",
  "settings.notificationEvent.importRejected": "Importazione bloccata",
  "settings.notificationEvent.rename": "File rinominato",
  "settings.notificationEvent.titleAdded": "Titolo aggiunto",
  "settings.notificationEvent.titleDeleted": "Titolo cancellato",
  "settings.notificationEvent.titleMoved": "Titolo spostato",
  "settings.notificationEvent.fileDeleted": "File eliminato",
  "settings.notificationEvent.fileRestored": "File ripristinato",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "File eliminato per l'aggiornamento",
  "settings.notificationEvent.postProcessingCompleted":
    "Post-elaborazione completata",
  "settings.notificationEvent.subtitleDownloaded": "Sottotitoli scaricati",
  "settings.notificationEvent.subtitleSearchFailed":
    "Ricerca dei sottotitoli non riuscita",
  "settings.notificationEvent.mediaRequestSubmitted":
    "Richiesta multimediale inviata",
  "settings.notificationEvent.mediaRequestApproved":
    "Richiesta multimediale approvata",
  "settings.notificationEvent.mediaRequestRejected":
    "Richiesta multimediale rifiutata",
  "settings.notificationEvent.mediaRequestCanceled":
    "Richiesta multimediale annullata",
  "settings.notificationEvent.healthIssue": "Problema sanitario",
  "settings.notificationEvent.healthRestored": "Salute ripristinata",
  "settings.notificationEvent.applicationUpdate":
    "Aggiornamento dell'applicazione",
  "settings.notificationEvent.manualInteractionRequired":
    "Interazione manuale richiesta",
  "settings.notificationEvent.test": "Notifica di prova",
  "settings.notificationEvent.listTitleAdded": "Titolo aggiunto da lista",
  "settings.notificationEvent.listRequestSubmitted":
    "Richiesta da lista inviata",
  "settings.notificationEvent.listItemHeld": "Elemento di lista trattenuto",
  "settings.notificationEvent.listTitleLeft": "Titolo uscito dalla lista",
  "settings.notificationEvent.listSyncFailed":
    "Sincronizzazione lista non riuscita",
  "settings.notificationEvent.listUnfollowed": "Lista non più seguita",
  "status.notificationChannelCreated": "Canale di notifica salvato.",
  "status.notificationChannelUpdated": "Canale di notifica aggiornato.",
  "status.notificationChannelDeleted": "Canale di notifica {{name}} eliminato.",
  "status.notificationSubscriptionCreated":
    "Sottoscrizione di notifica salvata.",
  "status.notificationSubscriptionUpdated":
    "Sottoscrizione di notifica aggiornata.",
  "status.notificationSubscriptionDeleted":
    "Sottoscrizione di notifica eliminata.",
  "status.editingNotificationChannel": "Modifica canale {{name}}",
  "status.deletingNotificationChannel":
    "Eliminare il canale di notifica {{name}}?",
  "status.editingNotificationSubscription": "Modifica sottoscrizione",
  "status.deletingNotificationSubscription":
    "Eliminare questa sottoscrizione di notifica?",
  "wanted.tabPending": "In attesa",
  "pending.title": "Release in attesa",
  "pending.noItems": "Nessuna release in attesa.",
  "pending.colRelease": "Release",
  "pending.colScore": "Punteggio",
  "pending.colSize": "Dimensione",
  "pending.colIndexer": "Indexer",
  "pending.colAddedAt": "Aggiunto",
  "pending.colDelayUntil": "Disponibile",
  "pending.colReason": "Motivo",
  "pending.colRole": "Ruolo",
  "pending.role.primary": "Principale",
  "pending.role.fallback": "Alternativa",
  "pending.forceGrab": "Scarica ora",
  "pending.dismiss": "Ignora",
  "pending.grabbed": "Release scaricata.",
  "pending.dismissed": "Release ignorata.",
  "setup.welcomeTitle": "Benvenuto in Scryer",
  "setup.welcomeDescription": "Configuriamo l'essenziale per iniziare.",
  "setup.freshSetup": "Configura da zero",
  "setup.freshSetupDescription":
    "Configura percorsi media, installa provider come qBittorrent e aggiungi client e indexer passo dopo passo.",
  "setup.importSetup": "Importa da Sonarr / Radarr",
  "setup.importSetupDescription":
    "Porta la tua configurazione esistente in Scryer.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Percorsi media",
  "setup.stepPlugins": "Plugin",
  "setup.stepDownloadClient": "Client di download",
  "setup.stepIndexer": "Indexer",
  "setup.stepSummary": "Riepilogo",
  "setup.stepConnect": "Connetti",
  "setup.personaTitle": "Preferenze qualità",
  "setup.personaDescription":
    "Scegli un obiettivo di qualità e un focus di valutazione per ogni tipo di contenuto.",
  "setup.facetMovies": "Film",
  "setup.facetSeries": "Serie",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Qualità",
  "setup.scoringFocus": "Persona",
  "setup.personaBalancedDesc":
    "Impostazioni sensate per la maggior parte delle configurazioni. Buona qualità senza inseguire release remux.",
  "setup.personaAudiophileDesc":
    "Massima fedeltà. Priorità a BluRay, remux, audio lossless, HDR e file grandi.",
  "setup.personaEfficientDesc":
    "Miglior qualità per GB. Preferisce x265, WEB-DL, encode compatti.",
  "setup.personaCompatibleDesc":
    "Riproduzione su qualsiasi dispositivo. H.264 su H.265, evita Dolby Vision, ampio supporto dispositivi.",
  "setup.pluginsTitle": "Installa i provider che vuoi usare",
  "setup.pluginsDescription":
    "Alcuni servizi, come qBittorrent, vengono aggiunti come plugin prima di poter essere configurati in Scryer.",
  "setup.pluginsBuiltInTitle": "Già inclusi",
  "setup.pluginsBuiltInDescription":
    "NZBGet e SABnzbd sono pronti per essere configurati senza installare nulla di aggiuntivo.",
  "setup.pluginsAvailableHint":
    "Installa i plugin ufficiali che intendi usare su questo host. Potrai sempre modificarli in seguito nelle Impostazioni.",
  "setup.pluginsNoneFound":
    "Nessun plugin trovato. Aggiorna il registro o continua con i provider integrati.",
  "setup.mediaPathsTitle": "Dove sono archiviati i tuoi media?",
  "setup.mediaPathsDescription":
    "Imposta le cartelle radice in cui Scryer organizzerà i tuoi film e le tue serie.",
  "setup.moviesPath": "Percorso film",
  "setup.seriesPath": "Percorso serie",
  "setup.animePath": "Percorso anime",
  "setup.optional": "(opzionale)",
  "setup.browse": "Sfoglia",
  "setup.mediaPathNotReachable": "Non ancora raggiungibile",
  "setup.mediaPathsNotReachableWarning":
    "Alcuni percorsi multimediali non sono ancora raggiungibili. Sono stati salvati e possono essere modificati in seguito nelle Impostazioni.",
  "setup.mediaPathsVerificationUnavailable":
    "Non è stato possibile verificare questi percorsi. Puoi continuare e modificarli in seguito nelle Impostazioni.",
  "setup.downloadClientTitle": "Aggiungi un client di download",
  "setup.downloadClientDescription":
    "Scryer invia i download al tuo client preferito. I plugin installati nel passaggio precedente appariranno qui.",
  "setup.indexerTitle": "Aggiungi un indexer",
  "setup.indexerDescription":
    "Gli indexer forniscono il database di release che Scryer utilizza per la ricerca.",
  "setup.summaryTitle": "È tutto pronto",
  "setup.summaryDescription":
    "Ecco cosa hai configurato. Puoi modificare qualsiasi impostazione in seguito nelle Impostazioni.",
  "setup.summaryPersona": "Persona",
  "setup.summaryMediaPaths": "Percorsi media",
  "setup.summaryDownloadClient": "Client di download",
  "setup.summaryIndexer": "Indexer",
  "setup.next": "Avanti",
  "setup.back": "Indietro",
  "setup.finish": "Completa configurazione",
  "setup.importOnly": "Importa soltanto",
  "setup.importAndScan": "Importa e analizza",
  "setup.connectionSuccess": "Connessione riuscita",
  "setup.connectionFailed": "Connessione fallita",
  "setup.saved": "Salvato",
  "setup.required": "Questo campo è obbligatorio",
  "setup.skip": "Salta",
  "setup.skipSetup": "Salta completamente la configurazione",
  "setup.skipping": "Salto…",
  "setup.findApiKey": "Trova la tua chiave API",
  "setup.connectAndScan": "Connetti e scansiona",
  "setup.connectError": "Connessione fallita",
  "setup.connected": "connesso",
  "setup.notSupported": "Non supportato",
  "setup.importing": "Importazione…",
  "setup.summaryImportedClients": "Client di download importati",
  "setup.summaryImportedIndexers": "Indexer importati",
  "setup.apiKeyMasked":
    "Sonarr/Radarr nasconde questa chiave API. Inseriscila manualmente per continuare l'importazione:",
  "settings.runSetupWizard": "Avvia configurazione guidata",
  "history.title": "Cronologia",
  "history.empty": "Nessun evento nella cronologia",
  "history.event": "Evento",
  "history.titleColumn": "Titolo",
  "history.date": "Data",
  "history.allEvents": "Tutti gli eventi",
  "history.grabbed": "Acquisito",
  "history.downloadFailed": "Download non riuscito",
  "history.blocklisted": "Bloccato",
  "history.imported": "Importato",
  "history.importFailed": "Importazione fallita",
  "history.importSkipped": "Importazione saltata",
  "history.importRejectedByRule": "Rifiutata da regola",
  "history.downloadCompleted": "Scaricato",
  "history.fileDeleted": "Eliminato",
  "history.fileRestored": "Ripristinato",
  "history.fileRenamed": "Rinominato",
  "history.rematched": "Riassegnato",
  "history.seedingStarted": "In seeding",
  "history.seedingCompleted": "Seeding completato",
  "history.subtitleDownloaded": "Sottotitolo scaricato",
  "history.subtitleFailed": "Sottotitolo non riuscito",
  "history.subtitleDeleted": "Sottotitolo eliminato",
  "history.subtitleBlocklisted": "Sottotitolo bloccato",
  "history.downloadIgnored": "Ignorato",
  "history.downloadMissing": "Non visibile nel client",
  "history.actions": "Azioni",
  "history.expandDetails": "Espandi i dettagli dell'evento",
  "history.collapseDetails": "Comprimi i dettagli dell'evento",
  "history.collectionId": "ID raccolta",
  "history.episodeCountSingle": "1 episodio",
  "history.episodeCountMultiple": "{{count}} episodi",
  "history.unknownEvent": "Sconosciuto",
  "history.noMore": "Nessun altro evento",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Carica altri",
  "settings.recycleBin": "Cestino",
  "settings.recycleBinEnabled": "Abilita cestino",
  "settings.recycleBinEnabledHelp":
    "I file multimediali eliminati e sostituiti vengono spostati nel cestino prima della rimozione definitiva.",
  "settings.recycleBinEnabledReadonly":
    "Lo stato del cestino è controllato dagli utenti che possono gestire la configurazione.",
  "settings.recycleBinSection": "Gestisci i file multimediali riciclati",
  "settings.recycleBinLibraryFilter": "Librerie",
  "settings.recycleBinEmpty": "Il cestino è vuoto.",
  "settings.recycleBinNoManageableLibraries":
    "Non sono disponibili librerie per la gestione degli elementi del cestino.",
  "settings.recycleBinRestore": "Ripristina",
  "settings.recycleBinDelete": "Cancella",
  "settings.recycleBinEmptyAll": "Cestino vuoto",
  "settings.recycleBinEmptyConfirm":
    "Eliminare definitivamente {{count}} elementi nella vista corrente del cestino? Questa operazione non può essere annullata.",
  "settings.recycleBinReason": "Motivo",
  "settings.recycleBinSize": "Dimensione",
  "settings.recycleBinRecycled": "Riciclato",
  "status.recycleBinSettingsSaved": "Impostazioni del cestino salvate.",
  "settings.recycleBinPathExistingItems":
    "Cambiando la cartella, gli elementi già riciclati vengono spostati nella nuova cartella. Un elemento che non può essere spostato resta nella cartella precedente ed è elencato qui dopo il salvataggio.",
  "settings.recycleBinRelocatedOne":
    "{{count}} elemento riciclato spostato nella nuova cartella.",
  "settings.recycleBinRelocatedOther":
    "{{count}} elementi riciclati spostati nella nuova cartella.",
  "settings.recycleBinRelocationFailedOne":
    "Impossibile spostare {{count}} elemento riciclato:",
  "settings.recycleBinRelocationFailedOther":
    "Impossibile spostare {{count}} elementi riciclati:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Impostazioni del cestino salvate, ma alcuni elementi riciclati non sono stati spostati.",
  "appUpgrade.title": "Aggiornamento dell’applicazione",
  "appUpgrade.subtitle": "Versione e gestione degli aggiornamenti",
  "appUpgrade.upgradeNow": "Aggiorna ora",
  "appUpgrade.confirmTitle": "Aggiornare l’applicazione?",
  "appUpgrade.confirmDescription": "Aggiornare alla versione {{version}}?",
  "appUpgrade.confirmAction": "Avvia aggiornamento",
  "appUpgrade.restartNotice":
    "Scryer verrà riavviato durante questo aggiornamento.",
  "appUpgrade.uacNotice":
    "Windows mostrerà una richiesta locale di elevazione.",
  "appUpgrade.startFailed": "Impossibile avviare l’aggiornamento.",
  "appUpgrade.targetChanged":
    "L’aggiornamento disponibile è cambiato. Controllalo e riprova.",
  "appUpgrade.loading": "Caricamento dello stato dell’aggiornamento…",
  "appUpgrade.currentVersion": "Versione corrente",
  "appUpgrade.availableVersion": "Versione disponibile",
  "appUpgrade.noUpdate": "Nessun aggiornamento disponibile",
  "appUpgrade.installationKind": "Tipo di installazione",
  "appUpgrade.managementOwner": "Gestore dell’aggiornamento",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Operatore",
  "appUpgrade.eligibility": "Idoneità all’aggiornamento",
  "appUpgrade.eligibility.eligible":
    "Questa installazione può aggiornarsi dall’applicazione.",
  "appUpgrade.eligibility.managed_by_docker":
    "Questa installazione è gestita da Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Questa installazione è gestita da Homebrew.",
  "appUpgrade.eligibility.managed_by_winget":
    "Questa installazione è gestita da winget.",
  "appUpgrade.eligibility.windows_supervised":
    "Questa installazione Windows è gestita esternamente.",
  "appUpgrade.eligibility.disabled_by_operator":
    "Gli aggiornamenti nell’app sono disabilitati dall’operatore.",
  "appUpgrade.eligibility.unsupported_layout":
    "Questo layout di installazione non è supportato.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "La cartella di installazione non è scrivibile.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS sta eseguendo Scryer da una copia temporanea. Sposta Scryer nella cartella Applicazioni e aprilo da lì.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer è in esecuzione da un volume di sola lettura. Trascina Scryer nella cartella Applicazioni e aprilo da lì.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Questa app non è stata avviata dall'app Scryer, quindi non può riavviarsi dopo un aggiornamento.",
  "appUpgrade.eligibility.unknown":
    "L’idoneità all’aggiornamento non è disponibile.",
  "appUpgrade.rebootRequired":
    "Riavviare Windows per completare questo aggiornamento.",
  "appUpgrade.activeRun": "Aggiornamento in corso",
  "appUpgrade.latestRun": "Ultimo aggiornamento",
  "appUpgrade.runStatusLabel": "Stato: {{status}}",
  "appUpgrade.runStatus.queued": "In coda",
  "appUpgrade.runStatus.discovering": "Preparazione",
  "appUpgrade.runStatus.running": "In corso",
  "appUpgrade.runStatus.completed": "Completato",
  "appUpgrade.runStatus.warning": "Completato con avvisi",
  "appUpgrade.runStatus.failed": "Non riuscito",
  "appUpgrade.phase.checking": "Controllo",
  "appUpgrade.phase.downloading": "Download",
  "appUpgrade.phase.verifying": "Verifica",
  "appUpgrade.phase.staging": "Preparazione",
  "appUpgrade.phase.applying": "Applicazione",
  "appUpgrade.phase.awaiting_elevation": "In attesa di elevazione",
  "appUpgrade.phase.restarting": "Riavvio",
  "appUpgrade.phase.reboot_required": "Riavvio richiesto",
  "appUpgrade.phase.unknown": "In elaborazione",
  "appUpgrade.downloadProgress": "Scaricati {{downloaded}} di {{total}}",
  "appUpgrade.downloadedBytes": "Scaricati {{downloaded}}",
  "appUpgrade.operatorGuidance": "Aggiornamento gestito dall’operatore",
  "appUpgrade.guidance.winget":
    "Eseguire questo comando in un terminale elevato.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Scaricare la nuova immagine e ricreare il contenitore con la configurazione di distribuzione.",
  "appUpgrade.guidance.homebrew": "Eseguire questo comando in un terminale.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "Gli aggiornamenti nell’app sono disabilitati da una variabile d’ambiente.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Usare il metodo di aggiornamento fornito dall’operatore di questa installazione.",
  "appUpgrade.installationKind.portable": "Portatile",
  "appUpgrade.installationKind.directMsi": "MSI diretto",
  "appUpgrade.installationKind.macosAppBundle": "App macOS",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows supervisionato",
  "appUpgrade.installationKind.disabled": "Disabilitato",
  "appUpgrade.installationKind.unsupported": "Non supportato",
  "appUpgrade.success": "Aggiornato a {{version}}",
  "appUpgrade.failed": "Aggiornamento non riuscito.",
  // ── Lifecycle rules ──
  "settings.lifecycleRules": "Regole del ciclo di vita",
  "nav.rules": "Regole",
  "settings.rulesScoring": "Regole di punteggio",
  "settings.lifecycleNavRules": "Regole",
  "settings.lifecycleNavTry": "Prova una regola",
  "settings.lifecycleNavHistory": "Cronologia",
  "settings.lifecycleRuleAction": "Azione",
  "settings.lifecycleRuleView": "Visualizza",
  "settings.lifecycleRuleViewTitle": "Visualizza regola integrata",
  "settings.lifecycleRuleSystemOwnedNote":
    "Questa regola è fornita con Scryer e non può essere modificata. Cambia il suo stato dall'elenco delle regole.",
  "settings.lifecycleRuleGraceDays": "Giorni di tolleranza",
  "settings.lifecycleRuleGraceDaysHelp":
    "Giorni dalla prima corrispondenza della regola prima che l'azione venga eseguita (nessuna azione viene ancora eseguita).",
  "settings.lifecycleRuleLibraries": "Ambito delle librerie",
  "settings.lifecycleRuleLibrariesHelp":
    "Lascia tutte le librerie deselezionate per applicare la regola all'intera collezione.",
  "settings.lifecycleRuleLibrariesAll": "Tutte le librerie",
  "settings.lifecycleRuleCreate": "Crea regola del ciclo di vita",
  "settings.lifecycleRuleUpdate": "Aggiorna regola del ciclo di vita",
  "settings.lifecycleRuleCopy": "Copia come nuova regola",
  "settings.lifecycleRuleCreateNew": "Crea una nuova regola del ciclo di vita",
  "settings.lifecycleRuleValidationRequired":
    "Nome, sorgente del matcher e un'azione sono obbligatori.",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "Vuoi scartare le modifiche non salvate?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "L'editor delle regole del ciclo di vita contiene modifiche non salvate che andranno perse.",
  "settings.lifecycleRuleDeleting":
    "Eliminare la regola del ciclo di vita {{name}}?",
  "settings.noLifecycleRulesFound":
    "Nessuna regola del ciclo di vita al momento.",
  "settings.lifecycleActionDoNothing": "Non fare nulla",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Smetti di monitorare l'ambito, mantieni i file",
  "settings.lifecycleActionDeleteTitleAndFiles":
    "Elimina il titolo e i suoi file",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Smetti di monitorare il titolo, elimina tutti i file",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Smetti di monitorare la serie, elimina i file esistenti",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Smetti di monitorare l'ambito, elimina i suoi file",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Smetti di monitorare la stagione, elimina i suoi file, poi elimina la serie se resta vuota",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Smetti di monitorare la stagione, poi smetti di monitorare la serie se resta vuota",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Cambia il profilo di qualità e cerca se è cambiato",
  "settings.lifecyclePreviewTitle": "Anteprima",
  "settings.lifecyclePreviewSubtitle":
    "Esegui il matcher su titoli reali. L'anteprima è in sola lettura: riporta ciò che corrisponderebbe e non modifica nulla.",
  "settings.lifecyclePreviewLibrary": "Libreria",
  "settings.lifecyclePreviewLibraryPlaceholder": "Seleziona una libreria",
  "settings.lifecyclePreviewLimit": "Titoli",
  "settings.lifecyclePreviewLimitHelp": "Fino a {{max}} titoli per esecuzione.",
  "settings.lifecyclePreviewRun": "Esegui anteprima",
  "settings.lifecyclePreviewRunning": "Anteprima in corso...",
  "settings.lifecyclePreviewNoTitles": "Nessun titolo è stato valutato.",
  "settings.lifecyclePreviewColOutcome": "Esito",
  "settings.lifecyclePreviewColReasons": "Codici motivo",
  "settings.lifecyclePreviewOutcomeMatch": "CORRISPONDE",
  "settings.lifecyclePreviewOutcomeNoMatch": "NON CORRISPONDE",
  "settings.lifecyclePreviewOutcomeUnknown": "SCONOSCIUTO",
  "settings.lifecyclePreviewOutcomeError": "ERRORE",
  "settings.lifecyclePreviewMeta": "Valutato {{time}} · matcher {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Regola",
  "settings.lifecyclePreviewRuleSelectPlaceholder":
    "Seleziona una regola salvata",
  "settings.lifecycleRuleUpdated": "Regola del ciclo di vita aggiornata.",
  "settings.lifecycleRuleCreated":
    "Regola del ciclo di vita creata e salvata come disattivata.",
  "settings.lifecycleRuleDeleted":
    "Regola del ciclo di vita {{name}} eliminata.",

  // ── Regole del ciclo di vita — stato dell'istanza ──

  // ── Regole del ciclo di vita — cancelli dell'istanza ──

  // ── Regole del ciclo di vita — modalità e armamento ──
  "settings.lifecycleArmDestructiveLoading":
    "Conteggio dei candidati già in carico a questa regola…",
  "settings.lifecycleArmDestructiveCount":
    "Si potrebbe agire su {{count}} candidati.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Questa regola non ha al momento candidati su cui si possa agire.",
  "settings.lifecycleArmDestructiveCountChanged":
    "Il numero è cambiato mentre leggevi: questa regola ora ne ha {{count}}. Controlla la cifra e conferma di nuovo.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Ho capito che questa regola può eliminare i file di {{count}} titoli.",

  // ── Regole del ciclo di vita — candidati ──
  "settings.lifecycleCandidatesFilterRule": "Regola",
  "settings.lifecycleCandidatesFilterState": "Stato",
  "settings.lifecycleCandidatesFilterLibrary": "Libreria",
  "settings.lifecycleCandidatesAllRules": "Tutte le regole",
  "settings.lifecycleCandidatesAllStates": "Tutti gli stati",
  "settings.lifecycleCandidatesAllLibraries": "Tutte le librerie",
  "settings.lifecycleCandidatesColRule": "Regola",
  "settings.lifecycleCandidatesColState": "Stato",
  "settings.lifecycleCandidatesColFirstMatched": "Prima corrispondenza",
  "settings.lifecycleCandidatesColDue": "Scadenza",
  "settings.lifecycleCandidatesHeldSince": "In sospeso dal {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Nessun candidato corrisponde a questi filtri.",
  "settings.lifecycleCandidateExclude": "Escludi questo titolo",
  "settings.lifecycleCandidateStateObserving": "In osservazione",
  "settings.lifecycleCandidateStatePendingAction": "Azione in attesa",
  "settings.lifecycleCandidateStateDue": "Scaduto",
  "settings.lifecycleCandidateStateExecuting": "In esecuzione",
  "settings.lifecycleCandidateStateSucceeded": "Riuscito",
  "settings.lifecycleCandidateStateFailed": "Fallito",
  "settings.lifecycleCandidateStateCanceled": "Annullato",
  "settings.lifecycleCandidateStateExcluded": "Escluso",
  "settings.lifecycleCandidateStateBlocked": "Bloccato",
  "settings.lifecycleCountdownDueNow": "Scade ora",
  "settings.lifecycleCountdownInMinutes": "tra {{count}} min",
  "settings.lifecycleCountdownInHours": "tra {{count}} h",
  "settings.lifecycleCountdownInDays": "tra {{count}} g",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} min di ritardo",
  "settings.lifecycleCountdownOverdueHours": "{{count}} h di ritardo",
  "settings.lifecycleCountdownOverdueDays": "{{count}} g di ritardo",

  // ── Regole del ciclo di vita — esecuzioni e cronologia ──
  "settings.lifecycleRunScope": "Ambito",
  "settings.lifecycleRunScopeAll": "Tutte le regole",
  "settings.lifecycleRunEvaluationNow": "Valuta ora",
  "settings.lifecycleRunEvaluationRunning": "Valutazione in corso…",
  "settings.lifecycleRunActionsNow": "Esegui le azioni ora",
  "settings.lifecycleRunActionsRunning": "Esecuzione delle azioni…",
  "settings.lifecycleRunStarted": "Esecuzione avviata.",
  "settings.lifecycleRunNotStarted": "Non è stato avviato nulla: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Esecuzioni di valutazione",
  "settings.lifecycleEvaluationRunsEmpty":
    "Nessuna esecuzione di valutazione registrata finora.",
  "settings.lifecycleActionRunsTitle": "Esecuzioni di azione",
  "settings.lifecycleActionRunsEmpty":
    "Nessuna esecuzione di azione registrata finora.",
  "settings.lifecycleRunColStarted": "Avviata",
  "settings.lifecycleRunColStatus": "Stato",
  "settings.lifecycleRunColCounts": "Conteggi",
  "settings.lifecycleRunColDuration": "Durata",
  "settings.lifecycleRunCounts":
    "{{evaluated}} valutati · {{matched}} corrispondenti · {{noMatch}} non corrispondenti · {{unknown}} sconosciuti · {{errors}} errori",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "rev. {{revision}}",
  "settings.lifecycleRunStatusRunning": "In corso",
  "settings.lifecycleRunStatusSucceeded": "Riuscita",
  "settings.lifecycleRunStatusFailed": "Fallita",
  "settings.lifecycleRunStatusHeld": "In sospeso",
  "settings.lifecycleRunStatusAlreadySatisfied": "Già soddisfatta",
  "settings.lifecycleRunStatusSkipped": "Saltata",
  "settings.lifecycleActionRunColAttempt": "Tentativo",

  // ── Regole del ciclo di vita — esclusioni ──
  "settings.lifecycleExclusionsTitle": "Esclusioni",
  "settings.lifecycleExclusionsSubtitle":
    "Titoli su cui una regola del ciclo di vita non deve mai agire. Un'esclusione globale vale per ogni regola.",
  "settings.lifecycleExclusionsEmpty": "Nessuna esclusione.",
  "settings.lifecycleExclusionColScope": "Ambito",
  "settings.lifecycleExclusionColReason": "Motivo",
  "settings.lifecycleExclusionColCreated": "Aggiunta",
  "settings.lifecycleExclusionScopeGlobal": "Tutte le regole",
  "settings.lifecycleExclusionRemove": "Rimuovi esclusione",
  "settings.lifecycleExclusionRemoved": "Esclusione di {{title}} rimossa.",
  "settings.lifecycleExclusionRemoving": "Rimuovere l'esclusione di {{title}}?",
  "settings.lifecycleExcludeTitle": "Escludi dalle regole del ciclo di vita",
  "settings.lifecycleExcludeBody":
    "{{title}} sarà escluso a partire dalla prossima valutazione e il suo candidato passerà a escluso.",
  "settings.lifecycleExcludeScope": "Ambito",
  "settings.lifecycleExcludeScopeGlobal": "Tutte le regole",
  "settings.lifecycleExcludeReason": "Motivo",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Perché questo titolo viene escluso (facoltativo)",
  "settings.lifecycleExcludeConfirm": "Escludi",
  "settings.lifecycleExcluded":
    "{{title}} escluso dalle regole del ciclo di vita.",
  "settings.refLifecycleSeasonId": "ID della stagione in fase di decisione.",
  "settings.refLifecycleEpisodeId": "ID dell'episodio in fase di decisione.",
  "settings.refLifecycleStorageRootId": "ID della radice configurata.",
  "move.dialogTitle": "Sposta titoli",
  "move.destinationLibrary": "Libreria di destinazione",
  "move.destinationRoot": "Radice di destinazione",
  "move.destinationRootPlaceholder": "Scegli una radice",
  "move.actionHeading": "Sposta in…",
  "move.actionDescription":
    "Sposta i file di questo titolo in un'altra cartella radice o in un'altra libreria.",
  "move.actionButton": "Sposta in…",
  "move.kindRootHeading": "Sposta in un'altra radice",
  "move.kindLibraryHeading": "Sposta in un'altra libreria",
  "move.noOtherRoots":
    "Questa libreria non ha altre cartelle radice in cui spostare. Aggiungine una alla libreria oppure sposta il titolo in un'altra libreria.",
  "move.back": "Indietro",
  "move.next": "Avanti",
  "move.destinationRootHelp":
    "Cambiare la destinazione apre il flusso di spostamento invece di salvare il titolo.",
  "move.destinationNoSelection": "Nessun titolo selezionato.",
  "move.destinationMixedSourceLibraries":
    "La selezione copre più librerie; sposta una libreria alla volta.",
  "move.destinationCrossLibraryNotice":
    "Questi titoli lasciano la libreria attuale ed entrano a far parte di {{library}}.",
  "move.destinationLibraryInMoveWorkflow":
    "Scegli un'altra libreria nel flusso di spostamento, dopo aver selezionato una radice di destinazione.",
  "move.transferIntoLibrary": "Viene trasferito in {{library}}.",
  "move.sameNameWarning":
    "{{library}} ha già un titolo chiamato «{{title}}». Scryer non unisce mai in base al nome, quindi questo trasferimento lascerà due titoli con quel nome.",
  "move.ambiguousDestinationHelp":
    "Più titoli nella libreria di destinazione condividono l'identità di questo titolo e Scryer non tira a indovinare. Risolvi prima l'identità nella libreria di destinazione, poi sposta di nuovo questo titolo.",
  "move.ambiguousCandidateShared": "Condivide {{identities}}",
  "move.mergeStatement":
    "Viene unito a «{{title}}». I due diventano un solo titolo: l'identità di questo titolo viene assorbita e prevalgono le impostazioni di «{{title}}».",
  "move.mergeSummaryHeading": "Cosa fa questa unione",
  "move.mergeNoDetails": "Questa unione non riporta nient'altro.",
  "move.mergeBlockedHeading":
    "Questa unione non può essere eseguita: questi record non possono essere riportati.",
  "move.mergeCarried":
    "{{files}} file multimediali e {{history}} voci di cronologia vengono con esso.",
  "move.mergeDropped":
    "{{count}} altro/i record del titolo unito non vengono mantenuti e si ritirano con esso.",
  "move.mergeRoleChangesHeading":
    "{{demotions}} file diventano copie aggiuntive",
  "move.mergeRoleChangesHeadingPlain": "Ruoli dei file",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "“{{title}}” ha già un file principale per questi episodi. I file in arrivo vengono mantenuti come copie aggiuntive e nulla di esistente viene sostituito.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "“{{title}}” ha già un file principale. Il file in arrivo viene mantenuto come copia aggiuntiva e nulla di esistente viene sostituito.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Un altro file di questo spostamento è già il principale per questi episodi, quindi questi vengono mantenuti come copie aggiuntive.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Un altro file di questo spostamento è già il principale, quindi questo viene mantenuto come copia aggiuntiva.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Questi file sono elencati qui sotto due episodi che nella destinazione sono uno solo. Lì ciascuno compare una volta sola.",
  "move.mergeRoleUnnamedFile": "file {{id}}",
  "move.catalogOnlyFastPath":
    "Questi titoli non hanno file su disco, quindi è una riassegnazione solo di catalogo: non si sposta nulla e non serve scegliere una modalità.",
  "move.selectDestinationPrompt":
    "Scegli una radice di destinazione per vedere il piano.",
  "move.previewLoading": "Creazione del piano…",
  "move.previewFailed": "Anteprima dello spostamento non riuscita.",
  "move.planChanged":
    "Il piano è cambiato dopo la tua anteprima. Controlla il piano aggiornato prima di confermare.",
  "move.rePreview": "Rigenera l'anteprima",
  "move.summaryTitles": "Titoli",
  "move.summaryFiles": "File",
  "move.summarySize": "Dimensione totale",
  "move.sampledItems": "campione",
  "move.blockedHeading":
    "{{count}} titolo/i non possono ancora essere spostati",
  "move.blockedHelp":
    "Deselezionali per spostare gli altri, oppure attendi la fine del loro lavoro.",
  "move.deselect": "Deseleziona",
  "move.deselectedCount": "{{count}} titolo/i rimossi da questo spostamento.",
  "move.restoreSelection": "Ripristina selezione",
  "move.titleFileSummary": "{{files}} file · {{size}}",
  "move.freeSpaceRequired":
    "Servono {{required}} sulla destinazione; {{available}} liberi.",
  "move.freeSpaceUnknown": "sconosciuto",
  "move.freeSpaceInsufficient":
    "La destinazione non ha spazio libero sufficiente.",
  "move.startRefusedNoSpace":
    "La destinazione non ha spazio libero sufficiente per questo spostamento. Libera spazio o sposta meno titoli, poi riprova.",
  "move.freeSpaceNotProbed":
    "Non è stato possibile misurare il volume di destinazione.",
  "move.freeSpaceRecycleOtherVolume":
    "Il cestino è su un altro volume e richiede {{required}}.",
  "move.typedConfirmationPrompt": "Digita la frase per confermare",
  "move.confirm": "Avvia lo spostamento",
  "move.startFailed": "Impossibile avviare lo spostamento.",
  "move.operationLoading": "Caricamento dell'operazione…",
  "move.operationLoadFailed": "Impossibile caricare l'operazione.",
  "move.operationMissing": "Quell'operazione non esiste più.",
  "move.operationProgress": "Titoli {{titles}} · File {{files}} · {{bytes}}",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} deduplicato rispetto a {{to}}",
  "move.cancelAction": "Annulla operazione",
  "move.cancelRequested":
    "Annullamento richiesto; l'operazione si ferma al titolo successivo.",
  "move.cancelNotPossible": "Questa operazione è già terminata.",
  "move.cancelFailed": "Impossibile richiedere l'annullamento.",
  "move.cancelDraining": "Si ferma al titolo successivo",
  "move.resumeAction": "Riprendi",
  "move.resumeRequested": "Ripresa dall'ultimo punto verificato.",
  "move.resumeNotPossible": "Questa operazione non può essere ripresa.",
  "move.resumeFailed": "Impossibile riprendere l'operazione.",
  "move.class.ROOT_MOVE": "Spostamento nella radice di destinazione",
  "move.class.CROSS_LIBRARY_TRANSFER": "Trasferimento in un'altra libreria",
  "move.class.CATALOG_ONLY": "Solo catalogo (nessun file su disco)",
  "move.class.NO_OP": "Già a destinazione",
  "move.class.NEEDS_RESOLUTION": "Richiede una decisione",
  "move.class.INCOMPATIBLE": "Non può andare lì",
  "move.planKind.MOVE": "Spostamenti",
  "move.planKind.RENAME": "Rinomine",
  "move.planKind.MERGE": "Unioni",
  "move.planKind.DEDUP": "Possibile unione di file identici",
  "move.planKind.CATALOG_CHANGE": "Modifiche al catalogo",
  "move.planKind.ROLE_CHANGE": "Cambi di ruolo",
  "move.planKind.NO_OP": "Nessuna modifica",
  "move.planKind.BLOCKED": "Bloccati",
  "move.planKind.UNMANAGED_CONTENT": "Contenuto non gestito",
  "move.planKind.WARNING": "Avvisi",
  "move.operationState.QUEUED": "In coda",
  "move.operationState.PREPARING": "Preparazione",
  "move.operationState.MOVING": "Spostamento",
  "move.operationState.VERIFYING": "Verifica",
  "move.operationState.RECONCILING": "Riconciliazione",
  "move.operationState.CLEANING_UP": "Pulizia",
  "move.operationState.COMPLETED": "Completato",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Completato con avvisi",
  "move.operationState.CANCELED": "Annullato",
  "move.operationState.FAILED": "Fallito",
  "move.checkpointState.PENDING": "In attesa",
  "move.checkpointState.MOVING": "Spostamento",
  "move.checkpointState.VERIFYING": "Verifica",
  "move.checkpointState.RECONCILING": "Riconciliazione",
  "move.checkpointState.CLEANING_UP": "Pulizia",
  "move.checkpointState.COMPLETED": "Completato",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Completato con avvisi",
  "move.checkpointState.SKIPPED": "Saltato",
  "move.checkpointState.BLOCKED": "Bloccato",
  "move.checkpointState.FAILED": "Fallito",
  "move.operationType.FOLDER_REASSIGNMENT": "Riassegnazione cartella",
  "move.operationType.ROOT_MOVE": "Spostamento radice",
  "move.operationType.ROOT_CHANGE": "Cambio radice",
  "move.operationType.ROOT_CONSOLIDATION": "Consolidamento radici",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "Trasferimento tra librerie",
  "move.toastPreparing": "Preparazione…",
  "move.toastTitlesProgress": "{{current}} / {{total}} titoli",
  "move.toastDoneSubtitle": "Spostamento completato · {{count}} titoli",
  "move.toastWarningsSubtitle": "Completato con avvisi · {{count}} titoli",
  "move.toastWarningsChip": "Alcuni titoli richiedono attenzione in Attività.",
  "move.toastFailedSubtitle": "Spostamento fallito",
  "move.toastCanceledSubtitle": "Spostamento annullato",
  "move.startedHeading": "Lo spostamento è iniziato. Seguilo in Attività.",
  "move.viewInActivity": "Vedi in Attività",
  "rootChange.rowAction": "Cambia radice",
  "rootChange.unavailableWhileUnsaved":
    "Salva o annulla prima le modifiche in sospeso alle radici.",
  "rootChange.dialogTitle": "Cambia radice",
  "rootChange.dialogDescription":
    "Tutto ciò che si trova in {path} viene spostato. Un'operazione sull'intera radice non può lasciare indietro alcun titolo.",
  "rootChange.destinationHeading": "Dove va questa radice",
  "rootChange.destinationNewPath": "Un nuovo percorso",
  "rootChange.destinationNewPathHelp":
    "La radice mantiene la sua identità e le sue assegnazioni di titoli; cambia soltanto il percorso.",
  "rootChange.destinationExistingRoot": "Un'altra radice di questa libreria",
  "rootChange.destinationExistingRootHelp":
    "Questa radice viene unita a quella scelta e la sua configurazione viene ritirata.",
  "rootChange.destinationNoOtherRoots":
    "Questa libreria non ha un'altra radice in cui confluire.",
  "rootChange.destinationPathPlaceholder": "/mnt/nuovo-disco/film",
  "rootChange.planChanged":
    "Il piano è cambiato dopo l'anteprima. Rigenera l'anteprima prima di confermare.",
  "rootChange.previewFailed":
    "Impossibile generare l'anteprima di questo cambio di radice.",
  "rootChange.previewing": "Lettura dell'intera radice.",
  "rootChange.preview": "Anteprima",
  "rootChange.confirm": "Avvia",
  "rootChange.startFailed": "Impossibile avviare questo cambio di radice.",
  "rootChange.startedHeading":
    "Il cambio di radice è iniziato. Seguilo in Attività.",
  "rootChange.viewInActivity": "Vedi in Attività",
  "rootChange.identityKeepsRoot":
    "Questa radice mantiene la sua identità e tutte le sue {titles} assegnazioni di titoli.",
  "rootChange.identityKeepsDefault":
    "Resta la radice predefinita di questa libreria.",
  "rootChange.identityLosesDefault":
    "Non è più la radice predefinita di questa libreria.",
  "rootChange.consolidationStatement":
    "Tutti i {titles} titoli di questa radice si spostano sulla radice che hai scelto.",
  "rootChange.consolidationRetiresConfiguration":
    "La configurazione della radice di origine viene ritirata quando tutto è arrivato e ogni operazione nel cestino è conclusa.",
  "rootChange.defaultTransfers":
    "La radice di destinazione diventa quella predefinita di questa libreria, quindi i nuovi contenuti finiranno lì.",
  "rootChange.defaultStays":
    "La radice predefinita di questa libreria non cambia.",
  "rootChange.accountingHeading": "Ogni titolo su questa radice",
  "rootChange.accountingAssigned": "Assegnati",
  "rootChange.accountingRelocating": "In spostamento",
  "rootChange.accountingCatalogOnly": "Solo catalogo",
  "rootChange.accountingBlocked": "Bloccati",
  "rootChange.accountingDoesNotClose":
    "I conteggi non corrispondono al totale. Non confermare questo piano.",
  "rootChange.blockedTitlesHeading":
    "{count} titoli non possono entrare in questa operazione.",
  "rootChange.blockedTitlesNoExclude":
    "Risolvi prima di avviare. Un'operazione sull'intera radice non può lasciare indietro alcun titolo.",
  "rootChange.groupsHeading": "Cosa fa questo consolidamento",
  "rootChange.group.movingIntoUnusedFolders": "In cartelle libere",
  "rootChange.group.mergingWithDestinationTitles": "Unione",
  "rootChange.group.folderNameCollisions": "Nome cartella occupato",
  "rootChange.group.mediaCollisions": "Nome file multimediale occupato",
  "rootChange.group.dedupEligibleFiles": "Forse identici",
  "rootChange.group.companionCollisions": "Nome file di corredo occupato",
  "rootChange.group.untrackedSourceEntries": "Non tracciati all'origine",
  "rootChange.renamedFoldersHeading": "Cartelle che cambiano nome",
  "rootChange.renamedFoldersSampled":
    "Qui sono elencate solo le prime cartelle.",
  "rootChange.contentHeading": "Cosa c'è su questa radice",
  "rootChange.contentManaged": "Media tracciati",
  "rootChange.contentCompanions": "File di corredo",
  "rootChange.contentUnknown": "Non spiegati",
  "rootChange.contentSampled": "Qui sono elencate solo le prime voci.",
  "rootChange.unknownContentHelp":
    "{bytes} di contenuti che nulla traccia. Non vengono mai spostati né eliminati, e tengono in piedi la vecchia posizione.",
  "rootChange.retirementHeading": "La vecchia posizione dopo",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Vengono rimosse solo le directory vuote: {count} di esse.",
  "rootChange.retirementVerificationFirst":
    "Nulla viene rimosso all'origine prima che la copia di destinazione sia verificata.",
  "rootChange.retirementRetainedHeading":
    "Restano in piedi con il loro contenuto:",
  "rootChange.retirementBlockedHeading":
    "La vecchia posizione resta finché non si risolve questo:",
  "rootChange.retirementPermitted":
    "Nulla impedisce di ritirare la vecchia posizione.",
  "rootChange.verificationStatement":
    "{files} file ({bytes}) vengono verificati per intero a destinazione prima che qualsiasi origine finisca nel cestino.",
  "rootChange.insufficientSpace":
    "La destinazione non ha i {required} necessari.",
  "rootChange.typedConfirmationPrompt": "Digita la frase per confermare",
  "rootChange.reason.root_identity_retained":
    "La radice mantiene la sua identità; cambia soltanto il percorso.",
  "rootChange.reason.catalog_only_root_change":
    "Nessun file tracciato, quindi è una riassegnazione di solo catalogo.",
  "rootChange.reason.title_blocked_for_root_change":
    "Questo titolo non può ancora entrare nel cambio di radice.",
  "rootChange.reason.unknown_root_content":
    "Contenuti sulla radice che nessun titolo spiega.",
  "rootChange.reason.source_retirement_blocked":
    "La vecchia posizione non può ancora essere ritirata.",
  "rootChange.reason.file_outside_title_folder":
    "Un file tracciato che si trova fuori dalla cartella del suo titolo.",
  "rootChange.reason.hardlinked_source":
    "Il file di origine ha altri collegamenti fisici, che non seguono lo spostamento.",
  "rootChange.reason.roots_consolidated":
    "Ogni titolo di questa radice si sposta sulla radice di destinazione.",
  "rootChange.reason.default_root_transferred":
    "La radice di destinazione diventa quella predefinita di questa libreria.",
  "rootChange.reason.moves_into_unused_folder":
    "Si sposta in una cartella che nulla occupa.",
  "rootChange.reason.merges_with_destination_title":
    "Si unisce a un titolo di destinazione con cui condivide un'identità.",
  "rootChange.reason.folder_name_uniqued":
    "Il nome della cartella è occupato a destinazione, quindi questa viene rinominata.",
  "rootChange.reason.catalog_only_consolidation":
    "Nessun file tracciato, quindi è una riassegnazione di solo catalogo.",
  "rootChange.reason.destination_folder_exists":
    "La cartella di destinazione esiste già.",
  "rootChange.retirementBlocker.blocked_titles":
    "Alcuni titoli non possono entrare nell'operazione.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Contenuti all'origine che nulla spiega.",
  "rootChange.refusal.root_change_path_not_absolute":
    "Indica un percorso assoluto.",
  "rootChange.refusal.root_change_paths_overlap":
    "Il nuovo percorso è dentro il vecchio, o viceversa.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Questa radice è un collegamento simbolico. Puntala prima alla directory reale.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Questa radice al momento non è leggibile, quindi il suo contenuto non può essere pianificato.",
  "rootChange.refusal.root_change_destination_not_empty":
    "Il nuovo percorso contiene già dei dati. Scegli una directory vuota o nuova.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "La directory superiore del nuovo percorso non esiste.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Quel percorso è già configurato come radice di un'altra libreria.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Quel percorso si sovrappone al cestino personalizzato: non deve contenere il cestino né trovarsi al suo interno.",
  "rootChange.refusal.root_change_mode_not_supported":
    "Un cambio di radice sposta sempre i file; «i file sono già lì» non è disponibile qui.",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Indica un percorso assoluto.",
  "rootChange.refusal.root_consolidation_same_root":
    "Una radice non può confluire in se stessa.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "Una di queste radici è dentro l'altra.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Questa radice è un collegamento simbolico. Puntala prima alla directory reale.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Questa radice al momento non è leggibile, quindi il suo contenuto non può essere pianificato.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "La radice di destinazione al momento non è leggibile, quindi non si può pianificare rispetto a ciò che contiene già.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "Un consolidamento sposta sempre i file; «i file sono già lì» non è disponibile qui.",
  "indexerSearch.queryPlaceholder": "Cerca una release su tutti gli indexer…",
  "indexerSearch.scope.indexers": "Indexer",
  "indexerSearch.scope.indexersAll": "Tutti ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} selezionati",
  "indexerSearch.scope.indexersAllOption": "Tutti gli indexer",
  "indexerSearch.scope.categories": "Categorie",
  "indexerSearch.advanced": "Avanzate",
  "indexerSearch.advanced.minSize": "Dimensione min.",
  "indexerSearch.advanced.maxSize": "Dimensione max.",
  "indexerSearch.advanced.minSeeders": "Seeder min.",
  "indexerSearch.advanced.maxAge": "Età max.",
  "indexerSearch.advanced.limit": "Limite risultati",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "giorni",
  "indexerSearch.unit.perIndexer": "per indexer",
  "indexerSearch.saveSearch": "Salvate",
  "indexerSearch.saveCurrentSearch": "Salva la ricerca corrente",
  "indexerSearch.savedSearchesEmpty": "Nessuna ricerca salvata.",
  "indexerSearch.health.releases": "{{count}} release",
  "indexerSearch.health.indexers": "{{answered}}/{{total}} indexer",
  "indexerSearch.health.elapsed": "{{seconds}} s",
  "indexerSearch.health.stillSearching":
    "{{count}} di {{total}} ancora in ricerca",
  "indexerSearch.health.failed": "non riuscito",
  "indexerSearch.health.coolingDown": "in pausa",
  "indexerSearch.health.skipped": "saltato",
  "indexerSearch.skipReason.indexerDisabled": "L'indexer è disattivato",
  "indexerSearch.skipReason.temporarilyDisabled": "Disattivato temporaneamente",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Disattivato temporaneamente fino a {{time}}",
  "indexerSearch.skipReason.backedOff": "In pausa dopo errori recenti",
  "indexerSearch.skipReason.backedOffUntil": "In pausa fino a {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Non supporta la ricerca testuale",
  "indexerSearch.health.retryFailed": "Riprova i falliti",
  "indexerSearch.refine.title": "Affina",
  "indexerSearch.refine.reset": "Reimposta",
  "indexerSearch.facet.protocol": "Protocollo",
  "indexerSearch.facet.resolution": "Risoluzione",
  "indexerSearch.facet.source": "Sorgente",
  "indexerSearch.facet.videoCodec": "Codec video",
  "indexerSearch.facet.audioCodec": "Codec audio",
  "indexerSearch.facet.audioChannels": "Canali audio",
  "indexerSearch.facet.audio": "Audio e HDR",
  "indexerSearch.facet.flags": "Contrassegni",
  "indexerSearch.facet.indexer": "Indexer",
  "indexerSearch.facet.size": "Dimensione",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}} mostrate",
  "indexerSearch.sort.label": "Ordina",
  "indexerSearch.column.release": "Release",
  "indexerSearch.column.indexer": "Indexer",
  "indexerSearch.column.size": "Dimensione",
  "indexerSearch.column.age": "Età",
  "indexerSearch.column.peers": "Peer",
  "indexerSearch.row.select": "Seleziona la release",
  "indexerSearch.row.grab": "Acquisisci",
  "indexerSearch.row.download": "Scarica file",
  "indexerSearch.download.unavailable":
    "Questa release è un link magnet e non ha alcun file da scaricare",
  "indexerSearch.row.expand": "Mostra dettagli",
  "indexerSearch.row.collapse": "Nascondi dettagli",
  "indexerSearch.row.grabs": "{{count}} acquisizioni",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Dettagli della release",
  "indexerSearch.detail.publishDate": "Pubblicata",
  "indexerSearch.detail.releaseGroup": "Gruppo di release",
  "indexerSearch.detail.openOnIndexer": "Apri sull'indexer",
  "indexerSearch.detail.notAvailable": "Non riportato",
  "indexerSearch.age.hours": "{{count}} h",
  "indexerSearch.age.days": "{{count}} g",
  "indexerSearch.age.months": "{{count}} mesi",
  "indexerSearch.age.years": "{{count}} a",
  "indexerSearch.footer.selected": "{{count}} selezionate",
  "indexerSearch.footer.grabSelected": "Acquisisci selezionate",
  "indexerSearch.footer.downloadSelected": "Scarica {{count}}",
  "indexerSearch.empty.prompt": "Inserisci una query e cerca sui tuoi indexer.",
  "indexerSearch.empty.searching": "Ricerca sugli indexer…",
  "indexerSearch.empty.noResults": "Nessuna release corrispondente.",
  "grabDialog.title.one": "Preleva release",
  "grabDialog.title.many": "Preleva {{count}} release",
  "grabDialog.summary.mix": "MIX",
  "grabDialog.summary.mixed": "{{count}} release selezionate",
  "grabDialog.assign.label": "Assegna a un titolo",
  "grabDialog.assign.placeholder": "Cerca tra i titoli della libreria…",
  "grabDialog.assign.count": "{{shown}} di {{total}} titoli",
  "grabDialog.assign.loading": "Ricerca dei titoli…",
  "grabDialog.assign.empty": "Nessun titolo della libreria corrisponde.",
  "grabDialog.gap.missing": "{{count}} mancanti",
  "grabDialog.gap.complete": "Completo",
  "grabDialog.gap.wanted": "Desiderato",
  "grabDialog.season": "Stagione",
  "grabDialog.episode": "Episodio",
  "grabDialog.episodic.help":
    "Lascia entrambi i campi vuoti e Scryer leggerà stagione ed episodio dal nome della release.",
  "grabDialog.episodic.incomplete":
    "Inserisci stagione ed episodio insieme, oppure lascia entrambi vuoti.",
  "grabDialog.client": "Client di download",
  "grabDialog.client.placeholder": "Scegli un client di download",
  "grabDialog.client.none": "Nessun client di download è abilitato.",
  "grabDialog.importPath": "Percorso di importazione",
  "grabDialog.importPath.clientDefault": "predefinito del client di download",
  "grabDialog.option.replace":
    "Sostituisci il file esistente con questa release",
  "grabDialog.option.acknowledge":
    "So che questa release è stata rifiutata da {{codes}}",
  "grabDialog.conflict": "{{name}} ha già un download in corso.",
  "grabDialog.status.unlinked": "{{name}} inviata a {{client}}",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "Questa release non è più in una ricerca attiva. Esegui di nuovo la ricerca.",
  "grabDialog.error.additionalScope":
    "{{name}} copre più di un episodio, quindi non può essere accodato come file aggiuntivo. È possibile solo per un film o un singolo episodio.",

  // ── Regole delle richieste ──────────────────────────────────────────
  "settings.requestRules": "Regole delle richieste",
  "settings.noRequestRulesFound": "Nessuna regola delle richieste per ora.",
  "settings.requestRuleLibraries": "Librerie",
  "settings.requestRuleLibrariesAll": "Tutte le librerie",
  "settings.requestRuleLibrariesHelp":
    "Lascia tutte le caselle deselezionate per applicare questa regola alle richieste di ogni libreria.",
  "settings.requestRuleCopy": "Copia regola",
  "settings.requestRuleCreate": "Crea regola",
  "settings.requestRuleUpdate": "Aggiorna regola",
  "settings.requestRuleCreateNew": "Nuova regola delle richieste",
  "settings.requestRuleCreated":
    "Regola delle richieste creata. Resta disattivata finché non la attivi.",
  "settings.requestRuleUpdated": "Regola delle richieste aggiornata.",
  "settings.requestRuleDeleted": "Regola delle richieste {{name}} eliminata.",
  "settings.requestRuleDeleting":
    "Eliminare la regola delle richieste {{name}}? Le decisioni registrate restano.",
  "settings.requestRuleValidationRequired":
    "Una regola delle richieste ha bisogno di un nome e di un matcher.",
  "settings.requestRuleConfirmDiscardTitle":
    "Scartare le modifiche non salvate?",
  "settings.requestRuleConfirmDiscardDescription":
    "Il matcher nell'editor non è stato salvato. Continuando lo sostituisci.",
  "settings.requestPreviewTitle": "Prova questa regola su una richiesta",
  "settings.requestPreviewSubtitle":
    "Esegue un matcher su una richiesta che descrivi tu. Non viene inviato né registrato nulla.",
  "settings.requestPreviewRuleSelect": "Regola",
  "settings.requestPreviewRuleSelectPlaceholder": "Scegli una regola",
  "settings.requestPreviewUser": "Richiedente",
  "settings.requestPreviewUserPlaceholder": "Scegli un account",
  "settings.requestPreviewLibrary": "Libreria",
  "settings.requestPreviewLibraryPlaceholder": "Scegli una libreria",
  "settings.requestPreviewProfile": "Profilo di qualità",
  "settings.requestPreviewProfilePlaceholder": "Scegli un profilo",
  "settings.requestPreviewMonitor": "Monitoraggio",
  "settings.requestPreviewLease": "Conserva per",
  "settings.requestPreviewLeaseDays": "Giorni",
  "settings.requestPreviewMedia": "Media",
  "settings.requestPreviewMediaPlaceholder": "Cerca un titolo",
  "settings.requestPreviewMediaSelected": "Sto usando {{title}}.",
  "settings.requestPreviewRun": "Esegui anteprima",
  "settings.requestPreviewRunning": "In esecuzione…",
  "settings.requestPreviewMetadataPartial": "Metadati incompleti",
  "settings.requestPreviewShowInput": "Mostra l'input visto dal matcher",
  "settings.requestPreviewHideInput": "Nascondi l'input",
  "settings.requestPreviewInputUnavailable":
    "Non è stato possibile rileggere il documento di input.",
  "settings.requestDecisionsTitle": "Decisioni recenti",
  "settings.requestNavRules": "Regole",
  "settings.requestNavTry": "Prova una richiesta",
  "settings.requestNavDecisions": "Decisioni",
  "settings.requestDecisionsOutcomeFilter": "Esito",
  "settings.requestDecisionsOutcomeAll": "Qualsiasi esito",
  "settings.requestDecisionsColTime": "Valutata",
  "settings.requestDecisionsColOutcome": "Esito",
  "settings.requestDecisionsColVotes": "Voti",
  "settings.requestDecisionsColReasons": "Motivi",
  "settings.requestDecisionsEmpty": "Nessuna decisione registrata per ora.",
  "settings.requestDecisionsPolicySaid": "Le regole hanno detto {{outcome}}.",
  "settings.requestDecisionNoVotes": "Nessuna regola ha votato.",
  "settings.requestDecisionHeld": "trattenuta",
  "search.keepFor": "Conserva per",
  "search.keepForForever": "Per sempre",
  "search.keepForDays": "{{count}} giorni",
  "search.keepForCustom": "Un numero di giorni…",
  "search.keepForCustomLabel": "Giorni di conservazione",
  "search.keepForHelp":
    "Per quanto tempo Scryer conserva questo media per te. Allo scadere una regola del ciclo di vita può rimuoverlo; «per sempre» non scade mai.",
  // Title tags: the administrator-defined registry in Settings, the per-title
  // picker, the bulk pickers, and the catalog filter.
  "settings.titleTags": "Tag",
  "settings.titleTagsExisting": "Tag definiti",
  "settings.titleTagsHelp":
    "Solo i tag definiti qui possono essere applicati a un titolo. Rinominarne uno riscrive ogni titolo e ogni profilo di ritardo che lo porta; eliminarlo lo rimuove da ogni titolo.",
  "settings.titleTagsNone": "Non è ancora stato definito alcun tag.",
  "settings.titleTagsLoadError": "Impossibile caricare i tag.",
  "settings.titleTagLabelLabel": "Etichetta",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Memorizzata in minuscolo e senza spazi superflui. Massimo 64 caratteri.",
  "settings.titleTagDescriptionLabel": "Descrizione",
  "settings.titleTagDescriptionPlaceholder":
    "A cosa serve questo tag (facoltativo)",
  "settings.titleTagTitleCount": "Titoli",
  "settings.titleTagCreate": "Definisci tag",
  "settings.titleTagCreateNew": "Definisci un nuovo tag",
  "settings.titleTagEdit": "Modifica tag",
  "settings.titleTagSaved": "Tag salvato.",
  "settings.titleTagSaveError": "Non è stato possibile salvare il tag.",
  "settings.titleTagDeleteError": "Non è stato possibile eliminare il tag.",
  "settings.titleTagDeleted": "{{label}} rimosso da {{count}} titoli.",
  "settings.titleTagDeleteConfirmTitle": "Elimina tag",
  "settings.titleTagDeleteConfirm":
    "{{label}} è su {{count}} titoli. Eliminandolo viene rimosso da tutti e da ogni profilo di ritardo che lo filtra. Le regole che lo nominano smettono di corrispondere.",
  "settings.titleTagLabelRequired": "Inserisci un'etichetta per il tag.",
  "settings.titleTagLabelReserved":
    "Un'etichetta non può iniziare con scryer:, prefisso riservato alle impostazioni che scrive Scryer stesso.",
  "settings.titleTagLabelTooLong":
    "Un'etichetta può contenere al massimo 64 caratteri.",
  "settings.titleTagLabelInvalid":
    "Un'etichetta non può contenere caratteri di controllo.",
  "settings.titleTagRenameSummary":
    "Rinominato in {{label}}. Riscritti {{titles}} titoli, {{seriesMovies}} film della serie e {{delayProfiles}} profili di ritardo.",
  "settings.titleTagRenameWarning":
    "Le sorgenti delle regole non vengono mai riscritte, quindi {{count}} riferimenti nelle regole nominano ancora la vecchia etichetta {{label}} e smetteranno di corrispondere: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} set di regole del ciclo di vita",
  "settings.titleTagReferenceReleaseRuleSets":
    "{{count}} set di regole di release",
  "settings.titleTagReferenceManagedTagFilters": "{{count}} filtri tag gestiti",
  "settings.titleTagReferenceRequestRuleSets":
    "{{count}} set di regole di richiesta",
  "title.tagsLabel": "Tag",
  "title.tagsNone": "Nessun tag",
  "title.tagsAdd": "Aggiungi un tag…",
  "title.tagsRemove": "Rimuovi {{label}}",
  "title.tagsEmptyRegistry":
    "No tags are defined yet. An administrator defines them in Settings > Tags.",
  "title.bulkAddTags": "Aggiungi tag",
  "title.bulkRemoveTags": "Rimuovi tag",
  "title.catalogFilters.themes": "Temi",
  "title.catalogFilters.selectThemes": "Seleziona temi...",
  "title.catalogFilters.userTags": "Tag",
  "title.catalogFilters.selectUserTags": "Seleziona tag...",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "Film della serie",
  "settings.lifecycleActionAddTags": "Aggiungi tag",
  "settings.lifecycleActionRemoveTags": "Rimuovi tag",
  "settings.lifecycleTemplateTaggedForRemovalTitle":
    "Contrassegnato per la rimozione",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Caution: this template deletes the title and its files. It matches anything carrying the "remove" tag, after a week\'s grace, so tagging a title by hand is the whole trigger and untagging it inside the week calls the deletion off. Define "remove" in Settings > Tags first.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Contrassegna per revisione",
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
    "Dedotto dal nome della traccia perché la traccia non ha un campo lingua.",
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
  "nav.lists": "Liste",
  "lists.commandDescription":
    "Segui liste e classifiche pubbliche e aggiungi automaticamente i loro titoli.",
  "lists.tab.public": "Liste pubbliche",
  "lists.tab.exclusions": "Esclusioni",
  "lists.exclusions.commandDescription":
    "Titoli che nessuna lista può aggiungere.",
  "lists.action.retry": "Riprova",
  "lists.action.syncAll": "Sincronizza tutto",
  "lists.action.syncNow": "Sincronizza ora",
  "lists.action.unfollow": "Smetti di seguire",
  "lists.url.label": "Segui una lista tramite URL",
  "lists.url.placeholder": "Incolla l'URL di una lista o classifica",
  "lists.url.submit": "Verifica lista",
  "lists.url.help":
    "Incolla l'indirizzo di una lista di un provider supportato.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Scryer non può seguire questo indirizzo. Consulta il catalogo dei provider qui sotto per le liste supportate.",
  "lists.followed.heading": "Liste seguite",
  "lists.followed.empty": "Nessuna lista pubblica seguita per ora.",
  "lists.followed.emptyManager":
    "Ancora nessuna lista pubblica. Incolla un URL qui sopra o scegline una dal catalogo qui sotto.",
  "lists.table.list": "Lista",
  "lists.table.coverage": "Copertura",
  "lists.table.mode": "Modalità",
  "lists.table.lastSync": "Ultima sincronizzazione",
  "lists.table.neverSynced": "Non ancora sincronizzata",
  "lists.catalog.heading": "Sfoglia le liste",
  "lists.catalog.providers": "Provider di liste",
  "lists.catalog.empty": "Nessun provider di liste installato.",
  "lists.catalog.follow": "Segui",
  "lists.catalog.every": "Si sincronizza ogni {{interval}}",
  "lists.catalog.auth.memberAccount": "Account membro",
  "lists.catalog.auth.serverKey": "Chiave API del server",
  "lists.interval.minutes": "{{count}} min",
  "lists.interval.hours": "{{count}} h",
  "lists.interval.days": "{{count}} g",
  "lists.kind.movie": "Film",
  "lists.kind.series": "Serie",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Aggiungi",
  "lists.mode.hold": "Metti in attesa di approvazione",
  "lists.mode.request": "Richiedi",
  "lists.mode.discover": "Mostra solo in Scopri",
  "lists.modeHelp.add":
    "Aggiunge i nuovi titoli con il monitoraggio scelto per ogni tipo. I titoli monitorati vengono cercati, gli altri no.",
  "lists.modeHelp.hold":
    "Crea una richiesta in sospeso per ogni nuovo titolo, da far approvare a qualcuno.",
  "lists.modeHelp.request": "Richiede i nuovi titoli per un membro.",
  "lists.modeHelp.discover":
    "Registra i titoli della lista senza aggiungere nulla.",
  "lists.mode.discoverUnavailable":
    "Disponibile quando le liste compariranno in Scopri.",
  "lists.onLeave.keep": "Mantieni il titolo",
  "lists.onLeave.log": "Registralo",
  "lists.onLeave.unmonitor": "Smetti di monitorare il titolo",
  "lists.onLeave.tag": "Aggiungi un tag al titolo",
  "lists.syncState.ok": "Sincronizzata",
  "lists.syncState.new": "Non ancora sincronizzata",
  "lists.syncState.fail": "Sincronizzazione non riuscita",
  "lists.syncState.off": "In pausa",
  "lists.membershipState.inLibrary": "In libreria",
  "lists.membershipState.added": "Aggiunto",
  "lists.membershipState.requested": "Richiesto",
  "lists.membershipState.held": "In attesa di approvazione",
  "lists.membershipState.rejected": "Rifiutato",
  "lists.membershipState.filtered": "Filtrato",
  "lists.membershipState.excluded": "Escluso",
  "lists.membershipState.unresolved": "Nessuna corrispondenza",
  "lists.membershipState.blockedPermission": "Non consentito",
  "lists.membershipState.discover": "Solo Scopri",
  "lists.membershipState.pending": "In attesa",
  "lists.runOutcome.succeeded": "Riuscita",
  "lists.runOutcome.failed": "Non riuscita",
  "lists.runOutcome.skipped": "Saltata",
  "lists.counts.inLibrary": "In libreria",
  "lists.counts.added": "Aggiunti",
  "lists.counts.requested": "Richiesti",
  "lists.counts.held": "In attesa",
  "lists.counts.filtered": "Filtrati",
  "lists.counts.excluded": "Esclusi",
  "lists.counts.unresolved": "Nessuna corrispondenza",
  "lists.counts.empty": "Ancora nulla di sincronizzato",
  "lists.follow.title": "Segui lista",
  "lists.follow.editTitle": "Modifica lista",
  "lists.follow.submit": "Segui lista",
  "lists.follow.sourceHeading": "Dettagli della lista",
  "lists.follow.order": "Ordine della lista",
  "lists.follow.orderHint":
    "I titoli vengono letti dalla lista in questo ordine.",
  "lists.follow.orderUnset": "Ordine predefinito",
  "lists.follow.order.rank": "Classifica propria della lista",
  "lists.follow.order.added": "Data di aggiunta",
  "lists.follow.order.released": "Data di uscita",
  "lists.follow.name": "Nome",
  "lists.follow.kinds": "Includi",
  "lists.follow.modeHeading": "Quando compare un nuovo titolo",
  "lists.follow.routesHeading": "Dove vanno i titoli",
  "lists.follow.filtersHeading": "Filtri",
  "lists.follow.syncHeading": "Sincronizzazione",
  "lists.follow.maxPerSync": "Massimo di titoli per sincronizzazione",
  "lists.follow.maxPerSyncPlaceholder": "Nessun limite",
  "lists.follow.onLeave": "Quando un titolo esce dalla lista",
  "lists.follow.problem.name": "Dai un nome alla lista.",
  "lists.follow.problem.kinds": "Includi almeno un tipo di titolo.",
  "lists.follow.problem.mode": "Scegli cosa succede ai nuovi titoli.",
  "lists.follow.problem.route": "Scegli una libreria per ogni tipo incluso.",
  "lists.follow.problem.maxPerSync": "Il limite deve essere almeno 1.",
  "lists.follow.problem.params": "Compila i dettagli obbligatori della lista.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary":
    "Non gestisci nessuna libreria per questo tipo di titolo.",
  "lists.filter.rating": "Valutazione minima",
  "lists.filter.ratingScale": "Fonte della valutazione",
  "lists.filter.ratingPlaceholder": "Qualsiasi",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Anno di uscita",
  "lists.filter.yearFrom": "Da",
  "lists.filter.yearTo": "A",
  "lists.filter.excludeGenres": "Salta generi",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "Lingue originali",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Solo titoli usciti",
  "lists.filter.releasedOnlyHelp":
    "Salta i titoli non ancora usciti. Vengono ricontrollati a ogni sincronizzazione.",
  "lists.preview.heading": "Anteprima",
  "lists.preview.nextSyncHeading": "La prossima sincronizzazione aggiungerebbe",
  "lists.preview.run": "Anteprima",
  "lists.preview.failed": "Impossibile generare l'anteprima di questa lista.",
  "lists.preview.total": "In lista",
  "lists.preview.inLibrary": "In libreria",
  "lists.preview.wouldAdd": "Da aggiungere",
  "lists.preview.filtered": "Filtrati",
  "lists.preview.excluded": "Esclusi",
  "lists.preview.unresolved": "Senza corrispondenza",
  "lists.preview.unresolvedHelp":
    "{{count}} titoli non hanno ancora una corrispondenza. Vengono ritentati a ogni sincronizzazione.",
  "lists.preview.wouldAddHeading":
    "Titoli che la prossima sincronizzazione aggiungerebbe",
  "lists.preview.nothingToAdd": "Nulla di nuovo da aggiungere al momento.",
  "lists.detail.coverage": "Copertura",
  "lists.detail.settings": "Impostazioni",
  "lists.detail.interval": "Pianificazione",
  "lists.detail.nextSync": "Prossima sincronizzazione",
  "lists.detail.noCap": "Nessun limite",
  "lists.detail.openAtProvider": "Apri presso il provider",
  "lists.detail.pausedUntil":
    "Il provider ha chiesto a Scryer di rallentare. La sincronizzazione riprende dopo {{time}}.",
  "lists.detail.titles": "Titoli ({{count}})",
  "lists.detail.title": "Titolo",
  "lists.detail.state": "Stato",
  "lists.detail.noTitles": "Nessun titolo registrato per ora.",
  "lists.detail.sourceRank": "Posizione originale",
  "lists.detail.pageRange": "Voci {{from}}–{{to}} di {{total}}",
  "lists.detail.previousPage": "Precedente",
  "lists.detail.nextPage": "Successiva",
  "lists.detail.history": "Cronologia sincronizzazioni",
  "lists.detail.noRuns": "Nessuna sincronizzazione per ora.",
  "lists.detail.runCounts":
    "{{total}} in lista · {{added}} aggiunti · {{held}} in attesa",
  "lists.unfollow.title": "Smettere di seguire {{name}}?",
  "lists.unfollow.description":
    "Scryer smette di sincronizzare questa lista. I titoli restano nella tua libreria e le richieste in sospeso restano in Richieste.",
  "lists.status.followed": "Ora segui {{name}}.",
  "lists.status.updated": "{{name}} salvata.",
  "lists.status.unfollowed": "Non segui più {{name}}.",
  "lists.status.syncQueued": "Sincronizzazione di {{name}}.",
  "lists.status.syncAllQueued": "Sincronizzazione di tutte le liste.",
  "lists.exclusions.addHeading": "Escludi un titolo",
  "lists.exclusions.titleLabel": "Titolo",
  "lists.exclusions.yearLabel": "Anno",
  "lists.exclusions.kindLabel": "Tipo",
  "lists.exclusions.idsLabel": "ID esterni",
  "lists.exclusions.idsHelp": "Separati da virgole, nel formato fonte:id.",
  "lists.exclusions.scopeLabel": "Si applica a",
  "lists.exclusions.scopeAll": "Tutte le liste",
  "lists.exclusions.scopeList": "Solo {{name}}",
  "lists.exclusions.add": "Escludi",
  "lists.exclusions.added": "{{name}} è escluso dalle liste.",
  "lists.exclusions.removed": "Le liste possono di nuovo aggiungere {{name}}.",
  "lists.exclusions.empty": "Nessun titolo escluso.",
  "lists.exclusions.created": "Aggiunto",
  "lists.exclusions.remove": "Rimuovi l'esclusione di {{name}}",
  "lists.exclusions.removeTitle": "Rimuovere l'esclusione di {{name}}?",
  "lists.exclusions.removeDescription":
    "Le liste potranno aggiungere di nuovo questo titolo alla prossima sincronizzazione.",
  "lists.exclusions.deleteCheckbox": "Escludi anche dalle liste",
  "lists.exclusions.deleteNoIds":
    "{{name}} è stato rimosso, ma non ha ID esterni per escluderlo dalle liste.",
  "lists.exclusions.deleteFailed":
    "{{name}} è stato rimosso, ma l'esclusione dalle liste non è riuscita. Aggiungi l'esclusione dalla pagina Liste.",
  "lists.policy.heading": "Criterio liste dei membri",
  "lists.policy.help":
    "Controlla come le liste personali dei membri diventano richieste.",
  "lists.policy.empty": "Nessun membro da mostrare.",
  "lists.policy.member": "Membro",
  "lists.policy.requests30d": "Richieste da liste (30 giorni)",
  "lists.policy.policy": "Criterio",
  "lists.policy.policyFor": "Criterio liste per {{name}}",
  "lists.policy.value.auto": "Approvazione automatica",
  "lists.policy.value.approval": "Richiede approvazione",
  "lists.policy.value.none": "Liste non consentite",
  "settings.refLifecycleFactsListsAddedByList":
    "Se è stata una lista, e non una persona, ad aggiungere l'elemento alla libreria",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Se una lista attiva, pubblica o personale, contiene ancora l'elemento",
  "settings.refLifecycleFactsListsNames":
    "Nomi delle liste pubbliche attive che contengono ancora l'elemento",
  "settings.refLifecycleFactsListsLeftAll":
    "Se ogni lista che ha mai contenuto l'elemento lo ha rimosso",
  "settings.refLifecycleFactsListsLeftAt":
    "Quando l'ultima lista ha rimosso l'elemento",
  "settings.refLifecycleFactsListsLastListName":
    "La lista pubblica da cui l'elemento è uscito più di recente",
  "settings.refLifecycleFactsListsAddedByListValue":
    "Vero quando una sincronizzazione di lista ha creato il titolo; sconosciuto con motivo list_store_unreadable se l'archivio delle liste non era leggibile",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "Vero finché almeno una lista attiva contiene l'elemento",
  "settings.refLifecycleFactsListsNamesValue":
    "Solo nomi di liste pubbliche, ordinati; la lista personale di un membro non viene mai nominata",
  "settings.refLifecycleFactsListsLeftAllValue":
    "Vero quando ogni lista che conteneva l'elemento lo ha rimosso; falso finché una lo contiene o se non è mai stato in una lista",
  "settings.refLifecycleFactsListsLeftAtValue":
    "Timestamp RFC3339; assente con motivo not_left_every_list finché una lista contiene l'elemento",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Nome di quella lista pubblica; assente con motivo no_public_list_left se l'elemento non è mai uscito da una lista pubblica",
  "settings.refLifecycleWatcherUserId": "ID dell'utente Scryer.",
  "settings.refLifecycleWatchProgressUserId": "ID dell'utente Scryer.",
  "lists.providerSettings.heading": "Impostazioni del provider",
  "lists.providerSettings.copy":
    "Condivise da tutte le liste di questo provider su questo server.",
  "lists.providerSettings.required": "Obbligatorio",
  "lists.providerSettings.secretStored": "Salvato",
  "lists.providerSettings.secretEmpty": "Non impostato",
  "lists.providerSettings.secretPlaceholder":
    "Lascia vuoto per mantenere il valore salvato",
  "lists.providerSettings.clearSecret": "Cancella",
  "lists.providerSettings.keepSecret": "Mantieni",
  "lists.providerSettings.save": "Salva impostazioni",
  "lists.providerSettings.saved": "Impostazioni del provider salvate.",
  "title.listProvenance.added": "Aggiunto dalla lista {{name}}",
  "title.listProvenance.left": "Uscito dalla lista {{name}}",
  "lists.tab.personal": "Personali",
  "lists.accounts.heading": "I tuoi account",
  "lists.accounts.copy":
    "Collega un account per seguire le tue liste private e di titoli da guardare. Solo tu puoi vedere i tuoi account e le liste personali.",
  "lists.accounts.connect": "Collega",
  "lists.accounts.connected": "Collegato",
  "lists.accounts.reconnect": "Ricollega",
  "lists.accounts.waiting":
    "Completa l’autorizzazione nella finestra del provider. L’approvazione viene verificata automaticamente.",
  "lists.accounts.linkFailed":
    "Il collegamento non è riuscito. Ricomincia per ricollegare l’account.",
  "lists.accounts.pollRetrying":
    "Impossibile verificare l’autorizzazione al momento. Nuovi tentativi fino alla scadenza della sessione.",
  "lists.accounts.originNotAllowed":
    "Non è possibile collegare account da questo indirizzo. Se Scryer è raggiunto tramite una porta di container pubblicata, un reverse proxy o un nome host, chiedi a un amministratore di impostare l’URL pubblico di Scryer; altrimenti apri Scryer su localhost o sull’indirizzo su cui è in ascolto.",
  "lists.accounts.linkExpired":
    "Questa sessione è scaduta. Avvia un nuovo collegamento da Liste.",
  "lists.accounts.popupBlocked":
    "Consenti i popup per approvare questo account, poi collegalo di nuovo.",
  "lists.accounts.finishing": "Completamento del collegamento…",
  "lists.accounts.linked": "Account collegato.",
  "lists.accounts.returnToLists": "Torna alle tue liste personali",
  "lists.accounts.unlink": "Scollega account",
  "lists.accounts.confirmUnlink": "Conferma scollegamento",
  "lists.accounts.unlinkHelp":
    "Lo scollegamento rimuove gli abbonamenti che usano questo account. I file della libreria vengono conservati.",
  "lists.accounts.unlinked": "Account scollegato.",
  "lists.providerApps.heading": "OAuth personalizzato",
  "lists.providerApps.copy":
    "Le app del progetto funzionano senza registrazione. Puoi registrare la tua app Trakt, AniList o MyAnimeList per collegare direttamente questa istanza.",
  "lists.providerApps.simklDefault": "Simkl usa l’app del progetto.",
  "lists.providerApps.useOwn": "Usa la tua app del provider",
  "lists.providerApps.clientId": "ID client",
  "lists.providerApps.clientSecret": "Segreto client",
  "lists.providerApps.traktSecretHint":
    "Facoltativo per Trakt. Trakt fa accedere i membri con PKCE; solo le vecchie app Trakt richiedono un segreto.",
  "lists.providerApps.redirectUri": "URI di reindirizzamento",
  "lists.providerApps.redirectHelp":
    "Registra l’URL /lists/oauth/callback di questa istanza presso il provider. Lascia il segreto vuoto per mantenere il valore salvato.",
  "episodeAssign.action": "Riassegna",
  "episodeAssign.dialogTitle": "Assegna a episodio",
  "episodeAssign.dialogDescription":
    "Scegli l’episodio a cui appartiene {{name}}. Scryer rinomina il file per quell’episodio e lo sposta al suo posto.",
  "episodeAssign.pendingDescription":
    "Scryer non è riuscito a capire quale episodio sia {{name}}. Scegli l’episodio e Scryer lo importerà lì.",
  "episodeAssign.unnamed": "questo file",
  "episodeAssign.targetLabel": "Episodio",
  "episodeAssign.loadingEpisodes": "Caricamento episodi…",
  "episodeAssign.loadFailed": "Impossibile caricare gli episodi.",
  "episodeAssign.unchanged": "Il file è già assegnato a questo episodio.",
  "episodeAssign.apply": "Assegna e rinomina",
  "episodeAssign.originalReleaseName": "Nome originale della release",
  "episodeAssign.applying": "Assegnazione…",
  "episodeAssign.replaceTitle": "Questo episodio ha già un file",
  "episodeAssign.replaceDescription":
    "Assegnando questo file diventa il file principale dell’episodio. Il file attuale resta sul disco come file aggiuntivo.",
  "episodeAssign.replaceApply": "Sostituisci e assegna",
  "episodeAssign.success": "File assegnato e rinominato.",
  "episodeAssign.failed": "Impossibile assegnare il file.",
  "episodeAssign.seasonGroup": "Stagione {{season}}",
  "episodeAssign.filterPlaceholder": "Filtra episodi…",
  "episodeAssign.filterLabel": "Filtra episodi",
  "episodeAssign.listLabel": "Episodi",
  "episodeAssign.noMatches": "Nessun episodio corrispondente.",
  "episodeAssign.selectPlaceholder": "Seleziona un episodio…",
  "episodeAssign.refusal.noEpisodes": "Scegli almeno un episodio.",
  "episodeAssign.refusal.outsideTitle":
    "Quell’episodio appartiene a un altro titolo.",
  "episodeAssign.refusal.primaryConflict":
    "Questo episodio ha già un file principale.",
  "episodeAssign.refusal.notEpisodic":
    "Solo i file di serie e anime possono essere assegnati a episodi.",
  "episodeAssign.refusal.unsupportedFile":
    "Questo file non può essere spostato tra episodi. I file dei film della serie e le immagini disco restano al loro posto.",
  "episodeAssign.refusal.destinationOccupied":
    "Un altro file ha già il nome generato da questo episodio. Spostalo o rimuovilo, poi riprova.",
  "episodeAssign.refusal.renameRefused":
    "Scryer non è riuscito a nominare il file per questo episodio. Controlla la cartella della libreria e il modello di denominazione del titolo.",
  "episodeAssign.refusal.renameFailed":
    "Lo spostamento del file al nuovo nome non è riuscito. Il file e i suoi episodi sono rimasti invariati.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Numerazione degli episodi ambigua",
  "settings.lifecycleExecutionReason.playbackHold":
    "In attesa: questo titolo è in riproduzione su un server multimediale.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "In attesa: non è stato possibile chiedere a un server multimediale se è in corso una riproduzione.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "In attesa: il server multimediale mostra una riproduzione più recente della cronologia salvata.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "In attesa: la cronologia del server multimediale mostra una riproduzione da un account che la cronologia di visione non conta.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "In attesa: il server multimediale non ha potuto confermare la cronologia di visione prima di agire.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "In attesa: un server multimediale collegato non ha un elemento corrispondente, quindi non è stato possibile confermare la cronologia di visione prima di agire.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Se qualcuno con un account su un media server collegato lo ha riprodotto, collegato a Scryer o no; non nomina nessuno",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Quando qualcuno con un account su un media server collegato lo ha riprodotto l'ultima volta",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True quando un qualsiasi account su un media server abilitato lo ha riprodotto, che l'account sia collegato o meno a un utente Scryer; per stagioni e serie conta qualsiasi episodio trasmesso. Sconosciuto con il motivo audience_not_read finché una sincronizzazione nelle ultime 48 ore non ha letto ogni account su ogni connessione abilitata, e con i soliti motivi ogni volta che i dati di visione sono sconosciuti.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Timestamp RFC3339 della riproduzione più recente da parte di qualsiasi account; assente con il motivo never_watched quando nessuno lo ha riprodotto, e sconosciuto con il motivo play_time_missing (episode_play_time_missing per stagioni e serie) quando una riproduzione non ha un orario registrato, o audience_not_read quando non tutti gli account sono stati letti",
  "settings.lifecyclePreviewFacts": "Dati letti dalla regola",
  "uiText.mON": "Monitor.",
  "setup.sourceImportProgress": "Importazione delle sorgenti",
  "setup.sourceImportInvalidRequest":
    "Una sorgente selezionata non è disponibile. Aggiorna il rilevamento delle sorgenti e selezionala di nuovo.",
  "setup.sourceImportSelectionChanged":
    "Le sorgenti inviate non possono essere modificate. Riprova le sorgenti non riuscite dal Riepilogo.",
  "setup.sourceImportNotOwned":
    "Questa importazione di sorgenti non è disponibile per il tuo account.",
  "setup.sourceImportQueueFull":
    "La capacità di importazione delle sorgenti è esaurita. Riprova al termine di un’altra importazione.",
  "setup.sourceImportActive":
    "Questa importazione di sorgenti è ancora in corso.",
  "setup.sourceImportNotRetryable":
    "Solo le sorgenti non riuscite o interrotte possono essere riprovate o saltate.",
  "setup.sourceImportUnresolved":
    "Riprova o salta esplicitamente le sorgenti in sospeso prima di completare la configurazione.",
  "setup.sourceImportCredentialRequired":
    "Inserisci la credenziale della sorgente prima di continuare.",
  "setup.sourceImportConfigConflict":
    "La configurazione riservata è cambiata. Controlla la sorgente prima di riprovare.",
  "setup.sourceImportSourceNotReady":
    "Attendi il completamento del rilevamento delle sorgenti prima di continuare.",
  "setup.sourceImportResume": "Riconnetti all’avanzamento",
  "setup.sourceImportLoading": "Caricamento dell’avanzamento dell’importazione",
  "setup.sourceImportCredential": "Credenziale corretta per {{name}}",
  "setup.sourceImportRetry": "Riprova le sorgenti non riuscite",
  "setup.sourceImportSkip": "Salta questa sorgente",
  "setup.sourceImportItemFailed":
    "Controlla la connessione e le credenziali, poi riprova o salta.",
  "setup.sourceImportState.queued": "In coda",
  "setup.sourceImportState.installing": "Installazione del provider",
  "setup.sourceImportState.checking": "Verifica della connessione",
  "setup.sourceImportState.saving": "Salvataggio della configurazione",
  "setup.sourceImportState.succeeded": "Importata",
  "setup.sourceImportState.failed": "Non riuscita",
  "setup.sourceImportState.interrupted": "Interrotta",
  "setup.sourceImportState.skipped": "Saltata",
  "qualityProfile.decisionOrder": "Ordine di decisione",
  "qualityProfile.decisionOrderInfo":
    "Quando due release soddisfano questo profilo, Scryer esamina questi passaggi dall'alto. Decide il primo passaggio che le distingue. Il punteggio decide sempre per ultimo.",
  "qualityProfile.decisionGateQualityTier": "Livello di qualità",
  "qualityProfile.decisionGateQualityTierDescription":
    "Vince la release nel livello posto più in alto nella preferenza di qualità di questo profilo.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "A parità di livello e gruppo di release, vince un PROPER o REPACK più recente.",
  "qualityProfile.decisionGatePreferredLanguage": "Lingua preferita",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "Vince la release il cui audio è più in alto nelle lingue audio preferite della libreria.",
  "qualityProfile.decisionGateOptionalLanguages": "Lingue facoltative",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "Vince la release che contiene più lingue audio facoltative della libreria.",
  "qualityProfile.decisionGateUnknown": "Passaggio sconosciuto ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Questa versione dell'app web non riconosce questo passaggio. Resta al suo posto.",
  "qualityProfile.decisionGateScore": "Punteggio",
  "qualityProfile.decisionGateScoreDescription":
    "Vince il punteggio più alto. Il punteggio è sempre l'ultimo passaggio.",
  "qualityProfile.decisionScoreLocked": "Sempre per ultimo",
  "qualityProfile.decisionStepRemove":
    "Rimuovi {{value}} dall'ordine di decisione",
  "qualityProfile.decisionStepAdd":
    "Aggiungi {{value}} all'ordine di decisione",
  "qualityProfile.decisionAvailableSteps": "Passaggi non usati",
  "qualityProfile.decisionAllStepsInUse": "Tutti i passaggi sono in uso.",
  "qualityProfile.decisionWarningTierAbsent":
    "Senza il passaggio livello di qualità, una release di livello inferiore può sostituire un file di livello superiore e il livello di cutoff non si applica. Solo il punteggio di cutoff ferma la ricerca di upgrade; senza di esso, il profilo è soddisfatto appena ha un file.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Un passaggio di lingua viene prima del livello di qualità, quindi una release di livello inferiore in una lingua preferita può sostituire un file di livello superiore.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Senza il passaggio PROPER/REPACK, le release PROPER e REPACK non ricevono preferenza automatica. Le regole di punteggio possono comunque premiarle.",
  "qualityProfile.decisionNoteLanguageGates":
    "I passaggi di lingua hanno effetto solo se la libreria ha lingue audio preferite o facoltative impostate.",
  "qualityProfile.cutoffTierNotApplicable":
    "Non applicabile senza il passaggio livello di qualità nell'ordine di decisione.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Ogni passaggio può comparire una sola volta nell'ordine di decisione di un profilo di qualità.",
  "qualityProfile.qualityPreferenceHelp":
    "Preferenza più alta per prima. Le release vengono confrontate secondo questo ordine nel passaggio livello di qualità dell'ordine di decisione. I nuovi livelli vengono aggiunti con la preferenza più bassa.",
  "qualityProfile.decidedBy": "Deciso da: {{step}}",
  "qualityProfile.cutoffScore": "Punteggio di cutoff",
  "qualityProfile.cutoffScoreInfo":
    "Quando il file su disco raggiunge questo punteggio, il profilo smette di cercare upgrade. Lascia vuoto per nessun punteggio di cutoff.",
  "qualityProfile.cutoffScorePlaceholder": "Nessun punteggio di cutoff",
  "qualityProfile.decisionStepDrag": "Trascina per riordinare {{value}}",
  "qualityProfile.decisionStepMoveUp": "Sposta {{value}} in alto",
  "qualityProfile.decisionStepMoveDown": "Sposta {{value}} in basso",
  "settings.proxyReachThrough": "Raggiungi tramite",
  "settings.proxyReachThroughHelp":
    "Scryer invia le sue richieste a questo risolutore tramite il proxy di trasporto o il tunnel scelto. Diretto raggiunge il risolutore dalla rete di Scryer.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "Un risolutore di challenge non può essere raggiunto tramite un altro risolutore di challenge.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "Un risolutore di challenge non può essere raggiunto tramite se stesso.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "Il proxy o tunnel per raggiungere il risolutore non è stato trovato.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "Il proxy o tunnel per raggiungere il risolutore è disattivato.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Solo un risolutore di challenge può essere raggiunto tramite un altro proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Uno o più risolutori di challenge vengono raggiunti tramite questo proxy. Modificali prima.",
  "tours.onboarding.welcome.title": "Benvenuto in Scryer",
  "tours.onboarding.welcome.body":
    "Scryer trova, scarica e organizza i tuoi film, serie e anime. Ecco un breve giro; puoi saltarlo in qualsiasi momento.",
  "tours.onboarding.search.title": "Cerca qualsiasi cosa",
  "tours.onboarding.search.body":
    "Trova un titolo, un'impostazione o un'azione da qualsiasi punto. Premi ⌘K o Ctrl+K per aprire la ricerca dalla tastiera.",
  "tours.onboarding.libraries.title": "Le tue librerie",
  "tours.onboarding.libraries.body":
    "Film, serie e anime hanno ciascuno una libreria: cosa hai, cosa manca e cosa sta arrivando.",
  "tours.onboarding.discover.title": "Scopri e richiedi",
  "tours.onboarding.discover.body":
    "Sfoglia suggerimenti basati sulle tue librerie, richiedi un titolo e segui ogni richiesta in Richieste.",
  "tours.onboarding.lists.title": "Liste",
  "tours.onboarding.lists.body":
    "Segui liste di provider come Trakt o la tua watchlist di Plex. Scryer le mantiene sincronizzate e aggiunge o richiede i loro titoli per te.",
  "tours.onboarding.activity.title": "Attività",
  "tours.onboarding.activity.body":
    "Download e importazioni mentre avvengono, e tutto ciò che richiede una tua decisione.",
  "tours.onboarding.indexers.title": "Indexer e client di download",
  "tours.onboarding.indexers.body":
    "Scryer ha bisogno di almeno un indexer per trovare le release e di un client di download per scaricarle. I client di download sono subito sotto.",
  "tours.onboarding.indexers.action": "Aggiungi un indexer",
  "tours.onboarding.qualityProfiles.title": "Profili qualità",
  "tours.onboarding.qualityProfiles.body":
    "Un profilo di qualità stabilisce quali qualità può avere un titolo e quando Scryer continua a cercare una release migliore.",
  "tours.onboarding.rules.title": "Regole",
  "tours.onboarding.rules.body":
    "Le regole assegnano un punteggio alle release, così Scryer preferisce quelle che vuoi e scarta le altre.",
  "tours.onboarding.mediaServers.title": "Media server",
  "tours.onboarding.mediaServers.body":
    "Collega Jellyfin / Silo, Plex o Emby perché Scryer sappia cosa hai guardato. Perché il server si aggiorni quando Scryer importa qualcosa, installa anche il plugin di quel server in Plugin.",
  "tours.onboarding.notifications.title": "Notifiche",
  "tours.onboarding.notifications.body":
    "Ricevi avvisi su acquisizioni, importazioni e tutto ciò che richiede attenzione, dove preferisci. Aggiungi i servizi da questo pannello Plugin. Ci sono anche Jellyfin / Silo, Plex ed Emby: il server si aggiorna dopo un'importazione solo quando installi il suo plugin da questo pannello, anche se è già collegato in Media server.",
  "tours.onboarding.plugins.title": "Plugin",
  "tours.onboarding.plugins.body":
    "I plugin aggiungono indexer, client di download e servizi di notifica. Installali e aggiornali qui.",
  "tours.stepOf": "Passaggio {{current}} di {{total}}",
  "tours.skip": "Salta il tour",
  "tours.back": "Indietro",
  "tours.next": "Avanti",
  "tours.done": "Fatto",
  "tours.saveFailed":
    "Non è stato possibile salvare l’avanzamento del tour, quindi potrebbe ricomparire.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "L'altro titolo è occupato da un'altra modifica. Riprova quando sarà terminata.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Impossibile stabilire se i due nomi sono lo stesso file, quindi non è stato cambiato nulla.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "Non hai il permesso di modificare l'altro titolo.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "L'altro titolo o il suo file non esiste più.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Il file del film condiviso non è stato gestito a causa di un errore imprevisto.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Questo sostituirebbe un file contrassegnato come difettoso per il titolo, quindi resta in attesa di revisione.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE": "Questa segnalazione non è idonea per l'azione selezionata.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Impossibile eliminare il file.",
  "error.reason.MEDIA_DETAILS_TOO_LONG": "I dettagli sono troppo lunghi. Usa al massimo 4096 caratteri.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS": "Descrivi il problema quando il motivo è Altro.",
  "error.reason.MEDIA_REASON_UNKNOWN": "Il motivo della segnalazione non è riconosciuto.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE": "Questo file ha altri hard link, quindi eliminarlo non libererebbe spazio. Contrassegnalo invece come difettoso.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY": "Questo file è collegato tramite hard link alla sua copia di download. Elimina entrambi i nomi oppure annulla.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM": "L'eliminazione di un file segnalato non è supportata su questa piattaforma. Contrassegnalo invece come difettoso.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE": "Questo elemento è un file contrassegnato come difettoso per il suo titolo. Conferma per ripristinarlo e rimuovere il contrassegno.",
};

export default it;

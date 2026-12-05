import type { LocaleDictionary } from "../types";

const it: LocaleDictionary = {
  "settings.defaultMonitorType": "Monitoraggio predefinito per i nuovi titoli",
  "settings.defaultMonitorTypeHelp":
    "Selezione iniziale quando aggiungi o richiedi un titolo. I titoli esistenti e le sottoscrizioni alle liste non cambiano.",
  "settings.libraryDefaultTitleTags": "Tag per i nuovi titoli",
  "settings.libraryDefaultTitleTagsHelp":
    "Aggiunti a ogni titolo inserito in questa libreria, a mano, da una lista o approvando una richiesta. I titoli trovati da una scansione della libreria e quelli già presenti non cambiano.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Questa versione di Prowlarr non è supportata. Aggiorna Prowlarr alla 2.0 o successiva.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "Impossibile trovare la configurazione del proxy.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "Al client di download è assegnato un proxy, ma l'archivio dei proxy non è collegato.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "Job di ricerca di recupero non trovato.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "L'URL di download della release non è valido.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Flag della release non supportato.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Il nome e l'origine della release sono obbligatori e devono rispettare i limiti.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Un client selezionato richiede un protocollo per la release.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "La dimensione della release non può essere negativa.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "L'URL della release o l'elenco dei flag supera il limite di input.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "L'URL della release deve usare HTTP, HTTPS o un magnet valido.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "La password sostitutiva è obbligatoria.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "I byte dell'NZB risolto non sono validi.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "Impossibile trovare il client di download instradato.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd richiede una chiave API o nome utente e password.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Impossibile trovare questo elemento cercato. Aggiorna la pagina.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "L'autore della ricerca è disattivato.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "L'autore della ricerca non esiste più.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "L'autore della ricerca non è disponibile.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Tipo di media della ricerca salvata non valido.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED":
    "Il tipo di media della ricerca è obbligatorio.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Tipo di media della ricerca non supportato.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "È già in corso una ricerca di acquisizione.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Versione della ricerca salvata non supportata.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Stagione ed episodio devono includere valori numerici.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Stagione ed episodio sono obbligatori.",
  "error.reason.ACQUISITION_SEASON_INVALID":
    "La stagione deve essere un numero intero.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "Il soggetto della ricerca del pacchetto stagione non ha un titolo ricercabile né ID esterni.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID":
    "Valore della stagione non valido.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Esiste già un profilo di seeding con questo nome.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Impossibile trovare il profilo di seeding.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "La libreria selezionata non è disponibile o non è compatibile con questo endpoint.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "La stagione selezionata non corrisponde più a questo titolo. Aggiorna il titolo e riprova.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "Il soggetto della ricerca del film della serie non ha un titolo ricercabile.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "Il contenuto supera il limite di dimensione per la preparazione.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Questo titolo è in fase di spostamento. La ricerca sarà disponibile al termine dello spostamento.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Titolo non trovato.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Il titolo selezionato non è stato trovato.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "Il titolo non ha un nome né ID esterni.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "La configurazione del proxy di trasporto assegnato non è valida.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "Elemento ricercato non trovato.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Tipo di elemento ricercato salvato non valido.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Identità del job Weaver non valida.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID":
    "ID del job Weaver non valido.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Questo Weaver è troppo vecchio per i torrent. Aggiorna Weaver per usarlo con i torrent.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "Le chiavi API sono riservate agli utenti che gestiscono le impostazioni di sistema.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Le dichiarazioni delle chiavi API di sviluppo devono avere ID di ricerca univoci.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Dichiarazione della chiave API di sviluppo non valida.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "L'ID di ricerca della chiave API di sviluppo è in conflitto con una chiave gestita da un utente.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "L'ID di ricerca della chiave API di sviluppo ha un segreto diverso.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "Il proprietario della chiave API di sviluppo non esiste.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "Le chiavi API create dall'ambiente sono gestite da SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED": "La chiave API è scaduta o revocata.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "L'etichetta della chiave API non può contenere caratteri di controllo.",
  "error.reason.API_KEY_LABEL_REQUIRED":
    "L'etichetta della chiave API è obbligatoria.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "L'etichetta della chiave API non può superare 120 caratteri.",
  "error.reason.API_KEY_OWNER_DISABLED":
    "Il proprietario della chiave API è disattivato.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "Il proprietario della chiave API non esiste più.",
  "error.reason.API_KEY_VALUE_INVALID": "Chiave API non valida.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "L'avviso di aggiornamento dell'applicazione non è disponibile.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Sovrascrittura di un backup esistente dell'applicazione rifiutata.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag non corrisponde all'avviso di aggiornamento attuale dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag non può essere vuoto.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion non corrisponde all'avviso di aggiornamento attuale dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion deve essere strettamente più recente della versione in esecuzione.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion non può essere vuoto.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Questa installazione non è idonea all'aggiornamento dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Digest del programma di installazione non valido.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "Lo spazio libero non è sufficiente per l'aggiornamento dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "È già in corso un job di aggiornamento dell'applicazione.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "Il journal dell'aggiornamento dell'applicazione registra una fase non supportata.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "Il journal dell'aggiornamento dell'applicazione usa uno schema non supportato.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Nessun avviso di aggiornamento dell'applicazione disponibile.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "L'eseguibile in esecuzione non ha una directory padre.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "Esecuzione dell'aggiornamento dell'applicazione non trovata.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "Il tag del manifest di aggiornamento non corrisponde a expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "La versione del manifest di aggiornamento non corrisponde a expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "Non hai il permesso di eseguire questa azione.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "Non hai accesso a questa libreria.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "L'accodamento di file aggiuntivi non può sostituire i media esistenti.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "L'accodamento di file aggiuntivi non supporta ancora gli ambiti di collezione.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "L'accodamento di file aggiuntivi richiede un ambito di titolo o di episodio.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "L'accodamento di file aggiuntivi supporta solo ambiti di titolo e di singolo episodio.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "L'accodamento di file aggiuntivi per titolo supporta solo i titoli di film.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "La ricerca della release migliore non è supportata per gli ambiti di collezione.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "Voce della lista di blocco non trovata.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Non è possibile cambiare il tipo di un titolo, perché i titoli non possono spostarsi tra librerie.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Devi fornire almeno un campo della collezione.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "L'indice della collezione è obbligatorio.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "Collezione non trovata.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED":
    "Il tipo di collezione è obbligatorio.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN":
    "Tipo di collezione sconosciuto.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Un profilo qualità configurato manca dal catalogo.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "È necessario confermare l'anteprima di eliminazione prima di eliminare i file dal disco.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "C'è già un download in coda per questo titolo.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "Il client di download selezionato è disattivato.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "Il client di download selezionato non esiste.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Il client di download selezionato non è idoneo.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Devi fornire almeno un campo dell'episodio.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "All'episodio manca il numero di episodio.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "All'episodio manca il numero di stagione.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "Episodio non trovato.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Le ricerche di episodi richiedono una stagione.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED":
    "Il tipo di episodio è obbligatorio.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Tipo di episodio sconosciuto.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Non è più sicuro sostituire il download esistente.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Questo ID esterno è già assegnato a un altro titolo.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "Uno degli indexer selezionati è sconosciuto.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "Ricerca interattiva di release non trovata.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "Libreria non trovata.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Un tag è indicato sia da aggiungere sia da rimuovere; scegline una.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Questa release è un link magnet e non ha alcun file da scaricare.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "È già in corso un'eliminazione per questo file multimediale.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "File multimediale non trovato.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "La lingua dei metadati deve essere una tra eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces o rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "La disponibilità minima deve essere announced, in_cinemas o released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "La disponibilità minima è valida solo per i titoli di film.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Si possono scaricare al massimo 50 release alla volta.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "Entità film non trovata.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG non ha restituito metadati per questo film.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Le ricerche di film non possono includere stagione o episodio.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "Il titolo del film non ha un percorso di cartella canonico.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Questo non è un tag definito; un amministratore deve aggiungerlo nelle Impostazioni prima che possa essere applicato.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Nessun profilo qualità configurato; scegli un profilo globale, di categoria, di libreria o di titolo.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Questa release non ha un'origine di download utilizzabile.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Una rinomina in sospeso fa riferimento a un tag del titolo che non esiste più.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Il file principale del film può essere impostato solo per titoli di film, file di film di serie o file di episodi.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Fornisci esattamente uno tra ID del titolo e query.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Seleziona almeno una release da scaricare.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Questa release non è più nei risultati della ricerca. Esegui di nuovo la ricerca.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL":
    "La release non ha un protocollo.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "La release non ha un'origine di download utilizzabile.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "La dimensione della release non corrisponde al candidato firmato.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId deve fare riferimento a una radice della libreria del titolo.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "La libreria del titolo deve avere almeno una cartella radice.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED":
    "La query di ricerca è obbligatoria.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Il file selezionato si trova fuori dalla cartella canonica del film del titolo.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "I file delle release selezionate superano il limite di 64 MiB del pacchetto di download.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "Il film della serie non appartiene al titolo.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "Collegamento del film della serie non trovato.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "Film della serie non trovato.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Devi fornire almeno un film della serie.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Le ricerche di film di serie non possono includere stagione o episodio.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "L'ID SMG deve essere un numero positivo.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG non ha una serie per questo titolo.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "JSON dello snapshot non valido.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Il titolo dello snapshot manca o è ambiguo.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "Il titolo dello snapshot non esiste più.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Devi fornire almeno un tag da aggiungere o rimuovere.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "I titoli di questo tipo non hanno metadati di serie.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "Un titolo può avere al massimo 50 tag; questa modifica lo lascerebbe con un numero maggiore.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Tipo di titolo non supportato.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Devi fornire almeno un campo del titolo.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "È richiesta un'identità del titolo.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED":
    "Il nome del titolo è obbligatorio.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Devi fornire almeno un titolo.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Un tag del titolo è cambiato mentre la sua rinomina era in sospeso.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Troppe ricerche interattive simultanee.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "L'ID TVDB deve essere un numero.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "Una transizione del candidato deve indicare gli stati che si aspetta.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "Il completamento di un passaggio di azione del ciclo di vita deve includere l'esito del tentativo.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "La regola del ciclo di vita ha già un candidato attivo per il titolo.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "L'avanzamento della sequenza del ciclo di vita accetta al massimo 100 candidati per pagina.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "L'invio di un job generico del ciclo di vita deve iniziare nello stato di invio.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Al marcatore della sequenza del ciclo di vita non riuscita manca l'ID del passaggio fallito.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Le ricevute accettate dei job del ciclo di vita richiedono un ID di esecuzione reale.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "L'appartenenza alla sequenza del ciclo di vita è terminale fino a una mancata corrispondenza confermata.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "Una transizione della ricevuta di un job del ciclo di vita deve indicare gli stati attesi.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "La proiezione delle ricevute della sequenza del ciclo di vita accetta al massimo 700 passaggi.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Un passaggio di azione del ciclo di vita ritentato deve far avanzare il proprio tentativo.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Questa regola del ciclo di vita ha candidati attivi o una cronologia di azioni; disattivala invece di eliminarla.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "Il passaggio di azione del ciclo di vita non corrisponde all'identità della sequenza salvata.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "La presa in carico di un passaggio di azione del ciclo di vita deve avviare un tentativo in esecuzione non negativo.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "Il marcatore della sequenza del ciclo di vita non riuscita non conserva il prefisso dei passaggi.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "La presa in carico di un passaggio di azione del ciclo di vita ha un'identità di destinazione non valida.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Al marcatore della sequenza del ciclo di vita riuscita mancano prove complete dei passaggi.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "Il marcatore terminale del ciclo di vita non corrisponde alle prove dei passaggi salvate.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "Il marcatore terminale della sequenza del ciclo di vita e lo stato terminale del candidato non concordano.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "Il marcatore terminale della sequenza del ciclo di vita ha ID dei passaggi attesi non validi.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "Il plugin non è più installato.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Le impostazioni del plugin richiedono un plugin installato.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "L'ambito è obbligatorio per sostituire i profili qualità.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "L'ambito è obbligatorio per elencare i profili qualità.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "I set di regole copiati devono essere normali regole dell'utente.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "Il set di regole non appartiene al pacchetto richiesto.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "Per eliminare una sostituzione di un'impostazione servono ambito e chiave dell'impostazione.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Questa chiave di impostazione esiste in più di una categoria.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "Per leggere un'impostazione servono ambito e chiave dell'impostazione.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "Per aggiornare un'impostazione servono ambito e chiave dell'impostazione.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "Il valore dell'impostazione non può essere vuoto.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Impossibile trovare la configurazione del provider di sottotitoli.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Devi fornire almeno un campo di configurazione del provider di sottotitoli.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY":
    "Chiave di impostazione sconosciuta.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "Il contenuto del blob di backup non è base64 valido.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "Nel contenuto del blob di backup mancano i byte base64.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "La riga di backup contiene un valore bytea di PostgreSQL non supportato.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "Il database ripristinato non ha superato la convalida delle chiavi esterne.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "La riga di backup contiene un intero fuori dall'intervallo i64 di SQLite.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "La riga di backup contiene un valore numerico non supportato.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "Nella riga di backup manca una colonna obbligatoria.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "La riga di backup contiene null in una colonna obbligatoria.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Impossibile importare una riga di backup.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Riga di backup non valida.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "La riga di backup deve essere un oggetto.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "Impossibile leggere la riga di backup.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "Manca il contenuto di una tabella del backup.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "L'insieme delle tabelle del backup non corrisponde al catalogo di ripristino attuale.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "La riga di backup contiene un timestamp obbligatorio vuoto.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "Controllo delle migrazioni del database non riuscito; ci sono migrazioni in sospeso.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "Il ripristino da una directory di backup preparata è supportato solo per PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE non conteneva una password.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "Impossibile leggere SCRYER_DB_PASSWORD_FILE.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "L'URL del datastore PostgreSQL deve includere un nome di database.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "L'URL del datastore PostgreSQL deve includere un host.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Impossibile impostare la password di PostgreSQL nell'URL del datastore.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "Il datastore PostgreSQL richiede SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE o una password nell'URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "L'URL del datastore PostgreSQL deve includere un sslmode esplicito.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "La modalità SSL di PostgreSQL non è supportata.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "Impossibile impostare il nome utente di PostgreSQL nell'URL del datastore.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "Il datastore PostgreSQL richiede SCRYER_DB_USER o un nome utente nell'URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Impossibile codificare il contenuto dell'evento di dominio ripristinato.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Impossibile compattare la spiegazione della release ripristinata.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Impossibile codificare la spiegazione della release ripristinata.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "La spiegazione della release ripristinata è presente ma codificata come null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "Il valore ripristinato contiene JSON non valido.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Un valore obbligatorio ripristinato è null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "Il numero di righe della tabella ripristinata non corrisponde al backup.",
  "error.reason.DATASTORE_URL_INVALID": "SCRYER_DB_URL non valido.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "L'URL del datastore deve usare SQLite o PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Un tipo di modifica del contesto di Scopri non è supportato.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "Elemento in evidenza della home di Scopri non trovato.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "Il ricaricamento incrementale di Scopri interessa più di 250 soggetti modificati, oltre il limite di SMG.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Una modifica di Scopri in sospeso ha un JSON del soggetto precedente non valido.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Una modifica di Scopri in sospeso ha un JSON grezzo del soggetto non valido.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "A una modifica di Scopri in sospeso manca il JSON grezzo del soggetto.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "A una modifica di Scopri in sospeso manca la chiave del soggetto.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "A un nuovo abbinamento di Scopri in sospeso manca la chiave del soggetto precedente.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "A una rimozione di Scopri in sospeso manca la chiave del soggetto.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "JSON di configurazione del client di download non valido.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "JSON di configurazione del client di download non valido.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Le mappature dei percorsi remoti salvate non sono valide.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Una riga di mappatura dei percorsi remoti ripete un percorso remoto già mappato.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Ogni riga di mappatura dei percorsi remoti deve usare il formato REMOTE => LOCAL.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "Il percorso locale di una mappatura dei percorsi remoti deve essere assoluto.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "Il percorso remoto di una mappatura non può terminare con uno spazio.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "Il percorso remoto di una mappatura non può iniziare con uno spazio.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "In una riga di mappatura dei percorsi remoti manca il percorso locale.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "In una riga di mappatura dei percorsi remoti manca il percorso remoto.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Non è in corso alcuna installazione di questo plugin.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "Episodio non trovato.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "Non hai accesso a questa libreria.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "L'account esterno è già collegato a un'altra identità del provider.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Questo account è già collegato a un altro utente.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "La versione API dell'applicazione esterna non è supportata.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Impossibile determinare la versione dell'applicazione esterna.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "L'applicazione esterna non ha indicato una versione API.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "L'URL di origine ha un host non valido.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "La sessione di importazione non esiste più. Connettiti di nuovo.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "L'URL di origine appartiene a un'applicazione diversa.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID":
    "L'URL di origine non è valido.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "L'URL di origine non deve includere una query string o un frammento.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Impossibile raggiungere l'applicazione di origine. Controlla l'URL e che sia in esecuzione.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "L'applicazione di origine ha rifiutato la chiave API.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Troppe richieste all'applicazione di origine. Riprova tra poco.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "L'applicazione di origine non offre l'API prevista. Controlla l'URL e il suo percorso base.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "L'applicazione di origine ha restituito una risposta che Scryer non riesce a leggere.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "L'applicazione di origine ha restituito più dati di quanti Scryer ne accetti.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Questa richiesta di importazione delle regole non è valida.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Questa importazione è già stata avviata con un'origine diversa. Avvia una nuova importazione.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Questa importazione di regole non esiste o appartiene a un altro utente.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Sono in corso troppe importazioni di regole. Attendi che una finisca.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "Per questa origine è richiesta una chiave API.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer non può ancora convertire le regole da questa origine.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Impossibile leggere le regole dall'applicazione di origine.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "L'origine ha più regole di quante ne accetti una singola importazione.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "L'importazione delle regole è stata interrotta prima di terminare.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Esiste già una regola con questo nome, quindi è stata saltata.",
  "error.reason.RULE_IMPORT_ITEM_FAILED":
    "Impossibile importare questa regola.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Impossibile leggere alcuni profili qualità dall'origine.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "L'origine fa riferimento a più applicazioni collegate di quante ne legga una singola importazione.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Questo formato personalizzato usa condizioni che Scryer non può convertire, quindi non è stata salvata alcuna regola.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Impossibile leggere questo formato personalizzato, quindi non è stata salvata alcuna regola.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "I profili qualità assegnano a questo formato punteggi diversi e Scryer non riesce ad abbinarne alcuni a un unico profilo qualità di Scryer. La regola vale 0 finché non la rivedi.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer non è riuscito a preparare l'importazione dalle proprie impostazioni. Nessuna regola è stata salvata.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "Il punteggio segue il profilo qualità di Scryer con lo stesso nome.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Tutti i profili qualità assegnano 0 a questo formato, quindi la regola vale 0.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Impossibile tradurre questo gruppo di regole, quindi è stato salvato come regola di partenza da completare a mano.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr ha restituito più dati di quanti ne legga una singola importazione.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Impossibile leggere i gruppi di regole di Maintainerr.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Impossibile leggere il catalogo delle regole di Maintainerr.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr contiene più gruppi di regole di quanti ne accetti una singola importazione.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Impossibile leggere i profili qualità di Sonarr o Radarr restituiti da Maintainerr.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Questa versione dell'applicazione esterna non è supportata; è richiesta una versione principale più recente.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Impossibile rivendicare una radice della libreria come cartella del titolo.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Impossibile confrontare la cartella con una cartella di proprietà di un altro titolo.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Impossibile esaminare una cartella di proprietà di un altro titolo.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Impossibile esaminare la cartella del titolo.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Impossibile risolvere la cartella del titolo.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "La cartella è già di proprietà di un altro titolo.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "La cartella registrata del titolo è una radice della libreria, non una cartella del titolo; correggi prima la cartella del titolo.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "La cartella si sovrappone a una cartella di proprietà di un altro titolo.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Impossibile rivendicare una cartella del titolo fuori dalle radici della sua libreria.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "La destinazione del ripristino dal cestino si sovrappone alla cartella di un altro titolo; i file nel cestino sono stati conservati.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Il percorso di ripristino dal cestino si trova fuori dalla cartella attuale del titolo; risolvi il cambio di cartella prima di ripristinare.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Questo titolo possiede già un'altra cartella.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "La cartella del titolo è cambiata durante il salvataggio. Ricarica e riprova.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "La cartella del titolo deve essere un percorso assoluto senza riferimenti alla cartella padre.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Manca l'unità o il volume della cartella del titolo.",
  "error.missingDriveNamed":
    "Impossibile raggiungere la cartella del titolo {{titleFolder}}: manca l'unità o il volume {{missingDrive}}.",
  "error.weaverVersionUnsupportedNamed":
    "I torrent richiedono Weaver {{requiredVersion}} o successivo; questo Weaver indica la versione {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "Un collegamento creato nella destinazione non ha potuto essere verificato come l'origine e non è stato possibile rimuoverlo, quindi si trova ancora in {{leftBehindPath}}. L'origine è stata conservata; controlla quel percorso prima di riprovare.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Il percorso della cartella del titolo è obbligatorio.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Una radice multimediale configurata è vuota.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Una radice multimediale configurata non è una directory.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Una radice multimediale configurata è un collegamento simbolico.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Una radice multimediale configurata non è disponibile.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "Una radice multimediale configurata non è leggibile.",
  "error.reason.HTTP_API_EXPLORER_DISABLED": "L'API explorer è disattivato.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Modalità di accesso dell'API explorer duplicata.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Modalità di accesso dell'API explorer non valida.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "La sessione dell'API explorer è cambiata.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "L'API explorer richiede una sessione web.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Intestazione di autorizzazione non valida.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "Impossibile trovare il pacchetto di backup.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "L'autorizzazione al download del backup non è valida.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "È richiesta l'autorizzazione al download del backup.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "Nome del file di backup non valido.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "Impossibile trovare i metadati del backup.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Il ticket di download del backup nella query non è accettato.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Richiesta di download della release non valida.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "I dati iniziali dell'amministratore predefinito sono cambiati durante l'avvio.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "Una chiave API con questo ID di ricerca non è gestita dall'ambiente.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "La sessione di autenticazione è stata invalidata.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED":
    "L'account Emby è disattivato.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "L'amministratore Emby non può elencare le chiavi API.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Identificatore dell'avatar Emby non valido.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "L'URL di base di Emby non è valido.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "L'URL di base di Emby non può contenere segmenti di percorso.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "L'URL di base di Emby deve essere un URL HTTP(S) assoluto senza credenziali, query o frammento.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Credenziali Emby Connect non valide.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "L'account Emby Connect non può accedere al server configurato.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Accesso con Emby Connect non riuscito.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Credenziali Emby non valide.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "La credenziale Emby non è valida.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "L'URL dell'endpoint Emby non è valido.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "L'account Emby deve essere un amministratore locale.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "L'identità del server Emby non corrisponde alla connessione salvata.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "L'URL fornito non è un server Emby.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "La chiave API di Emby non è valida o non può elencare gli utenti.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Verifica dell'utente Emby non riuscita.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "L'identità dell'account esterno deve essere presente al momento della rivendicazione.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Impossibile trovare l'account esterno.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "L'account Jellyfin deve essere un amministratore per creare una chiave API di Scryer.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Credenziali di amministratore Jellyfin non valide.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Il token di amministratore Jellyfin non può elencare le chiavi API.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "La chiave API di Jellyfin non è disponibile.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "L'URL della chiave API di Jellyfin non è valido.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "La chiave API di Jellyfin non è valida o non ha accesso all'elenco degli utenti.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "L'URL di autenticazione di Jellyfin non è valido.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "L'URL di base di Jellyfin non è valido.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "L'URL di base della connessione a Jellyfin non deve includere una query o un frammento.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Credenziali Jellyfin non valide.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "L'URL fornito non si è identificato come server Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "L'URL delle informazioni di sistema di Jellyfin non è valido.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "L'URL degli utenti di Jellyfin non è valido.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "L'ID utente di Jellyfin non è valido.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "La chiave API di Jellyfin non è valida o non può elencare gli utenti.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "L'URL dell'utente Jellyfin non è valido.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Verifica dell'utente Jellyfin non riuscita.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Impossibile rimuovere l'ultimo metodo di accesso disponibile.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "Impossibile trovare la verifica di accesso.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "L'URL di base del media server non è valido.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "L'aggiornamento del media server richiede una chiave API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "La scansione del catalogo del media server richiede una chiave API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "La lettura di un segnale del media server richiede un ID utente del provider.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Il client OAuth è disattivato o non disponibile.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "Impossibile trovare l'autorizzazione OAuth.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "La sessione di eliminazione della passkey non è più attuale.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "La sessione di registrazione della passkey non è più attuale.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Il cambio della password non è più necessario.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Token di autenticazione Plex non valido.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Il token di autenticazione Plex è obbligatorio.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "L'aggiornamento di Plex richiede un server selezionato.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "La scansione del catalogo Plex richiede un server selezionato.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "L'account Plex non ha accesso al server configurato.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Il token Plex non è valido o non può elencare gli utenti.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "La sessione di sostituzione dei codici di recupero non è più attuale.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "Impossibile trovare la verifica TOTP.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "Impossibile trovare la credenziale TOTP.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "La sessione di disattivazione del TOTP non è più attuale.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "La sessione di registrazione del TOTP non è più attuale.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "Impossibile trovare l'utente.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "Impossibile trovare le impostazioni dell'interfaccia dell'utente.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Impossibile trovare la verifica WebAuthn.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "Impossibile trovare la credenziale WebAuthn.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "Flusso di importazione attivo non trovato.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Superato il limite di directory o di profondità nel rilevamento degli archivi.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Superato il limite di voci nel rilevamento degli archivi.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Una voce dell'archivio esce dalla directory di estrazione.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "È in corso l'estrazione degli archivi del download; l'importazione li attende.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "La cartella di estrazione del download contiene qualcosa che Scryer non ha creato per essa; viene lasciato dov'è. Svuotala, quindi riprova l'importazione.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "Una precedente estrazione degli archivi del download non è riuscita; il prossimo tentativo non è ancora previsto.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "L'estrazione degli archivi del download non è riuscita; l'importazione riproverà più tardi.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "L'estrazione degli archivi del download ha richiesto troppo tempo; l'importazione riproverà più tardi.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "L'estrazione degli archivi del download non è riuscita a ogni tentativo; riprova l'importazione per tentare di nuovo.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "L'estrazione degli archivi del download era stata bloccata; riprova l'importazione per tentare di nuovo.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Scaricato, ma il file non era migliore di quello già presente nella libreria. Bloccato su tutti gli indexer, così non verrà scaricato di nuovo.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "L'estrazione dell'archivio richiede una destinazione di importazione risolta prima di preparare l'output.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "L'archivio contiene archivi annidati a più di 2 livelli di profondità.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "L'archivio contiene più di 16 archivi annidati.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "L'archivio corrisponde a un titolo, ma i suoi file estratti non possono essere spostati nella destinazione del titolo senza copiarli.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "La directory di output dell'archivio non si trova all'interno dell'area di preparazione.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "Il plugin per archivi non supporta l'estrazione di questo formato di archivio.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "L'output del manifest del plugin per archivi non è un file normale.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "Il manifest del plugin per archivi indica una dimensione diversa per un file estratto.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "L'output del plugin per archivi contiene un collegamento simbolico.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "L'output del plugin per archivi contiene troppe directory.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "L'output del plugin per archivi contiene troppe voci.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "L'output del plugin per archivi contiene troppi file.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "L'output del plugin per archivi supera il limite di 2 TiB.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "L'output del plugin per archivi non è un file normale.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "L'output del plugin per archivi è troppo grande.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "L'archivio corrisponde a un titolo, ma non è stato possibile estrarlo di nuovo nella destinazione del titolo.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "L'origine dell'archivio si trova all'interno del proprio output di estrazione.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "I metadati dell'origine dell'archivio escono dalla directory di origine.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "I metadati dell'origine dell'archivio superano il limite di voci.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "I metadati dell'origine dell'archivio devono identificare un file normale.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "L'origine dell'archivio non è una directory normale.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "L'origine dell'archivio non deve essere un collegamento simbolico.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "La directory di output di preparazione dell'archivio non è vuota.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "I risultati del controllo di importazione da Sonarr o Radarr non sono più disponibili. Avvia di nuovo il controllo.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "L'importazione è cambiata mentre era richiesto un nuovo tentativo; aggiorna la sua cronologia.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "La pulizia registrata non ha un'attribuzione di instradamento valida.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "Il localizzatore della pulizia è riutilizzato o l'identità è ambigua.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "Lo stato della pulizia registrato non è valido.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "Eliminazione della radice di output del client di download rifiutata.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "Eliminazione del contenuto del client di download rifiutata perché si sovrappone a una radice di libreria configurata.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "Il client non segnala un download completato; il nuovo tentativo di importazione non può riavviare un download fallito o attivo.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "L'ID del job del client ora appartiene a un altro download; usa l'importazione manuale per i file conservati.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "Il sottotitolo segnalato dal client non è un file normale.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "Il sottotitolo segnalato dal client è un reparse point.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "Il client ha restituito un'identità di download diversa; aggiorna e riprova.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "Il download completato non è ancora stato rilevato; rilascia di nuovo quando lo sarà.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "L'origine completata non ha un'identità di download affidabile; usa l'importazione manuale.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "La copia è stata mantenuta nella destinazione perché l'origine non contiene più il file.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Impossibile stabilire se la destinazione esistente sia lo stesso file di origine. Non è stato rimosso nulla. Se viene mostrato un percorso conservato, l'origine si trova lì invece che con il proprio nome.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "La destinazione esistente è lo stesso file di origine, quindi rimuovere l'origine eliminerebbe l'unica copia. Non è stato rimosso nulla.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "Nella destinazione c'è già un file non inserito da questa importazione. Non è stato sostituito nulla.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Le destinazioni dell'importazione del disco devono corrispondere esattamente alle sue mappature esplicite degli episodi.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "La selezione del disco non può includere una destinazione separata di episodio o di film della serie.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Selezione del disco non valida o limite di mappature superato.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "I titoli del disco richiedono mappature esplicite e distinte a singoli episodi.",
  "error.reason.IMPORT_DISK_FULL":
    "Lo spazio su disco non è sufficiente per importare il file.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Questo download è già in fase di importazione.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "Il download è già stato definito; aggiorna la sua cronologia.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Questo download è in attesa della riconciliazione del nuovo tentativo di importazione.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "Il download è occupato o l'importazione è cambiata; aggiorna e riprova.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Il download completato del client di download non è disponibile per la pulizia del contenuto.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "La configurazione del client di download non corrisponde più a questa origine; usa l'importazione manuale.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "Client di download non trovato.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "La mappatura dei percorsi del client di download ha una radice locale inutilizzabile.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "Il checkpoint della pulizia del contenuto del client di download non è una directory.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "La pulizia del contenuto del client di download richiede un ID client configurato.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "Il percorso del contenuto del client di download deve essere assoluto.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "Il percorso del contenuto del client di download non è un file, una directory o un collegamento simbolico.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "Il percorso del contenuto del client di download è fuori dalla radice di output del client.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "Il percorso del contenuto del client di download passa attraverso un collegamento simbolico.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "Il download non è riuscito; riprova il download prima di importare.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "Il download contiene più di 256 set di archivi.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Questo download non ha ancora un'identità stabile; le sue origini restano trattenute.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "Un'importazione di questo download non ha un titolo rispetto al quale autorizzarne il rilascio.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "La directory del contenuto del download non è più una directory reale.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "La directory del contenuto del download ha troppe voci per inventariarla in modo sicuro.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Una voce dell'inventario del contenuto del download non è un percorso relativo sicuro.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "Impossibile determinare lo stato attuale del download nel client; riprova quando la sua cronologia sarà disponibile.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Questo download è ancora in fase di importazione; rilascia le sue origini al termine.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "Non hai accesso ad alcuna libreria.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED":
    "Impossibile caricare l'episodio.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "Episodio non trovato.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "I dischi a episodi richiedono mappature dei titoli di riproduzione; i dischi di film non possono mappare episodi.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "La configurazione dell'importazione esterna elenca la stessa voce più di una volta.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "instanceId duplicato nella configurazione dell'importazione esterna.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "La bozza del segreto della configurazione dell'importazione esterna non può essere vuota; cancella invece la bozza.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Un segreto della configurazione dell'importazione esterna è troppo lungo.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Un segreto della configurazione dell'importazione esterna non può essere vuoto.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "La configurazione dell'importazione esterna supporta al massimo 500 sostituzioni per ciascun tipo.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "La configurazione dell'importazione esterna supporta al massimo 25 chiavi API di istanza.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "L'area di lavoro dell'archivio estratto non è accessibile.",
  "error.reason.IMPORT_FILE_NOT_FOUND":
    "Il file di origine non è stato trovato.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "Il contenuto del file è cambiato dopo l'importazione; l'origine e la voce del client vengono conservate.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "La pulizia del contenuto del file richiede una proprietà del job persistente.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "La proprietà del contenuto del file non è verificata; l'origine e la voce del client vengono conservate.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "Impossibile risolvere l'acquisizione da cui proviene questo download; rilascia di nuovo quando sarà possibile.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "Il video importato non ha una radice del nome file.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "Il video importato non ha una directory padre.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Spazio su disco consentito insufficiente per i sottotitoli scene; area di lavoro conservata.",
  "error.reason.IMPORT_IO_FAILED":
    "L'operazione sul file system non è riuscita.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "Non hai accesso a questa libreria.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "Gli ID dei candidati all'importazione manuale devono essere univoci.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "L'ID del candidato all'importazione manuale è obbligatorio.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "È richiesto almeno un candidato all'importazione manuale.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Un episodio di destinazione dell'importazione manuale non appartiene a questo titolo.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "L'episodio di destinazione dell'importazione manuale non è disponibile.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "Il file dell'importazione manuale deve avere un nome.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Il file dell'importazione manuale si trova fuori dalla radice di origine attendibile.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Il percorso del file dell'importazione manuale si trova fuori dalla radice di origine attendibile.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Il file dell'importazione manuale non è accessibile.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Una mappatura di importazione manuale può puntare a un episodio o a un film collegato, non a entrambi.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Una mappatura di importazione manuale deve puntare a un episodio o a un film collegato.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Il percorso dell'importazione manuale non è accessibile.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "L'autore della richiesta di importazione manuale non esiste più.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "Nella richiesta di importazione manuale manca l'autore.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Un film della serie di destinazione dell'importazione manuale non appartiene a questo titolo.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "Il film della serie di destinazione dell'importazione manuale non è disponibile.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "L'origine dell'importazione manuale ha un'identità di download canonica in conflitto.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "L'origine dell'importazione manuale non è un file.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "La radice di origine dell'importazione manuale non è un file né una directory.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "La radice di origine dell'importazione manuale è obbligatoria.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "La radice di origine dell'importazione manuale non è accessibile.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Il titolo dell'importazione manuale non corrisponde all'invio di Scryer che ha acquisito questo download.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "Il titolo scelto manualmente non è quello per cui è stato inviato questo download.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Un episodio del disco mappato non appartiene più al titolo dell'importazione.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Il file multimediale è cambiato prima che i metadati dell'importazione venissero pubblicati.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND": "File multimediale non trovato.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Impossibile aggiornare questo file in sicurezza perché non è stato possibile risolvere alcuna radice multimediale configurata.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Più sottotitoli scene puntano alla stessa destinazione; origini conservate.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Un tentativo di importazione più recente possiede questo download; aggiorna la sua cronologia.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Questa importazione non sta trattenendo le sue origini.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Nessun tentativo di importazione completato da riprovare; usa l'importazione manuale.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "L'identità della pulizia di NZBGet è cambiata.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "La rimozione dalla cronologia di NZBGet eliminerebbe dati conservati o non verificati.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "La cartella padre per l'eliminazione nativa di NZBGet non è disponibile.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "Il percorso per l'eliminazione nativa di NZBGet non è verificato.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "I dati di pulizia di NZBGet per questo download non sono più disponibili.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Aggiornamento rifiutato perché il vecchio file si trova fuori dalle radici multimediali attuali; mantieni configurata la vecchia radice finché i file esistenti non vengono spostati, sostituiti o eliminati.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "La proprietà della directory del contenuto non è verificata; eliminazione della directory condivisa rifiutata.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "Il contenuto si sovrappone a una radice del cestino.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "Il percorso del contenuto del client di download non deve essere una radice del file system né contenere riferimenti alla cartella padre.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "Il file system ha negato l'accesso all'importazione.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "I risultati del controllo di importazione da Prowlarr non sono più disponibili. Avvia di nuovo il controllo.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "Il record di importazione è in conflitto con l'identità della sua origine completata; usa l'importazione manuale.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Aggiornamento rifiutato perché non è stato possibile determinare le impostazioni del cestino per la radice del vecchio file.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Sostituzione del vecchio file durante l'aggiornamento rifiutata perché non è un file normale.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Rilasciare queste origini rilascia anche un'importazione per un titolo di cui non puoi risolvere le importazioni.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "Importazione non trovata.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Questo nuovo tentativo di importazione è già in corso o in attesa di riconciliazione.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "Record di importazione da riprovare non trovato.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "I nuovi tentativi automatici di importazione si sono fermati: i tentativi ripetuti non hanno fatto progressi. Riprova l'importazione dopo aver risolto la causa.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "La selezione del disco salvata è cambiata prima che i metadati dell'importazione venissero pubblicati.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Superato il limite di dimensione complessiva dei sottotitoli scene; area di lavoro conservata.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "Il contesto di consegna dei sottotitoli scene non è disponibile.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "La destinazione del sottotitolo scene esiste già con un contenuto diverso; origine conservata.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Superato il limite di voci nella directory dei sottotitoli scene.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Superato il limite di annidamento delle directory dei sottotitoli scene.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Superato il limite di numero di file dei sottotitoli scene; area di lavoro conservata.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "L'handle del sottotitolo scene si trova fuori dalla sua area di lavoro o è un reparse point.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Il percorso dell'handle del sottotitolo scene non è UTF-16 valido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Il sottotitolo scene si trova fuori dalla sua area di lavoro.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Il sottotitolo scene non è un file normale di dimensione limitata.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Il sottotitolo scene non è un file normale.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Componente del percorso del sottotitolo scene non valido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Il percorso del sottotitolo scene contiene un collegamento simbolico.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Percorso del sottotitolo scene non valido.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Il percorso del sottotitolo scene non ha un nome file.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Superato il limite di dimensione del sottotitolo scene.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "La preparazione dei sottotitoli scene richiede un'area di lavoro dell'archivio di proprietà.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "L'area di preparazione dei sottotitoli scene non è disponibile.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "L'identità dell'area di lavoro dei sottotitoli scene è cambiata.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Gli script pianificati richiedono una pianificazione.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Script non trovato.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "L'attivatore di uno script non può essere modificato dopo la creazione.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED":
    "Il download di origine non è riuscito.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "L'origine dell'importazione manuale non è disponibile.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Si possono riprovare solo le importazioni non riuscite o saltate.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Sostituzione del vecchio file durante l'aggiornamento rifiutata perché è un collegamento simbolico.",
  "error.reason.IMPORT_UNAVAILABLE":
    "L'importazione non può più essere annullata.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Percorso di una voce dell'archivio non sicuro.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Il file esistente è stato mantenuto perché la preparazione della sua sostituzione non è riuscita.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Aggiornamento rifiutato perché il percorso del cestino non è sicuro.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "Non hai il permesso di eseguire questa azione.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "La chiave API sembra un segnaposto mascherato: inserisci la chiave reale.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Assegna un indexer per testare HTTP/3 CONNECT verso la sua destinazione.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "L'URL di base non deve includere credenziali incorporate.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "L'URL di base deve includere un host.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "L'URL di base deve usare http o https.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "I proxy risolutori di challenge non accettano nome utente né password.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED":
    "L'ID del client è obbligatorio.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "Il nome del client non può essere vuoto.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED":
    "Il tipo di client è obbligatorio.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Questo download è già in elaborazione.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "Il download è già risolto; non c'è nulla da ignorare.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "La configurazione del client di download non è valida.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Configurazione del client di download non trovata.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "Il client di download non supporta tutte le famiglie di protocolli richieste dall'indexer.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Questo client di download non supporta i nuovi tentativi con password.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Devi fornire almeno un campo del client di download.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "L'ID dell'elemento del client di download è obbligatorio.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "Il nome del client di download è obbligatorio.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Questo tipo di client di download non è supportato.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Questo download non è in uno stato che consenta l'importazione manuale in questo momento.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Invio del download non trovato.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "Il download non è più disponibile per l'importazione manuale.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Attiva questo proxy prima di testarne il percorso in uscita.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Un campo obbligatorio è vuoto.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Impossibile definire le origini trattenute.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "L'endpoint HTTP/3 CONNECT deve essere https://host[:port] senza percorso, query o frammento.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT richiede un endpoint https.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "L'URL di base del proxy HTTP deve usare http o https.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "L'ID della configurazione dell'indexer è obbligatorio.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "La configurazione dell'indexer non è valida.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Le impostazioni dell'indexer devono essere un oggetto JSON.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "Configurazione dell'indexer non trovata.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "Il test di connessione dell'indexer non ha restituito un documento caps Newznab valido.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Test di connessione dell'indexer non riuscito.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Test di connessione del client di download non riuscito.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "Impossibile raggiungere l'indexer.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "L'URL di connessione dell'indexer è obbligatorio.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Questo indexer non supporta i torrent, quindi non gli si può assegnare un profilo di seeding.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Devi fornire almeno un campo dell'indexer.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED":
    "L'ID dell'indexer è obbligatorio.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "Il nome dell'indexer non può essere vuoto.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Il plugin dell'indexer dichiara più di un campo URL di connessione.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "Il provider dell'indexer non dichiara una famiglia di protocolli supportata.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Questo tipo di provider di indexer non è supportato.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "Il provider dell'indexer non è disponibile.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "L'indexer ha rifiutato la richiesta.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Le impostazioni dell'indexer sono cambiate durante la convalida; ricarica e ripeti il test.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "Non hai accesso a questa libreria.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Gli indexer figli gestiti non possono essere sincronizzati direttamente.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Gli indexer figli gestiti sono controllati dalla sincronizzazione del padre.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Gli indexer figli gestiti sono controllati dalla sincronizzazione del padre e non possono essere modificati direttamente.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "L'indexer figlio gestito richiede una chiave figlio.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "L'indexer figlio gestito richiede un padre.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "Il piano dei figli gestiti elenca la stessa chiave figlio più di una volta.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Ogni voce di indexer figlio gestito richiede una chiave figlio.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Un figlio gestito richiede un nome.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Un figlio gestito richiede un tipo di provider.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "L'instradamento dei figli gestiti elenca lo stesso ambito più di una volta.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Un ambito di instradamento dei figli gestiti non è supportato.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Gli indexer gestiti non possono usare un proxy; la risoluzione delle challenge spetta all'applicazione che li gestisce.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "Il candidato all'importazione manuale non è disponibile.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "I file dell'importazione manuale non sono più disponibili.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "La selezione dell'importazione manuale è cambiata; riapri la finestra di importazione.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "Il titolo della selezione dell'importazione manuale non è disponibile.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "La selezione dell'importazione manuale non è disponibile; riapri la finestra di importazione.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Il titolo dell'importazione manuale non corrisponde all'invio di Scryer che ha acquisito questo download.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Un client di download mappato non esiste più.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Il numero massimo di query al minuto deve essere almeno 1, oppure vuoto per nessun limite.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Il numero massimo di query al minuto si imposta su ogni indexer gestito, non sull'indexer che li sincronizza.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "È stato raggiunto il limite mensile di richieste configurato localmente per questo indexer.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "È stato raggiunto il limite mensile di acquisizioni configurato localmente per questo indexer.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Impossibile verificare in modo affidabile l'uso mensile dell'indexer; la richiesta è stata rifiutata.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "I limiti mensili di richieste e acquisizioni devono essere numeri interi positivi, oppure vuoti per nessun limite.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "La soglia minima di seeder non può essere negativa.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "Una voce DNS non è l'indirizzo di un server DNS; la riga `DNS` accetta indirizzi IP.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "Nessun client di gestione degli indexer disponibile per questo tipo di provider.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "Nessun provider di indexer disponibile per questo tipo di provider.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Solo i tunnel SSH accettano una passphrase per la chiave privata.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Solo i proxy tunnel SSH fissano una chiave host.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Solo i tunnel accettano una chiave privata.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Il nuovo tentativo con password richiede un client di download preciso.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "Il plugin ha restituito campi di configurazione non validi.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "La chiave privata deve essere un blocco PEM che inizia con -----BEGIN e termina con -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Questo tipo di provider non supporta la sincronizzazione dei figli gestiti.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Il tipo di provider non può essere vuoto.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Gli indexer di Prowlarr non possono usare risolutori di challenge; la gestione delle challenge spetta a Prowlarr.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Ai padri di gestione di Prowlarr non si può assegnare un profilo di seeding.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "I padri di gestione di Prowlarr non possono essere mappati a un client di download.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "I proxy di questo tipo non usano un protocollo di risoluzione delle challenge.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "L'URL di base del proxy deve includere un host.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "L'URL di base del proxy non è valido. Inserisci un URL completo con uno schema supportato, un host e una porta.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "L'URL di base del proxy è obbligatorio.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "Configurazione del proxy non trovata.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "Il proxy è assegnato a client di download attivi.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "Il proxy è assegnato a indexer attivi.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "La configurazione del proxy è assegnata a uno o più client di download.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "La configurazione del proxy è assegnata a uno o più indexer.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "L'ID della configurazione del proxy è obbligatorio.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "Configurazione del proxy non trovata.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "Le credenziali del proxy non sono valide.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Il proxy è disattivato per questo client di download.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "Il proxy è disattivato per questo indexer.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Devi fornire almeno un campo del proxy.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED":
    "Il nome del proxy è obbligatorio.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "La password del proxy richiede un nome utente.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Il timeout del proxy deve essere compreso tra 1 e 120 secondi.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "L'URL di base del proxy non deve incorporare credenziali; usa i campi nome utente e password.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Il DNS remoto si applica solo ai proxy SOCKS.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Devi fornire almeno un campo del profilo di seeding.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "L'ID del profilo di seeding è obbligatorio.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Profilo di seeding non trovato.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "Il profilo di seeding è ancora assegnato a un indexer o a un client di download.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "I proxy SOCKS4 non trasportano credenziali; usa SOCKS5 per un proxy autenticato.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "L'URL di base del proxy SOCKS4 deve usare socks4 o socks4a.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Gli schemi socks5h:// e socks4a:// risolvono i nomi sul proxy. Usa socks5:// o socks4:// per risolverli in locale.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "L'URL di base del proxy SOCKS5 deve usare socks5 o socks5h.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "Impossibile leggere la chiave privata SSH.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "I tunnel SSH non accettano password; usa una chiave privata Ed25519 o ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "I tunnel SSH richiedono una chiave privata Ed25519 o ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "I tunnel SSH richiedono un nome utente.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "L'URL di base del tunnel SSH deve usare ssh.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Il protocollo del proxy salvato non corrisponde al suo provider.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "L'URL di test deve usare HTTP o HTTPS e non contenere credenziali.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Questo download monitorato è occupato in un'elaborazione.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "Download monitorato non trovato.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Si può ignorare solo un download la cui importazione è bloccata o non riuscita.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "L'MTU del tunnel è fuori dall'intervallo consentito.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "L'indirizzo dell'interfaccia WireGuard non è valido.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "I tunnel WireGuard richiedono almeno un indirizzo di interfaccia; copia la riga `Address` dalla configurazione WireGuard (ad esempio `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "L'URL di base di WireGuard deve usare wireguard.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Solo i tunnel WireGuard accettano chiave pubblica del peer, chiave precondivisa, indirizzi del tunnel, server DNS, MTU o keepalive.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "Le chiavi WireGuard non sono valide.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "I tunnel WireGuard si autenticano con chiavi, non con nome utente o password.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "I tunnel WireGuard non hanno una chiave host da reimpostare.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "I tunnel WireGuard richiedono la chiave pubblica del peer dalla sezione `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "I tunnel WireGuard richiedono una chiave privata; le chiavi WireGuard sono 32 byte in base64, esattamente come le stampa `wg genkey` (44 caratteri che terminano con `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "I job di acquisizione delle release devono essere avviati dalla mutation di acquisizione.",
  "error.reason.JOB_TASK_FAILED":
    "L'attività in background richiesta non è riuscita.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "I job di ricerca di acquisizione devono essere avviati dalla mutation di ricerca di acquisizione.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "Non hai il permesso di eseguire questa azione.",
  "error.reason.JOB_ALREADY_RUNNING": "Questo job è già in esecuzione.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "I job di aggiornamento dell'applicazione devono essere avviati dalla mutation di aggiornamento dell'applicazione.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "La codifica delle immagini è in fase di arresto.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "L'aggiornamento della libreria in background è temporaneamente disattivato.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "L'esecuzione del job personalizzato non indica uno script.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "L'esecuzione di un job personalizzato richiede l'ID dello script pianificato da eseguire.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "L'aggiornamento incrementale di Scopri richiede una generazione attiva.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "L'aggiornamento incrementale di Scopri richiede un'impronta precedente.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "Lo svuotamento del cestino è già in corso.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Il calcolo retroattivo degli hash completi è in fase di arresto.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "Non hai accesso a questa libreria.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "I job di eliminazione della libreria devono essere avviati eliminando la libreria.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Le operazioni di posizione devono essere avviate dalla mutation delle operazioni di posizione.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "Le importazioni partono quando un download termina o quando un’importazione manuale viene messa in coda.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "Questo passaggio parte quando lo avvia il suo servizio in background.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "Questo job si avvia dalla propria schermata, non dall'elenco dei job.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "I job di eliminazione dei file multimediali devono essere avviati dalla mutation di eliminazione dei file multimediali.",
  "error.reason.JOB_NO_LIBRARIES":
    "Questo job non ha librerie su cui essere eseguito.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Questo job può essere eseguito solo secondo la sua pianificazione configurata.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Ripristino di questa voce del cestino rifiutato perché il suo percorso originale è fuori dalle radici della libreria.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "I lotti del cestino non possono includere lo stesso elemento più di una volta.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "I lotti del cestino sono limitati a 250 elementi.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Seleziona almeno un elemento del cestino.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND": "Voce del cestino non trovata.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "È già in corso un'operazione per questa voce del cestino.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "I job di svuotamento del cestino devono essere avviati dalla mutation del cestino.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "È già in corso un ripristino per questa voce del cestino.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "È già in corso un ripristino dal cestino per una delle destinazioni selezionate.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "I job di ripristino dal cestino devono essere avviati dalla mutation di ripristino dal cestino.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "L'anteprima del ripristino dal cestino non è aggiornata; rivedi di nuovo la scelta sul conflitto.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Sostituzione della destinazione del ripristino rifiutata perché non è un file normale.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Sostituzione del file rifiutata perché il cestino non è disponibile.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "La destinazione del ripristino è cambiata dopo la conferma; visualizza l'anteprima e riprova questo elemento.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Questo script pianificato è già in esecuzione.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Questo script pianificato è disattivato.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Questo script pianificato non esiste più.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Script non trovato.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Questo script non è uno script pianificato.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Le voci del cestino selezionate non possono condividere la stessa destinazione di ripristino.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Seleziona file, stagioni o titoli per aggiornarne i punteggi.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Sostituzione della destinazione del ripristino rifiutata perché è un collegamento simbolico.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "I job di eliminazione dei titoli devono essere avviati dalla mutation di eliminazione dei titoli.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "I job di rinomina dei titoli devono essere avviati dalla mutation di rinomina.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "Non hai il permesso di visualizzare il cestino.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Raggiunto il limite di profondità del rilevamento automatico dei titoli.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "La dimensione del lotto deve essere positiva.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "La collezione non appartiene a questo titolo.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Una cartella radice configurata non è valida.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Le librerie predefinite non possono essere eliminate.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Questo tipo di media non ha una libreria predefinita.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Scegli un monitoraggio predefinito supportato da questa libreria.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Eliminazione di una directory tramite un'eliminazione di singolo file rifiutata.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Eliminazione di questo percorso rifiutata perché si trova fuori dalle cartelle radice configurate.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Eliminazione di questo percorso rifiutata perché non ha una directory padre.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Questa libreria è già in fase di eliminazione.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "La cartella di destinazione contiene un confine di titolo indipendente o non risolto.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Ripristino di questo file dal cestino rifiutato perché la destinazione è occupata.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Gruppo facoltativo della cartella degli episodi non valido.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Schema della cartella degli episodi non valido.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "È richiesto almeno un ID di episodio.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Devi selezionare almeno un episodio.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "Sottotitolo esterno non trovato.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Impossibile associare il file dell'importazione in sospeso al film selezionato.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Impossibile collegare il file dell'importazione in sospeso agli episodi selezionati.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "La cartella di destinazione contiene già altre cartelle di titoli; è una cartella di organizzazione, non una cartella del titolo.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "I conflitti di proprietà delle cartelle non possono essere collegati o adottati.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "La cartella collegata richiede una risoluzione esplicita della proprietà prima della scansione.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Il file dell'eliminazione del ciclo di vita è cambiato; è necessaria una nuova valutazione.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "L'impronta dell'eliminazione del ciclo di vita è cambiata.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Le destinazioni dell'eliminazione del ciclo di vita sono cambiate; è necessaria una nuova valutazione.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND": "File multimediale non trovato.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "L'identità del media è in conflitto con la cartella del titolo proposta.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Eliminazione o ripristino di questo file rifiutati perché non è disponibile alcuna radice multimediale configurata.",
  "error.reason.LIBRARY_NAME_REQUIRED":
    "Il nome della libreria è obbligatorio.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Nessuna cartella radice configurata è disponibile per un'eliminazione sicura.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Questo titolo ha dei file, quindi la sua numerazione nella libreria cambia solo insieme alla rinomina che li sposta.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Questa importazione in sospeso non è in attesa della scelta della numerazione della libreria.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Alcuni file non possono essere spostati con la nuova numerazione, quindi non è stata cambiata.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "Impossibile salvare la disposizione degli episodi per questa numerazione, quindi la numerazione e i file sono rimasti invariati.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "La numerazione è stata cambiata, ma non è stato possibile salvare la sua disposizione degli episodi né ripristinare la numerazione precedente. Nessun file è stato spostato.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Uno o più episodi selezionati non appartengono al titolo di destinazione.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Solo i sottotitoli scaricati da un provider possono essere aggiunti alla lista di blocco.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "La cartella di proprietà non è disponibile.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "Il percorso non può uscire dalla sua radice.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "Il percorso o il modello di denominazione contiene un componente di percorso non valido; usa solo componenti relativi e non vuoti diversi da . e ..",
  "error.reason.LIBRARY_PATH_INVALID": "Il percorso deve essere assoluto.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY":
    "Il percorso della libreria non è una directory.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Eliminazione o ripristino di questo percorso rifiutati perché si trova fuori dalle radici multimediali configurate.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Questa importazione in sospeso è già in fase di risoluzione.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "La directory dell'importazione in sospeso non contiene file da associare.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "L'importazione in sospeso non ha un titolo noto.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Il file dell'importazione in sospeso non è disponibile.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "L'ID dell'importazione in sospeso è obbligatorio.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Troppe importazioni in sospeso da ignorare in una volta.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "Importazione in sospeso non trovata.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Il percorso dell'importazione in sospeso è una cartella, non un file, quindi non può essere collegato a episodi; il suo collegamento obsoleto al titolo è stato rimosso, quindi ricarica le importazioni in sospeso e associa di nuovo la cartella a un titolo.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Il percorso dell'importazione in sospeso manca o non è valido.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Il percorso dell'importazione in sospeso non è un file.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Il percorso dell'importazione in sospeso non è un file né una directory.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "Il percorso dell'importazione in sospeso non ha una cartella padre.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Il percorso dell'importazione in sospeso non è disponibile.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "L'importazione in sospeso richiede un collegamento esplicito agli episodi.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "Il percorso del media registrato non ha una cartella.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Il percorso del media registrato si trova fuori dalla cartella del suo titolo.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Il percorso del sottotitolo registrato si trova fuori dalla cartella del suo titolo.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Spostamento di questo file nel cestino rifiutato perché il percorso del cestino non è sicuro.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "L'ID della voce del cestino non è un ID opaco valido.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Eliminazione o ripristino di questo file rifiutati perché non è un file normale.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "La rinomina è disattivata per questo tipo di media.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "È già in corso una rinomina per questo titolo.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "Le cartelle dei titoli selezionate si sovrappongono.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "Il percorso di rinomina proposto si trova fuori dalla radice della sua libreria.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "I file sono cambiati dopo l'anteprima della rinomina. Genera di nuovo l'anteprima.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "Il tipo richiesto non corrisponde al tipo del titolo.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "Libreria non trovata.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "Nessuna radice di libreria configurata per questo tipo di media.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Questa radice è già usata da un'altra libreria.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Questa radice di libreria non può essere usata.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Le radici devono essere univoche all'interno di una libreria.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "La stessa radice è elencata due volte. Mantieni una sola voce per ogni radice.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "Le radici confermate per la rimozione non corrispondono più al salvataggio. Ricarica la libreria e riprova.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Questo salvataggio rimuoverebbe radici non confermate. Ricarica la libreria e rivedi le radici prima di salvare.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Questa cartella è già una radice di questa libreria. Mantieni la radice esistente invece di aggiungerla di nuovo.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Le librerie richiedono almeno una cartella radice.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Un titolo sotto una radice in rimozione è occupato da uno spostamento o da un'eliminazione. Riprova al termine.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "È già in corso una scansione della libreria.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "La sessione di scansione della libreria non può essere annullata.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "La cartella non è un confine di titolo valido per la scansione.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "Sessione di scansione della libreria non trovata.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "La scansione della libreria non è supportata per questo tipo.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "L'eliminazione basata su criteri con ambito non può rimuovere directory.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "La cartella selezionata è una cartella di organizzazione o ha una struttura di titoli mista; seleziona la cartella del titolo che contiene i suoi media.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Eliminazione o ripristino di questo file rifiutati perché è un collegamento simbolico.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "Il modello di denominazione contiene una parentesi graffa non chiusa.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "Il modello di denominazione deve includere un token di identità.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "Il gruppo facoltativo del modello non è valido.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED":
    "Il modello di rinomina è obbligatorio.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "Il modello di denominazione usa un token non supportato.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "Il titolo esiste già in questa libreria.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "La directory del titolo non è una directory.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "La cartella del titolo si sovrappone a un altro titolo; eliminazione dei media rifiutata.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "È richiesta un'identità del titolo.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "ID del titolo duplicato nella richiesta di rinomina.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "La scansione della libreria per titolo è supportata solo per i titoli a episodi.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "Il titolo non possiede alcuna cartella.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "Il titolo non ha media registrati.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "Per la rinomina è richiesto almeno un titolo.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Token della cartella degli episodi non chiuso.",
  "error.reason.LIST_ACCOUNT_DISABLED": "L'account è disattivato.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "Collegamento dell'account della lista non trovato.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "Account della lista non trovato.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Per aggiungere e cercare serve il permesso di gestione dei titoli.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Impossibile avviare il collegamento dell'account.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Per modificare cosa succede all'uscita serve il permesso di gestione dei titoli.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND":
    "Esclusione della lista non trovata.",
  "error.reason.LIST_OWNER_DISABLED":
    "Il proprietario della lista è disattivato.",
  "error.reason.LIST_OWNER_NOT_FOUND": "Proprietario della lista non trovato.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Le liste personali non sono consentite per questo membro.",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "Provider della lista non trovato.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "L'account di questo elenco è cambiato durante la richiesta. Aggiorna la pagina e riprova.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "Sottoscrizione alla lista non trovata.",
  "error.reason.LIST_TITLE_NOT_FOUND": "Titolo non trovato.",
  "error.reason.LIST_USER_NOT_FOUND": "Utente non trovato.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "Il catalogo non può mappare un file fuori dalla cartella registrata del titolo. Correggi prima la mappatura della sua cartella.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "Il percorso nel catalogo per questo titolo è ambiguo. Correggi la mappatura della sua cartella prima di spostarlo.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "Il piano confermato non contiene istruzioni per questo titolo.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Impossibile confrontare i file. Verifica che siano leggibili e riprova; l'origine è stata conservata.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "La destinazione è cambiata durante il confronto. L'origine è stata conservata; riprova quando i file non cambiano più.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "La copia nella destinazione non contiene più il contenuto che questo spostamento aveva verificato identico all'origine. L'origine è stata conservata; riprova per confrontare di nuovo i file.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "La destinazione non ha spazio libero sufficiente per questo file. L'origine è stata conservata; libera spazio e riprova.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "Il percorso di preparazione nella destinazione è occupato da un file non scritto da questo spostamento. Entrambi i file sono stati conservati; sposta o rimuovi quel file e riprova.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer non ha il permesso di scrivere questo file nella destinazione. L'origine è stata conservata; controlla i permessi della cartella e riprova.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Scegli una libreria o una radice di destinazione.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "Titolo di destinazione non trovato.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Un percorso esistente non è un file normale. Risolvi il percorso in conflitto e riprova; l'origine è stata conservata.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Un file è cambiato prima della pulizia dell'origine. L'origine è stata conservata; riprova per confrontarlo di nuovo.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Un file è cambiato durante il confronto. L'origine è stata conservata; riprova quando i file non cambiano più.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "Il file è cambiato durante il calcolo dell'hash.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "La cartella è già di proprietà di un altro titolo; scegli di scambiarla o di prenderne il controllo.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "La cartella non si trova all'interno di una radice di questa libreria.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "La cartella non è di proprietà di un altro titolo, quindi questa risoluzione non si applica.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "La cartella è una radice della libreria, non una cartella del titolo.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED":
    "Il percorso della cartella è obbligatorio.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Il calcolo retroattivo degli hash completi è già in corso.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Calcolo retroattivo degli hash completi annullato.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "Libreria non trovata.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "Radice della libreria non trovata.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "L'unione di questi titoli è bloccata.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "L'unione non ha una mappatura delle identità valida.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Più di un record del catalogo punterebbe allo stesso percorso. Risolvi quel conflitto nel catalogo prima di confermare lo spostamento manuale.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "Operazione di posizione non trovata.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Le librerie di origine dell'operazione di posizione non sono disponibili.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Questa operazione di posizione è ancora in corso; annullala o attendi prima che si fermi.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Un'operazione di posizione è attualmente proprietaria di questi elementi.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "La cartella non deve contenere componenti . o ..",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Percorso non trovato.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "La cartella selezionata si risolve fuori dalla radice della sua libreria.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "La cartella registrata del titolo è una radice della libreria, non una cartella da scambiare; prendi invece il controllo della cartella.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING":
    "Il recupero è già in corso.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "Il recupero è già stato confermato; una ricevuta mancante non può autorizzare un'altra copia.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Raggiunto il limite di rilevamento dei contenuti.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Nessuna delle cartelle superiori della destinazione di ripristino esiste.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "La destinazione del recupero non è una cartella del titolo valida.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "La destinazione è cambiata durante il rilevamento dei contenuti.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "Impossibile rivendicare la destinazione; file originali e preparati conservati.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "Il contenuto della destinazione non corrisponde; entrambi i file conservati.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Più file nella destinazione corrispondono all'hash dell'origine mancante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Nessun file di destinazione corrisponde all'hash del contenuto completo dell'origine mancante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Più di un file nella destinazione ha il nome e la dimensione dell'origine mancante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Nessun file nella destinazione ha il nome e la dimensione dell'origine mancante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Superato il limite dell'inventario della destinazione generata.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Il piano di ripristino non ha una destinazione.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "La destinazione si trova fuori dalla libreria del titolo.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Un altro titolo possiede una cartella di destinazione sovrapposta.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "La cartella padre della destinazione del recupero non è una directory.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "La destinazione non ha una cartella padre.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Le destinazioni dei file di recupero entrano in conflitto o escono dalla cartella del titolo.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Una destinazione è già associata a un altro record multimediale.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Nessuna radice di destinazione verificata.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "Nessuna destinazione verificata.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "La destinazione generata contiene contenuti non correlati; la proprietà resta non risolta.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "Il recupero non segue percorsi con segmenti punto.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "L'identità nel file system non è disponibile.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "L'identità nel file system non è supportata.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Il file di recupero non è nel piano salvato.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Un altro titolo traccia un file di origine o di destinazione.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Raggiunto il limite di rilevamento delle cartelle; nessuna riparazione automatica.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Più cartelle identificano questo titolo.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "L'identità esatta della cartella è cambiata; la proprietà resta non risolta.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Nessun media o cartella con ID esatto stabilisce la proprietà.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "L'identità della cartella tracciata contraddice il titolo.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED":
    "Hash completo mancante.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "La destinazione generata non è la cartella registrata di questo recupero.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "La destinazione generata non è una directory.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "La destinazione generata esiste già senza prove di proprietà.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Le prove sull'identità della cartella sono in conflitto.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Il file sidecar di identità non è supportato o è troppo grande.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "Il recupero richiede una copia indipendente nella destinazione, non un hardlink.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Il media non si trova sciolto nella cartella antenata danneggiata.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "Il media non ha una cartella padre.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "Il recupero richiede un percorso assoluto nativo del file system.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "La proprietà del titolo è cambiata; gli originali sono conservati.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Il percorso di recupero non è disponibile.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "Piano di recupero non trovato.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Piano di recupero non supportato.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "La destinazione del recupero si sovrappone all'archivio del cestino configurato.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "Il recupero richiede un file normale.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "Il recupero non segue i reparse point.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Le radici della libreria sono cambiate; il recupero richiede un nuovo piano.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "La libreria del titolo non ha radici configurate.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "La proprietà del titolo non è un caso di radice danneggiata.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "La radice della libreria per questo ripristino non è più configurata.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "Radice selezionata non trovata.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "La radice selezionata non si trova sotto la cartella antenata danneggiata.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Mancano sia l'origine sia la destinazione.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "L'origine è cambiata durante la verifica.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "L'origine mancante non ha una prova del contenuto completo.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "Il nome del file di origine non è disponibile.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "L'origine mancante non ha un hash completo attestato.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "L'origine tracciata non si trova né nella cartella verificata né sciolta nella cartella antenata danneggiata.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "La cartella padre dell'origine non è disponibile.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "Il recupero non segue i collegamenti simbolici.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "Il titolo è cambiato durante il recupero; mappature originali conservate.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "Titolo non trovato.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "I media tracciati sono cambiati; gli originali sono conservati.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "Impossibile trasferire il file multimediale correlato. I suoi file associati sono stati conservati.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "Il trasferimento dei media correlati è stato interrotto. L'origine è stata conservata.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "Uno spostamento di radice riguarda una sola libreria; scegli una libreria di destinazione per una selezione che ne comprende diverse.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Scegli un nuovo percorso per questa radice.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Questa cartella radice non è una radice configurata della libreria.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "La cartella selezionata si sovrappone alla cartella di un altro titolo; nessuna proprietà è stata modificata.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "Questa selezione non contiene nulla da spostare.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "Una pulizia ha messo da parte l'origine per distinguerla dalla sua copia, e non è stato possibile riportarla al suo nome. Viene conservata dove è stata messa da parte e non è stato rimosso nulla.",
  "error.setAsideSourceKeptNamed":
    "Una pulizia ha messo da parte l'origine per distinguerla dalla sua copia, e non è stato possibile riportarla al suo nome. Viene conservata in {{leftBehindPath}} e non è stato rimosso nulla.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "L'origine è cambiata prima della pulizia; è stata conservata.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "L'origine è cambiata durante il posizionamento del file.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "L'origine è cambiata durante il trasferimento. È stata conservata; riprova quando il file non cambia più.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "L'origine o la destinazione sono cambiate prima della pulizia.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "Origine e destinazione hanno lo stesso percorso.",
  "error.reason.LOCATION_STALE_PLAN":
    "Il piano è cambiato. Visualizzane di nuovo l'anteprima.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Questo titolo non possiede alcuna cartella da scambiare; prendi invece il controllo della cartella.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Seleziona almeno un titolo da spostare.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "Il file trasferito deve essere verificato di nuovo prima che la sua voce nel catalogo possa essere aggiornata.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "Il file trasferito non ha completato la verifica. La sua voce nel catalogo è rimasta invariata.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "Un collegamento creato nella destinazione non ha potuto essere verificato come l'origine e non è stato possibile rimuoverlo, quindi è ancora lì. L'origine è stata conservata; controlla quel percorso prima di riprovare.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "Verifica del file trasferito non riuscita.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "La destinazione non ha superato la verifica.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Questa regola ha già eseguito azioni sulla tua libreria, ed eliminarla cancellerebbe la traccia di ciò che ha fatto. Impostala invece su Disattivata: la regola si ferma subito e la sua cronologia viene conservata.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Copertura dei file del ciclo di vita ambigua.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "Il numero di candidati è cambiato. Controlla il numero attuale prima di attivare.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "L'eliminazione di un elemento figlio richiede un episodio o una stagione.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Questa regola sta tracciando dei titoli, ed eliminarla li perderebbe senza lasciare traccia. Impostala invece su Disattivata o rimuovi prima i candidati.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles ha un prerequisito Unmonitor non compatibile.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles richiede un passaggio Unmonitor precedente.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "Esclusione del ciclo di vita non trovata.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Un campo obbligatorio è vuoto.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "La proprietà dei file del ciclo di vita è cambiata.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "I file di destinazione del ciclo di vita sono cambiati; è necessaria un'altra valutazione.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "Il periodo di tolleranza deve essere di zero o più giorni.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "Il periodo di tolleranza deve essere al massimo di 3650 giorni (dieci anni).",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "I titoli di film non hanno un inventario di episodi.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Questa regola legge dati su persone specifiche, quindi per salvarla serve il permesso di gestire i permessi. Chiedi a un amministratore di salvarla oppure riscrivi la regola senza quei dati.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "L'anteprima accetta al massimo 50 titoli.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "L'anteprima richiede da uno a cinquanta soggetti.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Il soggetto dell'anteprima manca, è fuori dalle librerie della regola o non appartiene ai titoli e all'ambito selezionati.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "La regola è cambiata durante la conferma; rivedila prima di attivare l'eliminazione.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "La configurazione della regola deve essere rivista prima di attivare l'eliminazione; riapri la conferma.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "Valutazione della regola non riuscita.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "Compilazione della regola del ciclo di vita non riuscita.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "Set di regole del ciclo di vita non trovato.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Questa regola è inclusa in Scryer e non può essere modificata. Puoi visualizzarla e cambiarne lo stato.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Questa regola è inclusa in Scryer e non può essere eliminata. Impostala invece su Disattivata.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Questa regola è inclusa in Scryer e non può essere rinominata.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "Il sorgente della regola del ciclo di vita non è valido.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "L'azione di questa regola non cambia mai nulla, quindi può essere eseguita solo come simulazione.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "Convalida della regola non riuscita.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "I parametri del passaggio della sequenza del ciclo di vita non sono validi.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "L'ID del soggetto del ciclo di vita è obbligatorio.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Tipo di soggetto del ciclo di vita non valido.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "Il soggetto del ciclo di vita non è stato trovato o non appartiene più a questo titolo.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "L'identità del candidato alla rimozione dal monitoraggio del ciclo di vita non corrisponde al suo titolo.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "Il risultato dell'analisi del media non è valido.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Il numero di worker per le immagini deve essere due o quattro.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "Il codificatore JPEG in cache ha restituito un AVIF non valido.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "L'immagine in cache non è un JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Impossibile decodificare il JPEG in cache.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Dimensione del JPEG in cache o larghezza di destinazione non valida.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Tipo di JPEG in cache non supportato.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "Il JPEG in cache supera il limite di dimensione dell'origine.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "L'estensione della riserva deve essere nel futuro.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "L'estensione della riserva deve allungare una concessione a termine attiva.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND":
    "Impossibile trovare la collezione.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Devi fornire almeno un campo della collezione.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "Impossibile trovare la libreria di destinazione.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "L'analisi del disco richiede una revisione prima che gli episodi possano essere resi disponibili.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Le mappature degli episodi del disco richiedono un'immagine ISO.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Mappatura degli episodi del disco duplicata.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Mappatura degli episodi del disco non valida o incompleta.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Superato il limite di mappature degli episodi del disco.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "L'episodio del disco appartiene a un titolo diverso o non esiste più.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "La selezione del disco richiede un'immagine ISO.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "La durata di un titolo del disco non è plausibile per l'episodio a cui è mappato.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Ogni episodio e ogni titolo di riproduzione distinto possono comparire in una sola mappatura.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Le mappature degli episodi richiedono un titolo di serie.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "Impossibile trovare l'episodio.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Devi fornire almeno un campo dell'episodio.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Gli ID esterni sono già associati a più titoli.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "Impossibile trovare la libreria del tipo.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "File multimediale non trovato.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "La proprietà del file multimediale è cambiata.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED":
    "Impossibile decodificare l'immagine.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Le dimensioni dell'immagine devono essere diverse da zero.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Questa immagine ha più pixel di quelli consentiti per le immagini.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Impossibile rilevare il formato dell'immagine.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Formato dell'immagine non supportato.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "L'immagine non contiene titoli del disco riconosciuti.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "I byte della risposta del proxy immagini non corrispondono al tipo di contenuto dell'immagine.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Tipo di contenuto del proxy immagini non supportato.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "La risposta del proxy immagini è troppo grande.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Origine del proxy immagini non approvata.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "L'origine dell'immagine non ha superato la convalida dell'URL HTTP pubblico.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "Impossibile trovare la libreria.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Il percorso della libreria deve essere una directory.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE":
    "Errore del percorso della libreria.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Questa radice della libreria è già configurata.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "Impossibile trovare la radice della libreria.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Questa cartella è già una radice di questa libreria. Mantieni la radice esistente invece di aggiungerla di nuovo.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "Il percorso di una radice della libreria non può essere vuoto.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "La radice della libreria non può essere rimossa finché ci sono titoli che vi fanno riferimento.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "La riserva del ciclo di vita non è più attiva.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND":
    "Impossibile trovare l'account della lista.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "Impossibile trovare l'esclusione della lista.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "Manca la selezione del film della lista.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "Impossibile trovare la sottoscrizione alla lista.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "Impossibile trovare l'operazione di posizione.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Un titolo del disco mappato ha un'analisi incompleta o non supportata.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Un titolo del disco mappato non ha una durata accertata.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Un titolo del disco mappato non esiste più; rivedi la mappatura.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "L'episodio mappato non appartiene a questo titolo.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Mappa ogni titolo completo del disco a un solo episodio; gli episodi combinati richiedono titoli di riproduzione creati separatamente.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "Sono consentite al massimo 16 lingue di ricerca.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "Il film selezionato non ha un'identità supportata.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "La diagnostica nativa non è compilata in questo target.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Identità numerica del titolo del disco non valida.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "Impossibile risolvere l'importazione in sospeso per il titolo.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "L'ID della connessione della mappatura di riproduzione non corrisponde alla destinazione di salvataggio.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Recupero annullato prima della conferma nel catalogo; mappature originali conservate.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Superato il limite di prove del catalogo per il recupero; nessuna modifica apportata.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "L'identità del recupero è cambiata.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "I media sono cambiati durante il recupero.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "Il recupero non può essere ripianificato nel suo stato attuale.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Operazione di recupero non valida.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "Impossibile trovare l'operazione di recupero.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "Il piano di recupero è cambiato o resta non risolto.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING": "Radice di recupero mancante.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Superato il limite di prove della preparazione del recupero.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "Impossibile trovare il titolo del recupero.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "Il recupero richiede ricevute di verifica completa corrispondenti.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "Il file di recupero non ha una ricevuta di verifica persistente.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Il percorso del media registrato è cambiato prima dell'ispezione.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Per le azioni di spostamento è obbligatorio il percorso di destinazione della rinomina.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "Impossibile accertare il titolo del disco richiesto; controlla lo stato della sua ispezione.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "Il titolo del disco richiesto non esiste.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "Il monitoraggio avanzato è valido solo per i titoli di serie e anime.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "Il titolo della richiesta è cambiato durante l'approvazione; riprova.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Il nome del profilo qualità approvato è obbligatorio.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Il profilo qualità approvato è obbligatorio.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "L'estensione della riserva deve prolungare nel futuro una concessione a termine.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Questa richiesta di media non è tua.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Gli ID esterni corrispondono a più titoli.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED":
    "L'ID della richiesta di media è obbligatorio.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Il tipo della libreria non corrisponde al tipo del media richiesto.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND": "Libreria non trovata.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "Riserva del ciclo di vita non trovata.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "L'approvazione di un film di una lista deve mantenere il film selezionato.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "La richiesta di un film di una lista deve mantenere il film selezionato.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Le richieste di media devono includere un identificatore SMG ricercabile.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "Il monitoraggio avanzato richiede almeno una stagione o un film della serie.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG non ha restituito metadati per questo film.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Solo una richiesta di media archiviata può essere riaperta.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "Impossibile trovare la richiesta.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING":
    "La richiesta non è più in sospeso.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "La richiesta di media non è più in sospeso.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Solo una richiesta di media archiviata può essere riaperta.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "L'ID del profilo qualità è obbligatorio.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Il profilo qualità selezionato è sconosciuto.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "È richiesto un motivo per il rilascio.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "Il profilo qualità richiesto non è consentito per questa libreria.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "Il tipo di monitoraggio della richiesta non è supportato.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "Il titolo della richiesta è obbligatorio.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "Richiesta di media non trovata.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "La richiesta di media non è più in sospeso.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "Il titolo esiste già nella libreria di destinazione.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "Il titolo è in fase di modifica; riprova l'approvazione.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "Il titolo è cambiato durante l'approvazione; riprova.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "Titolo non trovato.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "La dimensione del lotto deve essere maggiore di 0.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Una lingua di ricerca è sconosciuta; scegli una lingua offerta dal selettore delle lingue di ricerca.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED":
    "La radice selezionata è cambiata.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "Impossibile trovare il collegamento del film della serie.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Gli account si possono scegliere solo da un server Jellyfin o Emby; gli account Plex si collegano accedendo con Plex.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "L'URL di base del media server deve essere un URL HTTP o HTTPS.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "L'URL di base del media server non deve includere una query o un frammento.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "L'URL di base del media server è obbligatorio.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Sono obbligatori sia il nome utente sia la password dell'amministratore Emby.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Sono obbligatori sia il nome utente sia la password dell'amministratore Jellyfin.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "Impossibile cambiare provider per una connessione con account collegati.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Per cambiare l'URL di un server Emby serve una chiave API salvata.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Scegli una chiave API di Emby oppure le credenziali di un amministratore locale, non entrambe.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Scegli una chiave API di Jellyfin oppure le credenziali di accesso dell'amministratore Jellyfin, non entrambe.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "L'ID della connessione al media server è obbligatorio.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Impossibile trovare la connessione al server.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "La connessione al media server è usata da account collegati; disattivala invece di eliminarla.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "La connessione al media server è usata da canali di notifica; disattivala invece di eliminarla.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Rileva e seleziona un server Plex prima di attivare l'accesso, il collegamento o l'aggiunta automatica.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "La chiave API di Emby è obbligatoria.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND": "Avatar Emby non trovato.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "La connessione Emby non ha un'identità del server verificata.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "La connessione Emby richiede una chiave API di integrazione verificata.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Il test della connessione Emby richiede una chiave API di integrazione salvata.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "La configurazione di Emby Connect non accetta una chiave API incollata né le credenziali di un amministratore locale.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "L'accesso con Emby Connect richiede un'identità del server verificata.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "La password di Emby Connect è obbligatoria.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "L'accesso con Emby Connect è disattivato per questa connessione.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Il test di Emby Connect richiede una connessione Emby.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Il nome utente o l'email di Emby Connect è obbligatorio.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "L'identità del server Emby non corrisponde alla connessione salvata.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "L'elenco degli utenti Emby richiede una connessione Emby.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "L'elenco degli utenti Emby richiede una chiave API di integrazione salvata.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Una connessione Emby attiva deve mantenere una chiave API verificata.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "Episodio non trovato.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "L'URL esterno del media server non deve includere credenziali.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "L'URL esterno del media server deve essere un URL HTTP o HTTPS.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "L'URL esterno del media server non deve includere una query o un frammento.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "L'elenco degli utenti Jellyfin richiede una connessione Jellyfin.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "L'elenco degli utenti Jellyfin richiede una chiave API salvata; salva una chiave API per caricare gli utenti Jellyfin.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "La configurazione locale di Emby non accetta credenziali Emby Connect.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Le mappature dei percorsi del media server devono avere percorsi di origine univoci.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "L'account Plex non ha accesso al server selezionato.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex non ha restituito alcun server accessibile per quell'account.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "L'identità del server Emby Connect selezionato non corrisponde al server raggiungibile.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Il server Plex selezionato non è stato restituito dal rilevamento di Plex.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Seleziona un server Emby Connect.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Seleziona un server Plex prima di salvare questa connessione.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Accedi con Plex prima di selezionare un server Plex.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Accedi con Plex per testare questa connessione.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "L'origine del media è cambiata durante l'ispezione.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "L'origine del media o la selezione è cambiata durante l'ispezione; aggiorna e riprova.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "L'origine del media o la selezione è cambiata durante la mappatura; aggiorna e riprova.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Non è possibile cambiare il tipo di un titolo, perché i titoli non possono spostarsi tra librerie.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Tipo di contenuto dell'immagine del titolo non supportato.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "L'host dell'immagine del titolo non è un provider di immagini approvato.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "I reindirizzamenti delle immagini dei titoli non sono consentiti.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "L'immagine del titolo supera la dimensione massima consentita.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "L'URL dell'immagine del titolo non deve includere credenziali.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "L'URL dell'immagine del titolo non può essere vuoto.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "L'URL dell'immagine del titolo deve includere un host.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID":
    "URL dell'immagine del titolo non valido.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "L'URL dell'immagine del titolo deve usare http o https.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "I titoli selezionati non possono essere uniti.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY":
    "Il nome del titolo non può essere vuoto.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "Lo slug del titolo corrisponde a più titoli.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "Il titolo ha raggiunto il limite di tag.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND":
    "Impossibile trovare il tag del titolo.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Devi fornire almeno un campo del titolo.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Un trasferimento richiede sia una libreria sia una radice di destinazione.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "Nessun flusso video trovato nel media selezionato.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "I canali di notifica non possono fare riferimento a connessioni ai media server.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "Il canale di notifica è disattivato.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "Il provider della connessione al media server del canale di notifica non corrisponde al tipo di canale.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "Il nome del canale non può essere vuoto.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND":
    "Impossibile trovare il canale.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID":
    "Tipo di canale non valido.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "La configurazione delle notifiche deve essere un oggetto JSON.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "Non è possibile iscriversi a questo tipo di evento di notifica.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Tipo di evento di notifica sconosciuto.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "La connessione al media server è disattivata.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Connessione al media server non trovata.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "I provider di notifiche dei media server devono essere indirizzati tramite le connessioni ai media server.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Le destinazioni delle notifiche dei media server devono essere gestite in Media server.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "Il provider del media server non è valido.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "L'URL di base del media server Plex non è valido.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Nessun plugin di notifica installato supporta questo tipo di canale.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Questo provider di notifiche non supporta uno degli eventi selezionati.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Questo provider di notifiche non supporta le notifiche di prova.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "A questo provider di notifiche manca un'impostazione obbligatoria.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Questo provider di notifiche non è disponibile.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "Impossibile trovare la sottoscrizione.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "La destinazione della sottoscrizione alle notifiche è obbligatoria.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Per questo tipo di destinazione è obbligatorio un ID di destinazione della notifica.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Tipo di destinazione della notifica non valido.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Il tipo di destinazione della notifica è obbligatorio quando viene fornito un ID di destinazione.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Il codice di autorizzazione senza autenticazione non è più consentito.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "L'aggiornamento dell'autorizzazione senza autenticazione non è più consentito.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "Il vincolo del codice di autorizzazione non corrisponde.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "Il codice di autorizzazione è scaduto o è già stato usato.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "Il codice di autorizzazione non è valido.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "La sessione del codice di autorizzazione non è più valida.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "Il codice di autorizzazione non è più valido.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Il client OAuth è disattivato o non disponibile.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "Il nome visualizzato del client OAuth è obbligatorio.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "Il nome visualizzato del client OAuth non deve superare i 120 caratteri.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "Impossibile trovare il client OAuth.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Client OAuth sconosciuto.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "Il parametro code_challenge deve essere un valore S256 base64url valido.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "Il parametro code_challenge_method deve essere S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "Il parametro code_verifier deve contenere da 43 a 128 caratteri non riservati secondo RFC 7636.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Gli URI di reindirizzamento OAuth personalizzati devono essere URL HTTPS assoluti senza credenziali.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "L'autorizzazione OAuth è revocata o non disponibile.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "L'ambito di autorizzazione richiesto non è supportato.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Più di una connessione Jellyfin corrisponde. Scegli una connessione.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "Verifica PKCE non riuscita.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "Gli URI di reindirizzamento OAuth devono essere univoci.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "Il parametro redirect_uri non deve contenere un frammento.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "URI di reindirizzamento OAuth non valido.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Questo redirect_uri non è consentito per questo client OAuth.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "È obbligatorio almeno un URI di reindirizzamento OAuth.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "Il client del refresh token non corrisponde.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "Il refresh token non è valido.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "Il refresh token è stato riutilizzato.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED":
    "Il refresh token è stato revocato.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "La sessione del refresh token non è più valida.",
  "error.reason.OAUTH_TOKEN_MALFORMED":
    "Il token OAuth non è formato correttamente.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS": "L'utente OAuth non esiste più.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "Questo plugin è già installato.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "Il plugin è già alla versione della release selezionata.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Più plugin di estrazione degli archivi attivi supportano questo formato. Disattivane uno in Impostazioni → Plugin.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "Il percorso del plugin di archivio è fuori dalla radice consentita.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "Il percorso del plugin di archivio non è un percorso relativo sicuro.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "L'artefatto del plugin deve includere almeno un digest.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "I reindirizzamenti non sono consentiti per questo artefatto del plugin.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Un reindirizzamento dell'artefatto del plugin non includeva l'intestazione Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Un reindirizzamento dell'artefatto del plugin includeva un'intestazione Location non valida.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Un reindirizzamento dell'artefatto del plugin includeva un URL Location non valido.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Il download dell'artefatto del plugin è stato reindirizzato troppe volte.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "L'artefatto del plugin non è considerato attendibile.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Questo plugin è bloccato su questa versione di Scryer, quindi non può essere testato.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "La decompressione brotli dei plugin non è compilata in questo target.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Questo è un plugin incluso; disinstalla eventuali versioni scaricate che lo sostituiscono prima di caricare una build locale.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Impossibile ripristinare questo plugin integrato perché non è disponibile alcuna definizione inclusa.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Impossibile disinstallare i plugin integrati; disattivali invece.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "Il reindirizzamento del catalogo dei plugin non conteneva alcun artefatto.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "Il valore catalog_version di un reindirizzamento del catalogo dei plugin deve essere maggiore di zero.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "Il reindirizzamento del catalogo dei plugin non ha prodotto un catalogo utilizzabile.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "JSON del reindirizzamento del catalogo dei plugin non valido.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "Il reindirizzamento del catalogo dei plugin deve includere almeno un artefatto.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "Il reindirizzamento del catalogo dei plugin usa uno schema non supportato.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "Il catalogo dei plugin usa uno schema non supportato.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "JSON del catalogo dei plugin v3 non valido.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "La versione del catalogo non è valida.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "La versione del catalogo dei plugin deve essere maggiore di zero.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "Il plugin è cambiato mentre il suo runtime veniva preparato.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Le impostazioni del client di download non sono valide.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "Il livello approvato di una fonte del catalogo della community deve essere verified_community.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Una fonte del catalogo della community deve pubblicare esattamente un plugin.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "La fonte del catalogo della community ha pubblicato un plugin diverso da quello per cui era stata approvata.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Il repository del firmatario della fonte del catalogo della community non corrisponde al repository approvato.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Il repository sorgente della fonte del catalogo della community non corrisponde al repository approvato.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "Il livello di supporto della fonte del catalogo della community non corrisponde al livello approvato.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Una fonte del catalogo della community non deve pubblicare pacchetti di regole.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "Il catalogo dei plugin elenca lo stesso ID di fonte della community più di una volta.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Una fonte del catalogo della community non deve pubblicare fonti della community annidate.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "Il livello di supporto di una fonte della community deve essere verified_community.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "Il descrittore del componente differisce dai metadati salvati.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "Il descrittore del componente inizializzato differisce dai metadati incorporati.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "La sostituzione del componente ha cambiato l'identità del plugin.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "L'aggiornamento del plugin è bloccato dai componenti installati.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Il contenuto decompresso supera la dimensione massima.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "Il limite di dimensione decompressa supera la dimensione massima del buffer di questa piattaforma.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "L'ID del descrittore del plugin scaricato non corrisponde all'ID del registro.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "Manca l'algoritmo del digest.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "Il digest blake3 dell'artefatto del plugin non corrisponde.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID":
    "La stringa del digest non è valida.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "Il valore del digest deve essere esadecimale.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "Manca il valore del digest.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "L'artefatto del plugin non include un digest blake3.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "Il tipo di plugin scaricato non corrisponde a quello previsto dal registro.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "Il tipo di provider del plugin scaricato non corrisponde a quello previsto dal registro.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "La versione SDK del plugin scaricato non corrisponde alla release selezionata.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "La versione del plugin scaricato non corrisponde alla release selezionata.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Un campo obbligatorio è vuoto.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "Manca il proprietario GitHub.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "Il repository GitHub deve includere proprietario e nome del repository.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "URL del repository GitHub non valido.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "Manca il nome del repository GitHub.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "Il catalogo dei plugin elenca lo stesso ID di plugin più di una volta.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "L'host dell'indexer non è consentito per questa istanza.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Versione del pacchetto installato non valida.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "Il descrittore delle impostazioni del plugin installato non è disponibile.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "La versione installata non è valida.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "Il descrittore salvato del plugin non è valido.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "Il provider di liste legge solo le liste del membro stesso e richiede il suo account collegato.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "Il catalogo dei plugin manuali non è in UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "Alla fonte del catalogo dei plugin manuali manca il repository GitHub.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "Al plugin manuale manca il repository sorgente.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "I repository dei plugin manuali devono essere ospitati su github.com.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Un repository di plugin manuale deve pubblicare esattamente una voce di plugin.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "Il repository del plugin manuale non ha release compatibili con l'SDK.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "Il repository del plugin manuale ha pubblicato un plugin da un repository sorgente diverso.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Il nome del file del plugin caricato manualmente è obbligatorio.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Il plugin caricato manualmente deve essere un file .wasm o .wasm.zst.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "Il contenuto del plugin caricato manualmente non è base64 valido.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "Il caricamento manuale di un plugin richiede l'accettazione esplicita dei rischi.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "Al plugin manca il descrittore salvato.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "Al plugin manca l'algoritmo del digest WASM salvato.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "Al plugin manca il valore del digest WASM salvato.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "Al plugin manca il contenuto WASM salvato.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "All'artefatto del plugin manca un digest blake3 utilizzabile.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Un digest deve usare un formato <algoritmo>:<hex> supportato.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "Impossibile risolvere gli endpoint configurati dell'indexer.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "Il profilo del provider Newznab selezionato non è valido.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Questo plugin non è disponibile nel catalogo dei plugin.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "Il plugin non ha più una release compatibile con questa versione di Scryer.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Questo plugin non è più installato.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Il plugin ufficiale NZBgeek non è disponibile per la migrazione dall'indexer integrato.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Il contenuto supera la dimensione massima.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "Il contenuto è troppo grande per convalidarne la dimensione decompressa.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Questo tipo di provider è riservato al codice ufficiale.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "Configurazione del proxy non trovata.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Il proxy è disattivato per questo client di download.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "La dimensione di un artefatto di una release del plugin deve essere maggiore di zero.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Un artefatto di una release del plugin deve includere wasm_digests.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "Una release del plugin ha righe duplicate di variante e codifica dell'artefatto.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "Una release del plugin ha un max_scryer_version non valido.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "Una release del plugin ha un min_scryer_version non valido.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "Una release del plugin ha un min_scryer_version maggiore del suo max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Una release deve includere almeno un artefatto.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "La versione della release del plugin non è valida.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Un plugin elenca la stessa versione di release più di una volta.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "Il plugin richiede la capacità host-process, riservata ai plugin ufficiali.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Manca un'impostazione obbligatoria del plugin.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Questo plugin non è installato.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "Il catalogo dei pacchetti di regole è cambiato durante il download.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "Il pacchetto di regole contiene un ID di regola duplicato.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "Il pacchetto di regole non contiene regole.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "Il pacchetto di regole contiene una regola a cui mancano campi obbligatori.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "Il pacchetto di regole non corrisponde all'ID e alla versione del catalogo.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "Il pacchetto di regole ha un campo obbligatorio vuoto.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "Il catalogo dei plugin elenca lo stesso ID di pacchetto di regole più di una volta.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "Un pacchetto di regole ha un min_scryer_version non valido.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "Pacchetto di regole non trovato.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "Il pacchetto di regole non ha un artefatto compatibile.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Una release di un pacchetto di regole deve includere rule_pack_digests.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "Un pacchetto di regole elenca la stessa versione di release più di una volta.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "L'artefatto selezionato del pacchetto di regole ha una codifica non supportata.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "Il pacchetto di regole usa una versione dello schema non supportata.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Un plugin ha un sdk_constraint non valido.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "L'artefatto selezionato del plugin non ha la dimensione indicata dal catalogo.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "L'artefatto selezionato del plugin è troppo grande per essere convalidato.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "L'artefatto selezionato del plugin ha una codifica non supportata.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Impostazione del plugin sconosciuta.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Valore dell'impostazione del plugin non valido.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "La verifica della firma dei plugin non è compilata in questo target.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "Il repository del firmatario del plugin non corrisponde al suo repository sorgente.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Le impostazioni del provider di sottotitoli devono essere un oggetto JSON.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Al provider di sottotitoli manca un binding host obbligatorio.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "Il percorso di input dei sottotitoli deve indicare un file.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "L'input dei sottotitoli supera il limite di dimensione.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "L'input dei sottotitoli supera il limite di durata.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "Il percorso di sincronizzazione dei sottotitoli deve indicare un file.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "L'output del plugin di sincronizzazione dei sottotitoli non è un file normale.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "L'output del plugin di sincronizzazione dei sottotitoli esce dalla directory di output.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "Il plugin di sincronizzazione dei sottotitoli ha restituito un percorso di output inatteso.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "L'output della sincronizzazione dei sottotitoli supera il limite di dimensione.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Il test della connessione non è supportato per questo tipo di client.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Questo tipo di plugin non è supportato per la preparazione integrata.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Questo tipo di plugin non è supportato per il ripristino integrato.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Questo tipo di plugin non è supportato per la rimozione a runtime.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Questo tipo di plugin non è supportato per l'installazione o l'aggiornamento a runtime.",
  "error.reason.PLUGIN_URL_INVALID":
    "L'URL non è valido; deve usare http o https.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "Il digest usa un algoritmo non supportato.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "L'artefatto WASM del plugin supera il limite di 128 MiB.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "La compressione zstd dei plugin non è compilata in questo target.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "La decompressione zstd dei plugin non è compilata in questo target.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Il download degli artefatti non è supportato da questo client.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "La codifica JPEG in cache non è disponibile.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "La categoria deve essere al massimo di 255 byte senza caratteri di controllo.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "Il rilevamento dell'instradamento del client non è supportato.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "La selezione del titolo del disco non è supportata da questo analizzatore.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "Configurazione dell'indexer non trovata.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Le impostazioni dell'indexer sono cambiate durante la convalida; ricarica e riprova.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Trovati più titoli per la ricerca tramite slug.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT":
    "Seleziona un client di download.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "La diagnostica strutturale non è supportata da questo analizzatore.",
  "error.reason.QUALITY_FILE_NOT_FOUND": "File selezionato non trovato.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "Valutazione del punteggio del file non riuscita; valutazione precedente conservata.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "I dati per il punteggio del file sono cambiati; aggiorna di nuovo.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND": "File multimediale non trovato.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "Titolo non trovato.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "L'aggiornamento del punteggio appartiene a un altro utente.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "La coda di aggiornamento dei punteggi è piena.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "L'utente dell'aggiornamento del punteggio non esiste più.",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "Stagione selezionata non trovata.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Seleziona da 1 a 1000 file, stagioni o titoli.",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "Titolo selezionato non trovato.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "I risultati della ricerca sono scaduti. Cerca di nuovo.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "Impossibile verificare la release selezionata. Cerca di nuovo.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Impossibile creare il motore delle regole delle richieste.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "Un campo obbligatorio è vuoto.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Una concessione deve durare da 1 a 3650 giorni (dieci anni), oppure per sempre.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Il tipo della libreria non corrisponde al tipo del media richiesto.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND": "Libreria non trovata.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "Non puoi leggere la decisione di questa richiesta.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Le richieste di media devono includere identificatori esterni SMG.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "L'ID della richiesta di media è obbligatorio.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "Richiesta di media non trovata.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Questa regola legge dati su persone specifiche, quindi per salvarla serve il permesso di gestire i permessi. Chiedi a un amministratore di salvarla oppure riscrivi la regola senza quei dati.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Una richiesta può avere al massimo 16 tag.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "Valutazione della regola non riuscita.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED":
    "Compilazione della regola non riuscita.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "Convalida della regola non riuscita.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "Libreria di esempio non trovata.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "Richiedente di esempio non trovato.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "Set di regole delle richieste non trovato.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Un tag può essere lungo al massimo 64 caratteri.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Un tag contiene un carattere non supportato; usa lettere, cifre, '.', '_', '-' o spazi.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "Il tag non può essere vuoto.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Un tag non può iniziare con il prefisso riservato 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Gli aggiornamenti automatici dei pacchetti di regole richiedono una patch stabile della versione major/minor installata.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "L'installazione del pacchetto di regole incluso è entrata in conflitto con un'altra modifica.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Il pacchetto TRaSH incluso non contiene modelli.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Pacchetto TRaSH incluso non valido.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Il pacchetto TRaSH incluso ha un'identità o uno schema non supportati.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Impossibile adottare regole di localizzazione legacy duplicate per questo modello.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Per copiare una regola tracciata occorre disattivare la regola di origine.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Per disattivare la regola originale serve una regola da cui copiare.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "I modelli attivi devono essere membri univoci del pacchetto selezionato.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "Non si può selezionare un episodio quando si testa una regola per film.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "L'episodio non appartiene a questo titolo.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "Episodio non trovato.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "Per testare una regola per serie o anime è necessario un episodio.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Impossibile creare il motore delle regole.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Le lingue dell'indexer sono troppe per un'anteprima del punteggio.",
  "error.reason.RULE_INPUT_RETIRED":
    "La regola usa un campo di input dismesso.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Questa regola è gestita da un'impostazione rapida. Cambia l'impostazione invece di modificare direttamente la regola.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "I pacchetti di localizzazione gestiti di TRaSH Guides usano il loro criterio di localizzazione predefinito e non possono essere filtrati.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Le regole gestite o tracciate devono essere copiate prima di poterle modificare.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "Il file multimediale non copre questo episodio.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Questo file multimediale non è stato trovato nel titolo.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Solo una regola attiva può usare un gruppo esclusivo.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Questo pacchetto di regole è già installato.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "Il tipo del pacchetto di regole non è valido.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "L'installazione del pacchetto di regole è entrata in conflitto con un'altra modifica.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "ID del modello di priorità del pacchetto di regole duplicato.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Le impostazioni del pacchetto di regole fanno riferimento a un modello sconosciuto o rimosso.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "ID del modello del pacchetto di regole duplicato.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "L'aggiornamento del pacchetto di regole deve essere a una versione più recente.",
  "error.reason.RULE_PACK_UP_TO_DATE":
    "Il pacchetto di regole è già aggiornato.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "La versione o il digest del pacchetto di regole non corrisponde alla release verificata del catalogo.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "Un'anteprima non può modificare e copiare una regola contemporaneamente.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Un'anteprima richiede una bozza o un set di regole salvato.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "La data di pubblicazione deve essere un timestamp RFC 2822 o RFC 3339.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "Il nome della release è troppo lungo per un'anteprima del punteggio.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Le regole di questo pacchetto non possono essere copiate.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Devi fornire almeno un campo del set di regole.",
  "error.reason.RULE_SET_NOT_FOUND": "Set di regole non trovato.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "Il set di regole non è tracciato da un pacchetto di regole.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "La dimensione in byte non può essere negativa.",
  "error.reason.RULE_SOURCE_INVALID": "Il sorgente della regola non è valido.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "Il sorgente della regola usa campi dismessi.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Un file multimediale salvato viene valutato in base alla propria dimensione e ai propri dati di elenco; gli input di dimensione ed elenco valgono solo per il nome di una release.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Un filtro per tag si applica solo ai set di regole gestiti.",
  "error.reason.RULE_TARGETS_PERSON":
    "Le regole delle richieste non possono riguardare una persona.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Il test di una regola salvata non può includere un contesto di bozza, modifica o copia.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Testa il nome di una release oppure un file multimediale salvato, non entrambi.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Sono obbligatori il titolo e il nome di una release oppure un file multimediale salvato.",
  "error.reason.RULE_TITLE_REQUIRED": "È obbligatorio un titolo.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Questa regola è tracciata da un pacchetto della community. Cambiane le impostazioni tramite il pacchetto tracciato, così le revisioni dei membri restano atomiche, oppure copiala per personalizzarne il contenuto.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Gli aggiornamenti automatici del pacchetto di regole tracciato sono disattivati.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "Il pacchetto di regole tracciato è cambiato; ricarica e riprova.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "Pacchetto di regole tracciato non trovato.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "Manca una regola tracciata.",
  "error.reason.RULE_VALIDATION_ERROR": "Errore di convalida della regola.",
  "error.reason.RULE_VALIDATION_FAILED": "Convalida della regola non riuscita.",
  "error.reason.RULE_VERSION_INVALID":
    "La versione non è una versione semantica valida.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE":
    "I voti non possono essere negativi.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID":
    "La pianificazione dello script non è valida.",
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
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "L'account non ha una password impostata.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Claim di capacità dell'attore sconosciuto.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "L'amministratore è disattivato da SCRYER_DISABLE_DEFAULT_ADMIN; rimuovi quell'impostazione e riavvia prima di usare l'amministratore predefinito.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "La password dell'amministratore è obbligatoria.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET richiede SCRYER_ADMIN_PASSWORD o SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Il nome utente dell'amministratore è obbligatorio.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN richiede un altro amministratore completo locale attivo con una password utilizzabile.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous è riservato all'attribuzione di audit senza autenticazione.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "La sessione di autenticazione è stata invalidata.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Questo pacchetto di backup è cifrato e richiede una password.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Questo backup contiene qualcosa di diverso da file e cartelle, quindi non può essere ripristinato.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "Il pacchetto di backup non è valido.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "Pacchetto di backup non trovato.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "Non c'è abbastanza spazio libero su disco per estrarre questo backup per il ripristino.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "Il pacchetto di backup è ancora in fase di creazione.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "Le tabelle del backup non corrispondono a quelle che questa versione di Scryer può ripristinare.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Questo backup contiene più voci di quante ne abbia un backup di Scryer, quindi non può essere ripristinato.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "Il manifesto dei checksum del backup è incompleto.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Un checksum del backup non corrisponde.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "Impossibile creare il backup.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Soggetto del download del backup sconosciuto.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "Il nome file del token di download del backup non corrisponde alla richiesta.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Token di download del backup non valido.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Tipo di token di download del backup non valido.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Il soggetto del token di download del backup non corrisponde all'attore.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Il soggetto del token di download del backup è vuoto.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "I metadati di cifratura del backup non sono validi.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "L'esportazione del backup richiede una chiave master di cifratura configurata.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "L'esportazione del backup richiede una password non vuota.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Nome file del backup non valido.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Questa versione del formato di backup non è supportata.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "Il manifesto del backup non è valido.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "Manifesto del backup mancante.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Metadati del backup non trovati.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Il percorso di una parte del backup esce dalla radice del pacchetto.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Il percorso di una parte del backup deve essere un file normale.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Il percorso di una parte del backup non è leggibile.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Per i backup completi è obbligatoria una password di backup.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "Il contenuto dei segreti del backup non è valido.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Contenuto dei segreti del backup mancante.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "L'amministratore iniziale non ha credenziali utilizzabili.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Il nuovo amministratore iniziale richiede SCRYER_ADMIN_PASSWORD o SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Impossibile cambiare lo stato di accesso dell'utente corrente.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Impossibile creare admin mentre SCRYER_DISABLE_DEFAULT_ADMIN è true.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Impossibile eliminare l'utente corrente.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Impossibile eliminare l'amministratore predefinito; disattivane invece l'accesso.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Impossibile eliminare l'ultimo amministratore completo.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Impossibile declassare l'ultimo amministratore completo.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Impossibile disattivare admin senza un altro amministratore utilizzabile.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Impossibile disattivare l'ultimo amministratore completo utilizzabile.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Impossibile predisporre o selezionare admin mentre SCRYER_DISABLE_DEFAULT_ADMIN è true.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Non puoi rimuovere il tuo accesso alla gestione degli utenti o dei permessi.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Non puoi reimpostare i tuoi fattori di autenticazione.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Impossibile risolvere la chiave di firma per il download del backup per questo utente.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Impossibile risolvere la chiave di firma del candidato release per questo utente.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Questa connessione di accesso è disattivata.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Questa connessione di accesso non è configurata per l'accesso esterno.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Impossibile assegnare un nome utente Scryer all'account esterno.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Credenziali non valide.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE":
    "Credenziali non disponibili.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "La password attuale non è corretta.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "Password attuale non valida.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "La password attuale è obbligatoria.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Per la riautenticazione è obbligatoria la password attuale.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "La credenziale passkey rilevabile è cambiata durante l'autenticazione.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "La credenziale passkey rilevabile non appartiene all'utente risolto.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Credenziale passkey rilevabile non trovata.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "L'account Emby è già collegato o invitato.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "La connessione Emby non ha un'identità del server verificata.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "L'accesso con Emby Connect è disattivato per questa connessione.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Gli inviti Emby richiedono una chiave API di integrazione salvata.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Gli inviti Emby richiedono di selezionare un utente Emby dal selettore.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Accesso a Emby non riuscito.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "L'intestazione del backup cifrato è troncata.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "L'intestazione dei metadati del backup cifrato è troncata.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "I metadati del backup cifrato sono troncati.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "La lunghezza del contenuto del backup cifrato non è valida.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "La lunghezza del contenuto del backup cifrato è troncata.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "Il contenuto del backup cifrato è troncato o non valido.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Questa versione di backup cifrato non è supportata.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Gli utenti gestiti esternamente non possono impostare una password Scryer.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "L'account esterno è disattivato.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "L'account esterno è disattivato e deve essere sistemato da un amministratore.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Account esterno non trovato.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "L'account esterno non è stato invitato.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Impossibile calcolare il giorno del prossimo backup.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Impossibile decifrare il pacchetto di backup: password errata o dati danneggiati.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Impossibile derivare la chiave di cifratura del backup dalla password.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Impossibile completare l'autenticazione con passkey rilevabile.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Impossibile completare l'autenticazione con passkey.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Impossibile completare la registrazione della passkey.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Impossibile identificare l'autenticazione con passkey rilevabile.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Impossibile determinare l'orario locale configurato per il backup.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Impossibile avviare l'autenticazione con passkey rilevabile.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Impossibile avviare l'autenticazione con passkey.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Impossibile avviare la registrazione della passkey.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "L'account Jellyfin è già collegato o invitato.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "L'autorizzazione della connessione Jellyfin è cambiata.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "La connessione Jellyfin non è disponibile.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Credenziali Jellyfin non valide.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Gli inviti Jellyfin richiedono di selezionare un utente Jellyfin dal selettore.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Gli inviti Jellyfin richiedono una chiave API Jellyfin salvata, così Scryer può risolvere l'ID utente immutabile.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "L'autorizzazione del collegamento Jellyfin è cambiata.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "L'ID utente Jellyfin non è valido.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Verifica dell'utente Jellyfin non riuscita.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Impossibile scollegare l'ultimo accesso esterno senza una password locale o una passkey.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "La verifica di accesso è già stata usata.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "La verifica di accesso è scaduta.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "La verifica di accesso è stata invalidata.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "La verifica di accesso non è disponibile.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "L'utente della verifica di accesso non è disponibile.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Token di download del backup non formato correttamente.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Token non formato correttamente.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Un backup manuale è già in esecuzione.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "La nuova password deve essere diversa da quella temporanea.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Questo provider di accesso non è attivo per questo uso.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "Il client OAuth non è disponibile.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "L'autorizzazione OAuth non è idonea per il collegamento a Jellyfin.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "I token OAuth non possono trasportare capacità dell'attore.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "I token OAuth non possono trasportare permessi dell'app.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Claim del token OAuth non validi.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "L'autenticazione con passkey non è configurata.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Contenuto della risposta di autenticazione con passkey non valido.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "L'autenticazione con passkey non è disponibile mentre l'accesso tramite modulo è disattivato.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "La sfida passkey non appartiene all'utente corrente.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "La sfida passkey non appartiene a questa verifica di accesso.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "La sfida passkey è scaduta.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "La sfida passkey non è legata a un attore.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "La sfida passkey non è una cerimonia di autenticazione.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "Sfida passkey non trovata.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "La sfida passkey non è una cerimonia di registrazione.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "La sessione della sfida passkey è stata invalidata.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "La sfida passkey ha salvato una cerimonia di autenticazione.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "La sfida passkey ha salvato una cerimonia di registrazione.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "La sfida passkey ha uno scopo di autenticazione inatteso.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "La sfida passkey ha uno scopo di registrazione inatteso.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "La credenziale passkey è cambiata durante l'autenticazione.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "La credenziale passkey non appartiene all'utente della sfida.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "La credenziale passkey non appartiene a questa verifica di accesso.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Una passkey con questo ID credenziale è già registrata.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Credenziale passkey non trovata.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "Il fattore passkey non è più disponibile.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "La sfida di riautenticazione con passkey appartiene a un altro utente.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "La riautenticazione con passkey non è disponibile per questo account.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Contenuto della risposta di registrazione della passkey non valido.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Claim del token di registrazione per il cambio password non validi.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Versione dell'hash della password non supportata.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "La password deve contenere almeno {{minLength}} caratteri.",
  "error.passwordLengthRequirement":
    "La password non soddisfa il requisito di lunghezza configurato.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "La riautenticazione con password non è disponibile per questo account.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "La password è obbligatoria.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "L'account Plex è già collegato o invitato.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Gli inviti Plex richiedono di selezionare un utente Plex dal selettore.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Gli inviti Plex richiedono un token Plex salvato, così Scryer può risolvere l'ID utente immutabile.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Il rilevamento del server Plex è necessario prima di usare Plex per l'autenticazione.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "La directory di backup preparata contiene una voce non supportata.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "L'accesso di recovery-admin è gestito dall'ambiente.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "L'utente amministratore di recupero è gestito esternamente e non può essere sistemato per l'accesso locale.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "Il candidato release è scaduto; cerca di nuovo.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Il token del candidato release ha un ambito di set di episodi vuoto.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Tipo di token del candidato release non valido.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Al token del candidato release manca l'ID dell'ambito della collezione.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Al token del candidato release manca l'ID dell'ambito dell'episodio.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Al token del candidato release manca l'ID dell'ambito del set di episodi.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Al token del candidato release manca l'ID dell'ambito del film della serie.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Il token del candidato release richiede un'indicazione della fonte.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Il token del candidato release richiede un titolo di origine.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "L'ambito del token del candidato release non corrisponde alla richiesta.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Il soggetto del token del candidato release non corrisponde all'attore.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "Il titolo del token del candidato release non corrisponde alla richiesta.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Il token del candidato release ha un ambito sconosciuto.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "La release riporta meno seeder del minimo previsto per questo indexer.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "Il fattore di verifica dell'accesso richiesto non è disponibile.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "Il nome utente recovery-admin è riservato al recupero dell'istanza.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "I token di autenticazione limitati non possono trasportare capacità dell'attore.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME è in conflitto con un nome utente esistente; usa esattamente la grafia salvata.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME deve indicare un amministratore locale non riservato.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "L'account iniziale selezionato deve essere già un amministratore completo locale attivo; usa il recupero in caso di blocco.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "L'utente Emby selezionato non è stato trovato sul server configurato.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "L'utente Jellyfin selezionato non è stato trovato sul server configurato.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "L'utente Plex selezionato non è stato trovato nell'account configurato.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "La durata della sessione deve essere compresa tra 1 e 365 giorni.",
  "error.reason.SECURITY_TOKEN_INVALID": "Token non valido.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Il soggetto del token non esiste più.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN":
    "Soggetto del token sconosciuto.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP è già attivo.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "La verifica TOTP è scaduta o non esiste. Accedi di nuovo.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "La sfida di registrazione TOTP è scaduta.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "Il nome utente è obbligatorio.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "Questo utente esiste già.",
  "error.reason.SECURITY_USER_NOT_FOUND": "Utente non trovato.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Cambia la tua password dal tuo profilo, non dalla gestione utenti.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "Hash della password v2 non valido.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "La connessione dell'identità esterna verificata non corrisponde alla connessione richiesta.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "Il provider dell'identità esterna verificata non corrisponde al provider richiesto.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "Non hai il permesso di eseguire questa azione.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Download completato non trovato.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "Al client di download è assegnato un proxy disattivato.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "L'ID dell'elemento del client di download è obbligatorio.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Questo client di download usa un proxy che non esiste più. Scegline un altro.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "Non hai accesso a questa libreria.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Operazione di manutenzione in corso.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG non ha restituito metadati per questo film.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "È obbligatoria l'identità di un titolo.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "Gli ID dei titoli devono essere positivi.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "L'intervallo di polling dell'acquisizione deve essere di almeno 1 secondo.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Le soglie di acquisizione non possono essere negative.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "L'intervallo di scansione dell'acquisizione deve essere di almeno 1 secondo.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Le impostazioni specifiche per gli anime richiedono una libreria anime.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Le impostazioni specifiche per gli anime richiedono l'ambito anime.",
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
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Questa rinomina della cartella lascerebbe un file di film aggiuntivo fuori dalla cartella del titolo. Mantieni il nome della cartella oppure sposta il titolo con i suoi file aggiuntivi prima di rinominarlo.",
  "pendingImports.conflict.taskMissing":
    "Questa attività di risoluzione non è più disponibile. Controlla Attività per le sue operazioni di posizione o chiudi questo pannello di avanzamento.",
  "pendingImports.conflict.hideProgress": "Nascondi avanzamento",
  "pendingImports.conflict.showFiles": "Mostra file",
  "pendingImports.conflict.sampledFiles":
    "Viene mostrato solo un campione dei percorsi; i conteggi includono tutti i file.",
  "pendingImports.conflict.ownershipHelp":
    "Questo titolo possiede già {{folder}}. Visualizza l'anteprima di Adotta tutte o Mantieni una per sistemare le sue cartelle, oppure usa Correggi abbinamento se questa cartella appartiene a un altro titolo.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Seleziona i conflitti di cartelle in sospeso da risolvere.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Un conflitto selezionato non esiste più. Aggiorna la pagina.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Questo conflitto non può essere risolto con questa procedura.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Un file o una cartella del conflitto non esiste più. Ripristina l'accesso o esegui di nuovo la scansione della libreria.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "Il percorso di una cartella del conflitto punta a un file anziché a una directory.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer non ha il permesso di leggere un file o una cartella del conflitto.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "Impossibile leggere un file o una cartella del conflitto. Controlla l'accesso all'archiviazione e aggiorna l'anteprima.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "Impossibile preparare l'anteprima del conflitto. Aggiorna l'anteprima e, se l'errore persiste, controlla i log del server.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} non possono essere risolti e verranno saltati.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Una cartella si trova fuori dalle radici consentite o non è accessibile in modo sicuro.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "La proprietà della cartella è cambiata. Aggiorna l'anteprima.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "Mancano i media necessari per risolvere questo conflitto.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "I file o la proprietà delle cartelle sono cambiati. Aggiorna l'anteprima prima di applicare.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Conferma le eliminazioni definitive elencate prima di continuare.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Un file è cambiato dopo l'anteprima. Aggiorna l'anteprima.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "La destinazione del cestino non è disponibile. Ripristina l'accesso e riprova.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "Una cartella del conflitto contiene un film che indica un titolo diverso. Sposta ogni film nella propria cartella, quindi aggiorna l'anteprima.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Questo titolo è diviso in parti, quindi mantenere un solo file rimuoverebbe gli altri. Usa invece Adotta tutte.",
  "pendingImports.conflict.select": "Seleziona conflitto",
  "pendingImports.conflict.adoptAll": "Adotta tutte",
  "pendingImports.conflict.keepOne": "Mantieni una",
  "pendingImports.conflict.title": "Risolvi i conflitti di cartelle",
  "pendingImports.conflict.policy": "Criterio per i media",
  "pendingImports.conflict.leftovers": "File rimanenti",
  "pendingImports.conflict.preserveAll": "Conserva tutti i file",
  "pendingImports.conflict.mediaOnly": "Conserva solo i file multimediali",
  "pendingImports.conflict.preview": "Aggiorna anteprima",
  "pendingImports.conflict.sampled":
    "Questo è un campione. I conteggi includono l'intera selezione.",
  "pendingImports.conflict.titleColumn": "Titolo",
  "pendingImports.conflict.primary": "File principale",
  "pendingImports.conflict.moveBytes": "Da spostare",
  "pendingImports.conflict.recycleBytes": "Da cestinare",
  "pendingImports.conflict.leftoverFiles": "File rimanenti",
  "pendingImports.conflict.renamedFiles": "{{count}} rinominati",
  "pendingImports.conflict.filesBytes": "{{count}} file · {{bytes}}",
  "pendingImports.conflict.apply": "Applica risoluzione",
  "pendingImports.conflict.permanentTitle": "Eliminare i file definitivamente?",
  "pendingImports.conflict.permanentDescription":
    "Nessun cestino è configurato. I {{count}} file in anteprima ({{bytes}}) verranno eliminati definitivamente. L'operazione non può essere annullata.",
  "pendingImports.conflict.permanentConfirm": "Elimina definitivamente",
  "pendingImports.conflict.previewFailed":
    "Impossibile visualizzare l'anteprima di questi conflitti. Riprova.",
  "pendingImports.conflict.applyFailed":
    "Impossibile avviare la risoluzione dei conflitti. Aggiorna l'anteprima e riprova.",
  "pendingImports.conflict.progress":
    "Risolti {{settled}} conflitti su {{total}}; {{failed}} non riusciti.",
  "pendingImports.conflict.completed":
    "Risoluzione terminata: {{settled}} su {{total}} risolti; {{failed}} non riusciti.",
  "pendingImports.conflict.progressUnavailable":
    "L'avanzamento non è temporaneamente disponibile. L'attività in background può proseguire; controlla Attività.",
  "pendingImports.conflict.operation": "Visualizza operazione {{id}}",
  "pendingImports.conflict.selectPage":
    "Seleziona i conflitti in questa pagina",
  "pendingImports.conflict.selected": "{{count}} selezionati",
  "pendingImports.conflict.selectedConflicts":
    "{{count}} sono conflitti di cartelle",
  "pendingImports.conflict.resolveSelected": "Risolvi selezionati",
  "move.operationType.FOLDER_CONSOLIDATION": "Consolidamento cartelle",
  "move.operationType.FOLDER_KEEP_ONE": "Mantieni una cartella",
  "settings.copyVerificationTitle": "Verifica della copia",
  "settings.copyVerificationScope":
    "Si applica alle importazioni dai client di download e agli spostamenti di librerie e radici. Rapida è l'impostazione predefinita. Scegli Completa quando sposti i dati da un disco che intendi cancellare.",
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
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Questo file è contrassegnato come difettoso per il titolo, quindi non è stato importato.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "Impossibile controllare i file difettosi del titolo, quindi l'importazione attende una revisione.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer non può connettersi al gateway dei metadati perché l’orologio di sistema ha uno scarto superiore a 5 minuti. Sincronizza l’orologio di sistema e riavvia Scryer.",
  "initialAuth.title": "Configura l'accesso a Scryer",
  "initialAuth.description":
    "Prima di continuare, scegli se questa istanza richiede l'accesso.",
  "initialAuth.choose": "Come devono accedere le persone a Scryer?",
  "initialAuth.passwordMode": "Richiedi una password di amministratore",
  "initialAuth.noAuthMode": "Continua senza autenticazione",
  "initialAuth.environment":
    "L'ambiente di avvio limita la modalità di autenticazione disponibile.",
  "initialAuth.admin":
    "Imposta la password per admin. Usa almeno {{minLength}} caratteri.",
  "initialAuth.password": "Nuova password",
  "initialAuth.confirm": "Conferma password",
  "initialAuth.mismatch": "Le password non corrispondono.",
  "initialAuth.acknowledge":
    "Capisco che chiunque possa raggiungere questa istanza non autenticata può agire come amministratore. Le restrizioni di rete esistenti restano valide.",
  "initialAuth.networkHeading": "Chi può raggiungere Scryer?",
  "initialAuth.networkLocal": "Solo questo computer",
  "initialAuth.networkLocalBody": "Raggiungibile su localhost.",
  "initialAuth.networkOther": "Altri computer possono comunicare con Scryer",
  "initialAuth.networkOtherBody":
    "Altri dispositivi della tua rete possono raggiungere Scryer. Ha effetto dopo un riavvio.",
  "initialAuth.networkContainer":
    "L'accesso di rete dipende dalle porte pubblicate dal container.",
  "initialAuth.networkEnvironment":
    "Questa installazione fissa l'indirizzo di Scryer con SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Senza autenticazione, chiunque nella tua rete possa raggiungere Scryer ottiene l'accesso completo da amministratore, e l'accesso non autenticato da altri computer è deprecato. Se altri computer devono usare Scryer, scegli invece “Richiedi una password di amministratore”.",
  "initialAuth.restartTitle": "Riavvia Scryer",
  "initialAuth.restartBody":
    "La configurazione è stata salvata. Gli altri computer potranno raggiungere Scryer dopo il riavvio.",
  "initialAuth.restartNow": "Riavvia ora",
  "initialAuth.restartLater": "Riavvia più tardi",
  "initialAuth.restarting": "Riavvio di Scryer…",
  "initialAuth.restartUnreachable":
    "Scryer non risponde da 45 secondi. Controlla l'output del server, quindi ricarica questa pagina.",
  "initialAuth.code": "Codice di configurazione",
  "initialAuth.codeHelp":
    "Trova il codice monouso nella console del server o nell'output del container/servizio. Sul desktop, apri logs/console.log nella cartella dei dati di Scryer. Il riavvio di Scryer sostituisce il codice.",
  "initialAuth.continue": "Salva password e continua",
  "initialAuth.continueWithout":
    "Conferma l'assenza di autenticazione e continua",
  "initialAuth.saving": "Salvataggio…",
  "initialAuth.loadFailed":
    "Impossibile caricare lo stato della configurazione dell'autenticazione. Riprova per continuare.",
  "initialAuth.retry": "Riprova",
  "initialAuth.saveFailed":
    "Impossibile salvare la configurazione dell'autenticazione.",
  "initialAuth.required":
    "Completa la configurazione dell'autenticazione prima di continuare.",
  "initialAuth.alreadyCompleted":
    "La configurazione dell'autenticazione è già stata completata. Aggiorna per continuare.",
  "initialAuth.replaceRequired":
    "Accedi con la password temporanea di amministratore e sostituiscila.",
  "initialAuth.invalidCode":
    "Inserisci il codice di configurazione dalla console del server o, sul desktop, da logs/console.log nella cartella dei dati di Scryer.",
  "initialAuth.rateLimited":
    "Troppi codici di configurazione errati. Attendi un minuto e riprova.",
  "initialAuth.modeConflict":
    "Questa scelta è in conflitto con l'ambiente di avvio o con la password fornita.",
  "initialAuth.acknowledgeRequired":
    "Conferma di voler continuare senza autenticazione.",
  "initialAuth.sessionExpired":
    "Questa sessione temporanea è scaduta. Accedi di nuovo per continuare.",
  "initialAuth.replacementTitle": "Scegli una nuova password",
  "initialAuth.replacementDescription":
    "L'accesso ha usato una password temporanea di amministratore. Sostituiscila con una password diversa che conosci solo tu.",
  "initialAuth.showPasswords": "Mostra password",
  "initialAuth.signOut": "Esci",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "Impossibile collegare l'account esterno.",
  "error.reason.CATALOG_TAG_INVALID": "Il tag del titolo non è valido.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Inserisci un indirizzo IP, come 127.0.0.1 o 192.168.1.20, senza porta.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "SCRYER_BIND imposta l'indirizzo di Scryer su questa installazione, quindi non può essere modificato qui.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Scegli un indirizzo o quello predefinito, non entrambi.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer usa già questa impostazione di rete, quindi non è necessario riavviare.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer non può riavviarsi da solo qui. Riavvialo nello stesso modo in cui lo hai avviato.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "Il catalogo dei profili di ritardo non è valido.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "Il criterio dei proxy attendibili non è valido.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "Il profilo di seeding non è valido.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "Il descrittore del plugin non è compatibile con questo SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "Il descrittore del plugin richiede permessi host non validi.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "Le chiavi API non sono supportate per le connessioni WebSocket.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Per l'accesso WebSocket non autenticato è richiesta la prova del client web di Scryer.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Un nome host consentito non è valido. Inserisci fino a 64 nomi host senza schema, porta o percorso.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "Questo elenco esclude il nome host usato da questa pagina, quindi salvarlo bloccherebbe l'accesso a questa pagina. Aggiungi prima quel nome.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Aggiungi un proxy attendibile prima di considerare attendibili gli indirizzi inoltrati solo dai proxy attendibili.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Scryer è stato raggiunto tramite un nome host che non è nell'elenco dei nomi host consentiti.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "L'URL dell'artefatto si risolve in una destinazione privata o comunque vietata.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "Impossibile risolvere l'host dell'artefatto.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "La categoria dell'indexer non corrisponde al soggetto della release.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "I sottotitoli scene sono ancora in preparazione",
  "importHistory.skipReason.ALREADY_IMPORTED": "Già importato",
  "importHistory.skipReason.DUPLICATE_FILE": "File duplicato",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Bloccato da una regola post-download",
  "importHistory.skipReason.POLICY_MISMATCH":
    "Non corrisponde al criterio di importazione",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "Impossibile determinare l'identità del titolo",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "Impossibile identificare l'episodio",
  "importHistory.skipReason.NO_VIDEO_FILES": "Nessun file video trovato",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "Il download contiene eseguibili indesiderati",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS":
    "Il download è ancora in corso",
  "importHistory.skipReason.SOURCE_CHANGED":
    "L'origine è cambiata dopo l'ispezione",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "L'origine non è temporaneamente disponibile",
  "importHistory.skipReason.DISK_FULL": "Spazio su disco insufficiente",
  "importHistory.skipReason.PERMISSION_DENIED": "Permesso negato",
  "importHistory.skipReason.PASSWORD_REQUIRED":
    "Password dell'archivio richiesta",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Estrattore di archivi richiesto",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Tempo scaduto per l'estrazione dell'archivio",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "L'estrazione dell'archivio è bloccata finché non riprovi",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "La cartella del titolo richiede attenzione",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "Il provider della lista ha chiesto di ridurre le richieste.",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "Impossibile raggiungere il provider della lista.",
  "error.reason.LIST_SOURCE_FAILED":
    "Il provider non ha restituito una lista leggibile.",
  "error.fallback.accountSecurityVerificationFailed":
    "Verifica di sicurezza dell'account non riuscita.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Impossibile revocare l'app collegata.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Impossibile caricare le app collegate.",
  "error.fallback.connectionFailed": "Connessione non riuscita",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Connessione riuscita, ma impossibile avviare il rilevamento di Prowlarr",
  "error.fallback.connectionTestFailed": "Test di connessione non riuscito",
  "error.fallback.embyConnectTestFailed": "Test di Emby Connect non riuscito",
  "error.fallback.failedToCompleteSetup":
    "Impossibile completare la configurazione",
  "error.fallback.failedToCreateLibrary": "Impossibile creare la libreria",
  "error.fallback.failedToFinalizeImport":
    "Impossibile finalizzare l'importazione",
  "error.fallback.failedToLoadImportActivity":
    "Impossibile caricare l'attività di importazione.",
  "error.fallback.failedToLoadImportProgress":
    "Impossibile caricare l'avanzamento dell'importazione",
  "error.fallback.failedToLoadPreview": "Impossibile caricare l'anteprima",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Impossibile caricare lo stato del rilevamento di Prowlarr",
  "error.fallback.failedToLoadQueue": "Impossibile caricare la coda.",
  "error.fallback.failedToLoadWarmupProgress":
    "Impossibile caricare l'avanzamento del controllo preliminare",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Impossibile riavviare il rilevamento di Prowlarr",
  "error.fallback.failedToSave": "Impossibile salvare",
  "error.fallback.failedToUpdateFacetVisibility":
    "Impossibile aggiornare i tipi di media mostrati.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Impossibile aggiornare la preferenza Sponsor.",
  "error.fallback.importFailed": "Importazione non riuscita",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "L'esito della creazione è incerto. Ricarica le applicazioni OAuth prima di riprovare.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Questa richiesta OAuth ha un client o un URI di reindirizzamento non valido.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Impossibile autorizzare questa integrazione.",
  "error.fallback.unableToCancelImport":
    "Impossibile annullare l'importazione.",
  "error.fallback.unableToCreateAPIKey": "Impossibile creare la chiave API.",
  "error.fallback.unableToDeleteOAuthApplication":
    "Impossibile eliminare l'applicazione OAuth.",
  "error.fallback.unableToLoadAPIKeys": "Impossibile caricare le chiavi API.",
  "error.fallback.unableToLoadOAuthApplications":
    "Impossibile caricare le applicazioni OAuth.",
  "error.fallback.unableToRevokeAPIKey": "Impossibile revocare la chiave API.",
  "error.fallback.unableToSaveOAuthApplication":
    "Impossibile salvare l'applicazione OAuth.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "È in corso un'altra ricerca. Attendi che finisca o annullala prima di avviare questa ricerca.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "Il ciclo di reindirizzamenti dell'artefatto di download si è esaurito.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "L'artefatto di download ha superato il limite di reindirizzamenti.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "Il reindirizzamento dell'artefatto di download è entrato in un ciclo.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "I reindirizzamenti degli artefatti di download devono usare URL HTTP(S) o magnet.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "Il download dell'artefatto non è supportato: non è collegato alcun risolutore di artefatti dell'indexer.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "La ricerca automatica richiede un titolo.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "La ricerca automatica richiede un titolo e non può selezionare un elemento ricercato.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "Il limite di banda deve essere zero o superiore.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "L'invio canonico del download richiede un ID di download.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED":
    "L'ID del client è obbligatorio.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Il test di connessione non è supportato per questo tipo di client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "La destinazione del reindirizzamento dell'artefatto di download non era valida.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "Il reindirizzamento dell'artefatto di download non indicava una destinazione.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "La release non ha un artefatto di download da recuperare.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "L'URL di download è stato risolto, ma il risultato non era un NZB, un URI magnet o un file torrent.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "L'URL dell'artefatto di download non è valido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "Il client di download non ha un URL di base valido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "JSON di configurazione del client di download non valido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Impossibile trovare la configurazione del client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd richiede una chiave API oppure nome utente e password.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "Il client di download è disattivato.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Impossibile calcolare l'URL di base dalla configurazione: l'host è obbligatorio.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "Impossibile trovare l'elemento del client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "Impossibile trovare il client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Nessun client di download configurato per questo tipo.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Questo tipo di client di download non è supportato.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Il client di download manca o è disattivato.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Devi fornire almeno un campo di configurazione del client di download.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "L'URL non deve includere credenziali incorporate.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "L'URL deve includere un host.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "URL non valido.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "L'URL deve usare http o https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "Il downloader HTTP richiede un percorso assoluto per la directory di download.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "La directory di download non è una directory.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "La directory di download non è scrivibile.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "Il downloader HTTP richiede una directory di download.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "La directory di download non è raggiungibile.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "Un download non può essere messo in pausa.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "Un download non può essere ripreso.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "L'URL di download tramite proxy non corrisponde all'origine dell'indexer assegnata.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "Il proxy assegnato al client di download è disattivato.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "Impossibile trovare il proxy di download.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "Il client di download selezionato non è più idoneo. Aggiorna l'instradamento e riprova.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "L'origine del download deve essere un URL NZB.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Per mettere in coda un download serve un'indicazione dell'origine.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Invio del download non trovato.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID":
    "Valore dell'episodio non valido.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "I reindirizzamenti degli artefatti di download devono usare URL HTTP(S).",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Questo download è già stato inviato al downloader HTTP.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "Impossibile trovare il download HTTP.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "La coda del downloader HTTP non è scrivibile.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "Impossibile esaminare la coda del downloader HTTP.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Un'impostazione del downloader HTTP è fuori dall'intervallo consentito.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Tipo di media non supportato per la ricerca per ID.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "È richiesta un'origine dell'artefatto dell'indexer.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "L'URL di base dell'indexer non è valido.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Per aggiornare le funzionalità dell'indexer serve il suo URL di base.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "All'aggiornamento delle capacità dell'indexer non è stato fornito il proxy assegnato; l'invio diretto viene rifiutato.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Le impostazioni dell'indexer non sono valide.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "Impossibile trovare la configurazione dell'indexer.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Cursore degli errori dell'indexer non valido.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "La mappatura dell'indexer è cambiata; aggiorna l'instradamento e riprova.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND":
    "Impossibile trovare l'indexer.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Questo provider di indexer non è supportato.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "Il proxy è disattivato per questo indexer.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "Impossibile trovare il proxy dell'indexer.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "L'indexer ha restituito un elemento diverso; l'invio viene rifiutato.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "L'indexer ha restituito una pagina diversa; l'invio viene rifiutato.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "L'instradamento degli indexer non è disponibile.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "Le impostazioni dell'indexer sono cambiate durante la convalida; ricarica e riprova.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Devi fornire almeno un campo di configurazione dell'indexer.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Un magnet richiede il protocollo torrent.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "L'invio della ricerca del ciclo di vita richiede un intento di ricevuta accettato.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "L'invio della ricerca del ciclo di vita richiede un ID di esecuzione del job preallocato.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Titolo abbinato non trovato.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "Gli episodi corrispondenti sono in pausa o già in download. Riprendi l'acquisizione in pausa o attendi il termine del download.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "L'instradamento non consente alcun client di download compatibile e attivo.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "L'ID del job NZBGet non è valido.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "L'impostazione KeepHistory di NZBGet è 0, quindi i download completati vengono rimossi prima che Scryer possa importarli. Imposta KeepHistory ad almeno 1 in NZBGet.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet non supporta la firma di questa richiesta.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "L'ID della coda NZBGet non è valido.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Questa versione di NZBGet è troppo vecchia. Scryer richiede NZBGet 12.0 o successivo.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "L'artefatto NZB risolto supera il limite di dimensione.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "Il contenuto del download NZB è un file compresso non supportato; si possono preparare solo NZB semplici, gzip, zlib o zstd.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "Impossibile decomprimere il contenuto NZB compresso.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "Il contenuto del download NZB non sembrava XML.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "L'elemento radice del contenuto del download NZB deve essere <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Decodifica del testo XML dell'NZB non riuscita.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "Il contenuto del download NZB include dati fuori dal suo elemento radice.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "Il contenuto del download NZB non era XML valido: fine del file inattesa.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "Il nome di output non è un semplice nome di file.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "Sono obbligatori l'ID del job e la password sostitutiva.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "L'acquisizione è in pausa per i contenuti coperti da questa release. Riprendila prima di cercare.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "L'acquisizione è stata messa in pausa mentre questa ricerca era in attesa. Riprendila prima di cercare.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr ha rifiutato le credenziali configurate.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "La configurazione di Prowlarr non è valida.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Le configurazioni padre di Prowlarr servono solo alla gestione; cerca tramite gli indexer figli sincronizzati.",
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
  "httpRelease.refusal.noAudioResource":
    "Nessuna risorsa multimediale soddisfa le lingue audio richieste.",
  "httpRelease.refusal.unsupportedAuth":
    "Questa risorsa richiede un accesso al provider che il downloader HTTP non può fornire.",
  "httpRelease.refusal.unknownContainer":
    "Il contenuto scaricato non è stato riconosciuto come un contenitore video supportato. Il file parziale è stato conservato.",
  "httpRelease.refusal.destinationExists":
    "La destinazione esiste già. I file esistenti non sono stati toccati.",
  "httpRelease.refusal.publicationFailed":
    "Il download non può essere pubblicato in modo sicuro su questo file system. Il file parziale è stato conservato.",
  "httpRelease.refusal.recoveryUnverified":
    "Non è stato possibile verificare l'output esistente rispetto a questo download. È stato conservato per l'ispezione.",
  "palette.title": "Tavolozza dei colori",
  "palette.description":
    "Scegli un aspetto per il tuo account su tutti i dispositivi.",
  "palette.scryerDefault": "Predefinita di Scryer",
  "palette.slate": "Ardesia",
  "palette.ocean": "Oceano",
  "palette.forest": "Foresta",
  "palette.plum": "Prugna",
  "palette.ember": "Brace",
  "palette.graphite": "Grafite",
  "palette.papyrus": "Papiro",
  "palette.choose": "Scegli la tavolozza dei colori",
  "palette.saveFailed":
    "Impossibile salvare l'aspetto. La selezione precedente è stata ripristinata.",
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
  "httpRelease.refusal.diskFull":
    "Lo spazio su disco si è esaurito durante il download di un file.",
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
  "settings.publicUrlBindPending": "Indirizzo di ascolto dopo il riavvio",
  "settings.networkGroupTitle": "Rete",
  "settings.networkTitle": "Chi può raggiungere Scryer",
  "settings.networkHelp":
    "Scegli se Scryer può essere aperto solo da questo computer o anche da altri computer della tua rete. Le modifiche hanno effetto dopo il riavvio di Scryer.",
  "settings.networkAdvanced": "Avanzate",
  "settings.networkCustom": "Un indirizzo specifico di questo computer",
  "settings.networkCustomLabel": "Indirizzo IP",
  "settings.networkCustomHelp":
    "Inserisci un indirizzo IP che appartiene a questo computer, ad esempio il suo indirizzo nella tua rete. Scryer mantiene la porta attuale.",
  "settings.networkPinnedEnvironment":
    "Questi controlli sono disattivati perché SCRYER_BIND nella configurazione di avvio di Scryer prevale su questa impostazione. Le esecuzioni di sviluppo avviate con cargo xtask serve lo impostano automaticamente. Cambia l'indirizzo nella configurazione di avvio e riavvia Scryer, oppure rimuovi la sostituzione per gestirlo qui.",
  "settings.networkPinnedContainer":
    "L'accesso di rete dipende dalle porte pubblicate dal container, quindi non può essere cambiato qui.",
  "settings.networkClear": "Usa il predefinito",
  "settings.networkSaved": "Accesso di rete salvato.",
  "settings.networkLoadError": "Impossibile caricare l'accesso di rete.",
  "settings.networkSaveError": "Impossibile salvare l'accesso di rete.",
  "settings.networkPendingSource": "Dopo il riavvio",
  "settings.networkRestartPending":
    "Scryer sarà in ascolto su {{address}} dopo il riavvio.",
  "settings.networkRestartNow": "Riavvia ora",
  "settings.networkRestarting": "Riavvio di Scryer…",
  "settings.networkRestartUnreachable":
    "Scryer non risponde da 45 secondi. Se hai cambiato chi può raggiungerlo, aprilo al nuovo indirizzo ({{address}}) oppure controlla l'output del server.",
  "settings.networkRestartFailed": "Impossibile riavviare Scryer.",
  "settings.networkFallbackTitle":
    "Scryer è in ascolto su {{address}} invece che sull'indirizzo configurato.",
  "settings.networkFallback.unbindable":
    "Scryer non ha potuto usare {{address}}, quindi è rimasto raggiungibile solo da questo computer. Verifica che l'indirizzo appartenga a questo computer, poi scegli di nuovo.",
  "settings.networkFallback.storedInvalid":
    "L'indirizzo di rete salvato non è valido, quindi Scryer ha usato quello predefinito. Scegli di nuovo per sostituirlo.",
  "settings.networkFallback.storedUnreadable":
    "Non è stato possibile leggere l'indirizzo di rete salvato, quindi Scryer ha usato quello predefinito. Scegli di nuovo per sostituirlo.",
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
  "settings.pluginSettings": "Impostazioni del plugin",
  "settings.pluginSettingsLoadFailed":
    "Impossibile caricare le impostazioni del plugin.",
  "settings.pluginSettingsLoading":
    "Caricamento delle impostazioni del plugin…",
  "settings.additionalArchivePasswords": "Password aggiuntive",
  "settings.additionalArchivePasswordsHelp":
    "Una password per riga. Vengono provate solo quando un archivio richiede una password.",
  "settings.pluginSecretSaved":
    "Un valore è salvato. Inseriscine uno nuovo o cancellalo.",
  "settings.showEnteredPasswords": "Mostra le password inserite",
  "settings.hideEnteredPasswords": "Nascondi le password inserite",
  "settings.pluginSettingsSaveFailed":
    "Impossibile salvare le impostazioni del plugin.",
  "settings.regoValidationUnavailable":
    "Convalida non disponibile. Controlla la connessione e riprova a salvare.",
  "settings.regoValidationFailed":
    "Convalida della regola non riuscita. Mostra gli errori.",
  "settings.regoFileAvailability":
    "Disponibile solo quando si valuta un file importato con informazioni multimediali. Durante le ricerche di release input.file è null; controllalo prima di leggerne i campi.",
  "settings.regoExtraAvailability":
    "Attributi forniti dall'indexer. Le chiavi variano a seconda dell'indexer e non vengono suggerite.",
  "settings.regoSnippetLabel": "Frammento",
  "settings.regoHelper.blockScore":
    "Restituisce la penalità di blocco standard (-10000). Altre voci di punteggio possono comunque compensarla.",
  "settings.regoHelper.sizeGib":
    "Converte un numero di byte in gibibyte (GiB).",
  "settings.regoHelper.langMatches":
    "Confronta un codice lingua con un altro codice o con un alias di lingua supportato.",
  "settings.regoHelper.normalizeSource":
    "Normalizza un'etichetta di sorgente, ad esempio webdl in WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Normalizza un'etichetta di codec, ad esempio x265 in H.265.",
  "settings.regoHelper.lower": "Converte una stringa in minuscolo.",
  "settings.regoHelper.upper": "Converte una stringa in maiuscolo.",
  "settings.regoHelper.count":
    "Conta gli elementi di un array, set o oggetto, oppure i caratteri di una stringa.",
  "settings.regoHelper.objectGet":
    "Legge una chiave di un oggetto, restituendo il valore predefinito se manca. Nelle regole delle richieste e del ciclo di vita usa un fatto di input con nome.",
  "settings.regoHelper.startsWith":
    "Restituisce se una stringa inizia con un prefisso.",
  "settings.regoSnippet.scoreEntry":
    "Aggiunge una regolazione del punteggio con nome quando una condizione della release corrisponde.",
  "settings.regoSnippet.tagScore":
    "Aggiunge una regolazione del punteggio per un tag del titolo. Sostituisci i segnaposto del tag e del punteggio.",
  "settings.regoSnippet.nullableField":
    "Verifica la presenza di un gruppo di release prima di confrontarne il nome in minuscolo.",
  "settings.regoSnippet.denyRequest":
    "Rifiuta una richiesta quando il suo fatto sui contenuti per adulti è vero.",
  "settings.regoSnippet.manualRequest":
    "Richiede una revisione manuale quando il numero di approvazioni recenti raggiunge una soglia.",
  "settings.regoHelper.daysSince":
    "Giorni interi tra un timestamp RFC3339 e il momento della valutazione. Solo regole del ciclo di vita.",
  "settings.regoSnippet.unmonitorTagged":
    "Rimuove dal monitoraggio un soggetto che ha un tag.",
  "settings.regoSnippet.tagAfterDays":
    "Aggiunge un tag a un soggetto aggiunto più di un certo numero di giorni fa.",
  "settings.regoSnippet.setProfile":
    "Sposta i titoli di grandi dimensioni su un profilo qualità con nome.",
  "settings.trustedProxiesTitle":
    "Proxy attendibili per la limitazione delle richieste",
  "settings.trustedProxiesHelp":
    "Considera attendibile X-Forwarded-For solo da questi indirizzi proxy quando identifichi i client per la limitazione delle richieste. Non cambia le regole di accesso, l'accesso locale né le esenzioni dalla limitazione. Le modifiche si applicano subito.",
  "settings.trustedProxiesAddresses":
    "Indirizzi IPv4, IPv6 o CIDR (uno per riga o separati da virgola)",
  "settings.trustedProxiesEmptyHelp":
    "Salvare un elenco vuoto significa non considerare attendibile alcun proxy. Le impostazioni salvate prevalgono su SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Origine: impostazioni salvate",
  "settings.trustedProxiesEnvironmentSource":
    "Origine: ambiente (per impostazione predefinita nessun proxy attendibile)",
  "settings.trustedProxiesReset": "Usa ambiente/predefinito",
  "settings.trustedProxiesSaved": "Criterio dei proxy attendibili applicato.",
  "settings.trustedProxiesLoadError":
    "Impossibile caricare le impostazioni dei proxy attendibili.",
  "settings.trustedProxiesSaveError":
    "Impossibile salvare le impostazioni dei proxy attendibili.",
  "mediaInfo.discIntactImport":
    "L'immagine del disco viene importata come un unico file. Per gli episodi, mappa esplicitamente ogni titolo creato.",
  "mediaInfo.discReviewRequired": "L'analisi del disco richiede una revisione",
  "mediaInfo.discImportMovie": "Importa film",
  "mediaInfo.discSkip": "Salta (non assegnato)",
  "mediaInfo.discAutomaticChoice": "Titolo più lungo automatico",
  "mediaInfo.discNoTitles":
    "Non sono stati trovati titoli del disco supportati. L'origine resterà al suo posto.",
  "scoring.mandatoryRejection": "Requisito obbligatorio non soddisfatto",
  "scoring.finalScoreRejection": "Punteggio finale rifiutato",
  "settings.refFnBlockScore":
    "Restituisce -10000 come penalità compensabile da altri punteggi",
  "settings.refFnSizeGib":
    "Converte byte in GiB (es. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Confronta codici ISO 639-3 con alias (es. scryer.lang_matches("jpn", "ja") è vero)',
  "settings.refFnNormalizeSource":
    'Normalizza i nomi delle sorgenti (es. "webdl" diventa "WEB-DL")',
  "settings.refFnNormalizeCodec":
    'Normalizza i nomi dei codec (es. "h264" diventa "H.264")',
  "settings.refSectionSandbox": "Sandbox e restrizioni",
  "settings.refSandboxIntro":
    "Tutte le regole utente vengono eseguite in un valutatore Rego isolato con le seguenti restrizioni:",
  "settings.refSandboxNoIO":
    "Nessun accesso alla rete o al filesystem: le regole non possono fare richieste HTTP, leggere file o eseguire alcun I/O. Le funzioni integrate standard di OPA come http.send non sono disponibili.",
  "settings.refSandboxPkgIsolation":
    "Isolamento dei package: ogni regola viene inserita automaticamente nel proprio package e non può modificare un'altra regola. Una regola che non è di base può leggere l'output di un'altra regola tramite data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Input in sola lettura: le regole possono solo leggere il documento di input. Non possono modificare lo stato dell'applicazione né conservare dati tra una valutazione e l'altra.",
  "settings.refSandboxOutputRestricted":
    "Output limitato a score_entry: da ogni regola viene estratta solo la mappa score_entry. Qualsiasi altra definizione o assegnazione viene ignorata.",
  "settings.refSandboxIntegerOnly":
    "Variazioni di punteggio solo intere: i valori in score_entry devono essere interi nell'intervallo i32. I numeri decimali vengono rifiutati durante la validazione (usa round() o ceil() per convertirli).",
  "settings.refSandboxValidation":
    "Validazione prima del salvataggio: le regole vengono compilate e testate a secco su un input sintetico prima di poter essere salvate. Le regole non valide vengono rifiutate.",
  "settings.refSandboxErrorIsolation":
    "Isolamento degli errori: se una regola fallisce durante l'esecuzione, tutte le altre continuano a essere valutate normalmente. Durante il calcolo del punteggio, l'errore viene registrato e la regola contribuisce con 0. Al controllo di importazione dopo il download, un errore nella tua regola mette in attesa l'importazione per l'esame.",
  "settings.refSectionOutput": "Formato di output delle regole",
  "settings.refOutputIntro":
    "Le regole devono definire una regola score_entry che restituisce una mappa di chiavi stringa (codici di punteggio) a valori interi (variazioni di punti). I valori positivi favoriscono la release, quelli negativi la penalizzano, e scryer.block_score() contribuisce con una penalità recuperabile di -10000. L'idoneità viene decisa dopo tutti i contributi; i requisiti obbligatori del profilo restano bloccanti. Le regole basate sul file non hanno effetto prima del download, perché input.file è null fino alla valutazione dopo il download.",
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
  "series.interactiveSearchSeason": "Cerca stagione",
  "help.seasonInteractiveSearchTooltip":
    "Cerca ora l'intera stagione e scegli quale release mettere in coda.",
  "label.refresh": "Aggiorna",
  "label.refreshing": "Aggiornamento…",
  "label.retry": "Riprova",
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
  "label.account": "Account",
  "label.actions": "Azioni",
  "label.advanced": "Avanzate",
  "label.custom": "Personalizzato",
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
  "label.discard": "Annulla modifiche",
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
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Le voci dei filtri del catalogo non possono essere vuote.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Scegli una valutazione minima tra 0 e 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Scegli tag del catalogo validi.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "L'anno minimo non può superare l'anno massimo.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED":
    "Inserisci una chiave di configurazione.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Inserisci un numero finito valido.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Fornisci esattamente un valore di configurazione.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "Il valore di configurazione è fuori dall'intervallo consentito.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Scegli il job personalizzato da eseguire.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Un identificatore di job personalizzato può essere usato solo con un job personalizzato.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Scegli un tipo di media supportato.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Le voci dei filtri di Scopri non possono essere vuote.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Scegli un numero valido di risultati per sezione.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Scegli una sezione di Scopri da aprire.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Scegli una valutazione minima tra 0 e 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Scegli una superficie di Scopri supportata.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "L'anno minimo non può superare l'anno massimo.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "Impossibile trovare il client di download.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "Il client di download selezionato usa un tipo di provider diverso.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "L'identificatore del download non è valido.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Scegli un tipo di evento della cronologia del titolo supportato.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Ogni richiesta deve avere una chiave di idempotenza univoca.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "È obbligatoria una chiave di idempotenza.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "La libreria selezionata ha un tipo di media diverso.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Ogni radice di origine può essere mappata una sola volta.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "La mappatura ha un tipo di media non compatibile.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Mappa ogni radice di origine prima di continuare.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Collega un'origine o aggiungi una mappatura.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Ricollegati per rilevare la radice di origine prima di mapparla.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "La mappatura dell'origine richiede una chiave e un tipo di origine.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "La mappatura non corrisponde all'origine collegata.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "La mappatura fa riferimento a un'origine non selezionata.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Scegli una sola origine Prowlarr.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Scegli una radice che appartenga alla libreria selezionata.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Attendi il termine del rilevamento dell'origine prima di continuare.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Collega almeno un'origine Arr o Prowlarr.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Inserisci l'URL di base dell'istanza Arr.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Scegli da 1 a 100 errori dell'indexer.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Accedi con una sessione interattiva per continuare.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Scegli un solo criterio per gli episodi per una lista di serie o anime.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Scegli esclusioni canoniche valide.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Scegli la lista da escludere.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Scegli un tipo di media per questo filtro della lista.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Scegli una lingua originale supportata.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Qui si possono seguire solo liste pubbliche.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Riduci il numero di filtri di valutazione minima.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Scegli una valutazione minima compresa nella scala dell'origine.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Scegli una scala per il filtro di valutazione.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Scegli un'origine di valutazione supportata.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Inserisci un valore per il filtro di valutazione.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Scegli un percorso di destinazione o una radice, non entrambi.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Scegli dei titoli oppure una radice della libreria.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Scegli requisiti MFA coerenti per questo metodo di accesso.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Scegli un requisito MFA per l'accesso con Jellyfin.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "Impossibile trovare la regola del ciclo di vita.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Inserisci una data dei metadati valida.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Inserisci un identificatore dei metadati valido.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Impossibile trovare il canale di notifica.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Scegli un protocollo proxy supportato.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Scegli un provider proxy supportato.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "Il timeout della richiesta deve essere positivo.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Inserisci un identificatore del profilo qualità.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Inserisci un nome per il profilo qualità.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Inserisci almeno 1 come numero minimo di episodi mancanti per un pacchetto.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Inserisci una percentuale da 0 a 100 per i pacchetti di più stagioni.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Aggiungi almeno un livello di qualità.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Inserisci un valore valido per il profilo qualità.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "I dati aggiuntivi della release devono essere un oggetto JSON.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Scegli sia una stagione sia un episodio.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "La ricerca di un film della serie non può includere una stagione o un episodio.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Questa ricerca accetta un titolo, non testo libero. Esegui invece una ricerca a testo libero come ricerca interattiva.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Scegli un titolo per cercare le release.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Scegli una durata della concessione oppure una concessione illimitata, non entrambe.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Usa le opzioni del titolo per cambiare i tag riservati.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "Il ripristino è disponibile solo prima del completamento della configurazione.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "Il ripristino non è disponibile per questa installazione.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Ispeziona di nuovo il pacchetto di ripristino prima di continuare.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "Il pacchetto di ripristino caricato non è valido.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "Impossibile trovare il caricamento per il ripristino. Ispeziona di nuovo il pacchetto.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Scegli una cartella radice.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Scegli un soggetto per le esclusioni di episodi o stagioni.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Scegli una regola salvata o un criterio non salvato, non entrambi.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Scegli una regola salvata o fornisci una bozza con la sua azione.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Scegli dei titoli o una libreria, non entrambi.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Scegli dei titoli o una libreria per l'anteprima.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Inserisci il sorgente della regola per vedere l'anteprima di questo criterio.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Quando selezioni dei soggetti, seleziona dei titoli senza selezionare una libreria.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Conferma l'esecuzione dello script shell inline.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "Impossibile trovare lo script.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "Il percorso dello script deve essere assoluto.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Inserisci il percorso di un file di script.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Completa i campi richiesti per questa pianificazione.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Crea un nuovo script per usare un trigger diverso.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Scegli un tipo di script di post-elaborazione supportato.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Visualizza l'anteprima e conferma i file di sottotitoli prima di eliminarli.",
  "error.reason.INTERFACE_TAG_NOT_FOUND":
    "Impossibile trovare il tag del titolo.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID": "Inserisci un timestamp valido.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Questa installazione non è idonea per l'aggiornamento richiesto.",
  "error.libraryScanAlreadyRunning":
    "Una scansione della libreria è già in esecuzione.",
  "error.externalImportSessionGone":
    "Questa sessione di importazione è scaduta. Ricollegati per continuare.",
  "error.tagAlreadyExists": "Esiste già un tag con questo nome.",
  "error.ruleTargetsPerson":
    "Per usare i campi del richiedente in una regola è necessario il permesso di gestire i permessi.",
  "error.rulePackUpToDate": "Questo pacchetto di regole è già aggiornato.",
  "error.lifecycleArmCountMismatch":
    "Il numero di candidati è cambiato. Rivedi e conferma di nuovo il numero attuale.",
  "error.mfaStepUpRequired":
    "La verifica delle impostazioni è scaduta. Inserisci un codice dell'autenticatore per continuare.",
  "error.reauthenticationRequired": "Verifica la tua identità per continuare.",
  "error.rateLimited": "Troppe richieste. Riprova tra poco.",
  "error.authenticationRequired": "Accedi per continuare.",
  "error.internal": "Errore interno del server",
  "error.internalReference":
    "Errore interno del server. ID di riferimento: {{id}}",
  "error.disconnected": "Disconnesso",
  "label.clear": "Cancella",
  "label.add": "Aggiungi",
  "label.remove": "Rimuovi",
  "label.yes": "Sì",
  "label.no": "No",
  "label.filter": "Filtro",
  "label.filterOptions": "Filtra opzioni",
  "label.noMatchingOptions": "Nessuna opzione corrispondente",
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
  "label.duration": "Durata",
  "label.output": "Output",
  "label.testConnection": "Prova connessione",
  "external.openOn": "Apri su {{site}}",
  "label.unknown": "Sconosciuto",
  "label.multiEpisodePack": "Pacchetto multi-episodio",
  "label.multiEpisodePackHint":
    "Questa release copre più dell'episodio che hai cercato.",
  "label.unchanged": "Invariato",
  "label.deleting": "Eliminazione…",
  "label.default": "predefinito",
  "label.language": "Lingua",
  "label.movies": "Film",
  "label.series": "Serie",
  "label.anime": "Anime",
  "label.unknownType": "tipo sconosciuto",
  "label.yearUnknown": "anno sconosciuto",
  "label.noArt": "nessuna copertina",
  "label.none": "Nessuno",
  "color.magenta": "Magenta",
  "color.crab": "Granchio",
  "nav.dashboard": "Dashboard",
  "nav.movies": "Film",
  "nav.series": "Serie",
  "nav.anime": "Anime",
  "nav.discovery": "Scopri",
  "nav.activity": "Attività",
  "nav.calendar": "Calendario",
  "nav.settings": "Impostazioni",
  "nav.library": "Libreria",
  "nav.catalog": "Catalogo",
  "nav.import": "Importa",
  "nav.requests": "Richieste",
  "requests.empty": "Nessuna richiesta in sospeso per questo filtro.",
  "requests.emptyMine": "Nessuna richiesta per questo filtro.",
  "requests.mode.admin": "Coda",
  "requests.mode.mine": "Mie",
  "requests.approve": "Approva",
  "requests.approveTitle": "Approva richiesta",
  "requests.approvedQualityProfile": "Profilo qualità approvato",
  "requests.approvedMonitorType": "Monitoraggio approvato",
  "requests.dismiss": "Ignora",
  "requests.reopen": "Riapri",
  "requests.requesterFilter.label": "Richiedente",
  "requests.requesterFilter.all": "Tutti i richiedenti",
  "status.requestReopened": "Richiesta per {{name}} riaperta.",
  "requests.modify": "Modifica",
  "requests.modifyTitle": "Modifica richiesta",
  "requests.saveChanges": "Salva modifiche",
  "requests.cancelRequest": "Annulla richiesta",
  "requests.requesters": "Richiedenti",
  "requests.requestedQualityProfile": "Profilo qualità richiesto",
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
  "nav.group.discover": "Scopri",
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
  "dashboard.sourceIndexers": "indexer",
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
  "dashboard.upgradeBadge": "Aggiornamento",
  "dashboard.newImportBadge": "Nuova importazione",
  "dashboard.emptyRequests": "Nessuna richiesta in attesa.",
  "dashboard.emptyImports": "Nessuna importazione richiede attenzione.",
  "dashboard.emptyImported": "Non è ancora stato importato nulla.",
  "dashboard.emptyIndexers": "Nessun indexer configurato.",
  "dashboard.emptyClients": "Nessun client di download configurato.",
  "dashboard.emptyStorage": "Nessuna cartella radice configurata.",
  "dashboard.emptyQueue": "Nessun download in corso.",
  "dashboard.columnIndexer": "Indexer",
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
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop riporta il disco principale del Mac per questa cartella. Lo spazio libero reale può essere diverso.",
  "dashboard.storageUnavailable": "Utilizzo non disponibile",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "{{size}} in questa libreria",
  "dashboard.storageRootSize": "{{size}} qui",
  "dashboard.storageRingHint":
    "Questa cartella occupa il {{folder}}% del disco. Il disco è pieno al {{disk}}%.",
  "dashboard.tagLow": "BASSO",
  "dashboard.tagCrit": "CRIT",
  "dashboard.queueCount": "{{count}} attivi",
  "dashboard.queueCountOne": "1 attivo",
  "dashboard.columnType": "Tipo",
  "dashboard.requestedBy": "Richiesto da {{names}}",
  "dashboard.panel.stats": "In breve",
  "dashboard.panel.statsDescription":
    "Dimensione della libreria e acquisizioni e importazioni delle ultime 24 ore.",
  "dashboard.panel.requestsDescription":
    "Richieste in attesa di approvazione, a partire dalla più vecchia.",
  "dashboard.panel.manualImportsDescription":
    "Download che non è stato possibile importare automaticamente.",
  "dashboard.panel.recentlyImportedDescription":
    "Gli ultimi titoli ed episodi aggiunti alla libreria.",
  "dashboard.panel.indexersDescription":
    "Stato degli indexer, ricerche, acquisizioni e quota API.",
  "dashboard.panel.downloadClientsDescription":
    "Stato dei client di download e attività in tempo reale.",
  "dashboard.panel.storageDescription": "Spazio usato su ogni cartella radice.",
  "dashboard.panel.activeQueueDescription":
    "Cosa si sta scaricando ora e quanto manca.",
  "dashboard.recycleBin": "Eliminazione in sospeso",
  "dashboard.panel.recycleBinDescription":
    "File del cestino destinati all'eliminazione definitiva nelle prossime 72 ore, inclusi quelli scaduti.",
  "dashboard.recycleBinEmpty":
    "Nessun elemento del cestino deve essere eliminato nelle prossime 72 ore.",
  "dashboard.recycleBinWindow": "Prossime 72 ore",
  "dashboard.recycleBinDueNow": "Scade ora",
  "dashboard.recycleBinDueIn": "Tra {{hours}} h",
  "dashboard.lifecycleUpcoming": "Prossime azioni del ciclo di vita",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Azioni che le regole del ciclo di vita attive stanno per eseguire, dalla più vicina. Aggiungi il pannello più volte per seguire azioni diverse.",
  "dashboard.lifecycleUpcomingEmpty":
    "Nessuna regola del ciclo di vita attiva ha un'azione in arrivo.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Nessuna regola del ciclo di vita attiva ha una di queste azioni in arrivo.",
  "dashboard.lifecycleUpcomingOff":
    "Le regole del ciclo di vita sono disattivate per questa istanza, quindi non ci sono azioni in arrivo.",
  "dashboard.lifecycleUpcomingPaused": "Azioni in pausa",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Scegli quali azioni segue questo pannello e come si chiama.",
  "dashboard.lifecycleUpcomingName": "Nome del pannello",
  "dashboard.lifecycleUpcomingAllActions": "Tutte le azioni",
  "dashboard.layout.edit": "Modifica dashboard",
  "dashboard.layout.editing": "Modifica della dashboard",
  "dashboard.layout.editHint":
    "Trascina i pannelli per spostarli e trascina un bordo o un angolo per ridimensionarli.",
  "dashboard.layout.editHintStacked": "Trascina i pannelli per riordinarli.",
  "dashboard.layout.panels": "Pannelli",
  "dashboard.layout.reset": "Ripristina predefinito",
  "dashboard.layout.resetConfirmTitle": "Ripristinare la dashboard?",
  "dashboard.layout.resetConfirmDescription":
    "Ogni dimensione dello schermo torna al layout predefinito. La disposizione salvata viene rimossa.",
  "dashboard.layout.unsavedTitle": "Modifiche alla dashboard non salvate",
  "dashboard.layout.unsavedDescription":
    "Hai riorganizzato la dashboard senza salvare. Uscire e annullare le modifiche?",
  "dashboard.layout.trayTitle": "Pannelli della dashboard",
  "dashboard.layout.trayDescription":
    "Trascina un pannello sulla dashboard o aggiungilo in fondo.",
  "dashboard.layout.placed": "Sulla dashboard",
  "dashboard.layout.addPanel": "Aggiungi {{name}}",
  "dashboard.layout.dragPanel": "Trascina {{name}} sulla dashboard",
  "dashboard.layout.movePanel": "Sposta {{name}}",
  "dashboard.layout.removePanel": "Rimuovi {{name}}",
  "dashboard.layout.configurePanel": "Configura {{name}}",
  "dashboard.layout.applyPanelSettings": "Applica",
  "dashboard.layout.empty":
    "Non ci sono pannelli sulla dashboard. Apri Pannelli per aggiungerne.",
  "dashboard.layout.saved": "Layout della dashboard salvato.",
  "dashboard.layout.saveFailed":
    "Impossibile salvare il layout della dashboard.",
  "dashboard.layout.resetDone": "Dashboard ripristinata al layout predefinito.",
  "dashboard.layout.resetFailed":
    "Impossibile ripristinare il layout della dashboard.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Questo layout usa un numero di colonne che il server non accetta.",
  "dashboard.layout.refusal.tooManyPanels":
    "Questo layout ha più pannelli di quanti ne consenta il server.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Questo layout indica un pannello che il server non riconosce.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Questo layout posiziona lo stesso pannello due volte.",
  "dashboard.layout.refusal.outsideGrid":
    "Un pannello di questo layout si trova fuori dalla griglia.",
  "dashboard.layout.refusal.sizeInvalid":
    "Un pannello di questo layout non ha larghezza o altezza.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Un pannello di questo layout ha impostazioni che il server non può salvare.",
  "discovery.failedToLoad": "Impossibile caricare Scopri",
  "discovery.featured": "In evidenza",
  "discovery.add": "Aggiungi",
  "discovery.request": "Richiedi",
  "discovery.requested": "Richiesto",
  "discovery.openFilters": "Apri filtri",
  "discovery.closeFilters": "Chiudi filtri",
  "discovery.filters": "Filtri",
  "discovery.contentType": "Tipo di contenuto",
  "discovery.type.movies": "Film",
  "discovery.type.series": "Serie",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Generi",
  "discovery.selectGenres": "Seleziona generi...",
  "discovery.tags": "Tag",
  "discovery.selectTags": "Seleziona tag...",
  "discovery.emptyTitle": "Nessun elemento ancora in Scopri",
  "discovery.emptyDescription":
    "I feed di Scopri appariranno qui quando la sincronizzazione avrà dei dati.",
  "discovery.clearAll": "Cancella tutto",
  "discovery.releaseYear": "Anno di uscita",
  "discovery.studio": "Studio",
  "discovery.section.newOnStreaming": "Nuovi in streaming",
  "discovery.section.newOnPhysical": "Nuovi in Blu-ray",
  "discovery.section.allTimeFavorites": "Preferiti di sempre",
  "discovery.section.rightNow": "Adesso",
  "discovery.section.fromYourTaste": "Dai tuoi gusti",
  "settings.profile": "Profilo",
  "settings.general": "Generali",
  "settings.backups": "Backup",
  "settings.enableFormLogin": "Attiva accesso",
  "settings.securityLoginSettings": "Impostazioni di accesso",
  "settings.securityPasswordMinLength": "Lunghezza minima della password",
  "settings.securitySessionDuration": "Accesso valido per",
  "settings.securitySessionDurationInvalid":
    "La durata della sessione deve essere un numero intero da 1 a 365 giorni.",
  "settings.securityPasswordMinLengthInvalid":
    "La lunghezza minima della password deve essere almeno {{min}}.",
  "settings.openMediaServers": "Apri Media server",
  "settings.securitySkipLocalIps": "Salta per gli IP locali",
  "settings.securitySkipLocalIpsHelp":
    "Se attivo, i client da 10.0.0.0/8, 172.16.0.0/12 o 192.168.0.0/16 possono accedere a Scryer senza effettuare l'accesso.",
  "settings.securityMcpEnabled": "Consenti il server MCP",
  "settings.securityMcpEnabledHelp":
    "Consente agli agenti di programmazione di usare le skill di Scryer tramite MCP su /mcp con una chiave API. Quando è disattivato, ogni richiesta MCP viene rifiutata; le chiavi API continuano a funzionare con l'API GraphQL.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED è impostata e decide se il server MCP risponde. La scelta salvata si applica dopo la rimozione della variabile.",
  "settings.securityLocalTrust": "Fiducia nella rete locale",
  "settings.securityLocalTrustHelp":
    "Modalità amministratore aperta e Salta per IP locali considerano attendibile una richiesta in base all'indirizzo da cui proviene. Queste impostazioni restringono tale fiducia.",
  "settings.securityLocalTrustProxyWarning":
    "Non sicuro dietro un reverse proxy che non inoltra gli indirizzi dei client. In quel caso ogni richiesta arriva dall'indirizzo locale del proxy e salta l'accesso.",
  "settings.securityAuthlessProxyWarning":
    "Senza accesso, Scryer ammette qualunque chiamante da un indirizzo locale. Dietro un reverse proxy che non inoltra gli indirizzi dei client, ogni visitatore arriva dall'indirizzo locale del proxy e ottiene accesso completo.",
  "settings.securityRestrictLocalTrustToProxies":
    "Considera attendibili gli indirizzi inoltrati solo dai proxy attendibili",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Se attivo, un proxy attendibile elencato conta come locale solo quando inoltra l'indirizzo di un client locale, e le intestazioni di inoltro di qualsiasi altro chiamante non sono considerate attendibili. I chiamanti locali che si collegano direttamente contano ancora come locali. Richiede almeno un proxy attendibile.",
  "settings.securityLocalTrustAllowedHosts": "Nomi host consentiti",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Le richieste considerate attendibili in base all'indirizzo devono indicare un indirizzo IP, localhost, l'host dell'URL pubblico o uno di questi nomi host. Questo blocca il DNS rebinding. Un nome per riga; lascia vuoto per disattivare il controllo.",
  "settings.securityMfaConfigStepUp":
    "Richiedi una verifica MFA aggiuntiva per le modifiche alla configurazione",
  "settings.securityMfaConfigStepUpHelp":
    "Se attivo, le modifiche alla configurazione di sistema e dei tipi richiedono una verifica MFA recente.",
  "settings.securityMfaPasswordLogin":
    "Richiedi MFA per l'accesso con password",
  "settings.securityMfaPasswordLoginHelp":
    "Se attivo, l'accesso a Scryer con nome utente e password richiede un codice monouso. Le passkey non cambiano.",
  "settings.securityTotpJellyfinLogin":
    "Richiedi MFA per l'accesso con Jellyfin",
  "settings.securityTotpJellyfinLoginHelp":
    "Se attivo, l'accesso con password inoltrata a Jellyfin richiede la passkey Scryer registrata dall'utente o il suo fattore di autenticazione.",
  "settings.securitySavedPreference": "Preferenza salvata",
  "settings.securityEffectiveMode": "Modalità effettiva in esecuzione",
  "settings.securityOverrideTitle": "Sostituzione del deployment attiva",
  "settings.securityOverrideDescription":
    "La configurazione dell'ambiente sta sostituendo la preferenza salvata. Modifica la configurazione del deployment e riavvia Scryer per una modalità di esecuzione diversa.",
  "settings.securityOverrideReason": "Origine della sostituzione: {{override}}",
  "settings.securityModeEnabled": "Accesso tramite modulo attivo",
  "settings.securityModeDisabled": "Modalità amministratore aperta",
  "settings.securityConfirmTitle": "Attivare l'accesso tramite modulo?",
  "settings.securityConfirmDescription":
    "Inserisci la tua password prima che Scryer inizi a richiedere l'accesso.",
  "settings.securityConfirmPassword": "Password",
  "settings.securityConfirmAction": "Attiva",
  "settings.securitySetAdminPasswordTitle":
    "Imposta la password dell'amministratore",
  "settings.securitySetAdminPasswordDescription":
    "Il tuo account non ha ancora una password. Scegline una ora e Scryer attiverà l'accesso con essa.",
  "settings.securitySetAdminPasswordAction": "Imposta la password e attiva",
  "settings.securitySetAdminPasswordMinLength": "Almeno {{count}} caratteri.",
  "settings.securityPasswordTooShort":
    "La password deve contenere almeno {{count}} caratteri.",
  "settings.securityDisableConfirmTitle":
    "Disattivare l'accesso tramite modulo?",
  "settings.securityDisableConfirmDescription":
    "Dopo il ricaricamento Scryer tornerà alla modalità amministratore aperta.",
  "settings.securityDisableConfirmAction": "Disattiva",
  "settings.securityCredentialsInvalid": "Password non valida.",
  "settings.securityCredentialsInsufficient":
    "Quell'account non può gestire le impostazioni.",
  "settings.mfaStepUpTitle": "Verifica per aprire le impostazioni",
  "settings.securityAccessControl": "Controllo degli accessi",
  "profile.apiKeyMfaTitle": "Verifica per creare una chiave API",
  "profile.apiKeyMfaDescription":
    "Inserisci un codice dell'autenticatore o di recupero per continuare a creare la chiave API.",
  "profile.apiKeyMfaCode": "Codice dell'autenticatore o di recupero",
  "settings.mfaStepUpDescription":
    "Inserisci un codice dell'autenticatore prima di visualizzare o modificare le impostazioni di configurazione.",
  "settings.mfaStepUpSubmit": "Continua",
  "settings.mfaStepUpVerifying": "Verifica in corso...",
  "settings.mfaStepUpVerified": "Accesso alle impostazioni verificato.",
  "settings.mfaStepUpFailed": "Impossibile verificare il codice. Riprova.",
  "settings.mfaStepUpRequiredAgain":
    "La verifica delle impostazioni è scaduta. Inserisci un nuovo codice dell'autenticatore per continuare.",
  "settings.mfaStepUpPolicyLoadFailed":
    "Impossibile caricare lo stato della verifica delle impostazioni",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Riprova prima di visualizzare o modificare le impostazioni di configurazione.",
  "settings.mfaStepUpPolicyRetry": "Riprova",
  "settings.securityEnabledSuccess": "Accesso tramite modulo attivato.",
  "settings.securityDisabledSuccess":
    "Accesso tramite modulo disattivato. Ricaricamento in modalità amministratore aperta…",
  "settings.securityPreferenceSaved": "Preferenza di sicurezza salvata.",
  "settings.securityLoadFailed":
    "Impossibile caricare le impostazioni di sicurezza.",
  "settings.securitySaveFailed":
    "Impossibile salvare le impostazioni di sicurezza.",
  "settings.externalAuthLoginEnabled": "Accesso attivo",
  "settings.mediaServerLoginRequiresFormLogin":
    "Attiva l'accesso tramite modulo prima di attivare l'accesso tramite media server.",
  "settings.openSecuritySettings": "Apri le impostazioni di sicurezza",
  "settings.externalAuthLinkingEnabled": "Collegamento attivo",
  "settings.externalAccountInvites": "Inviti per account esterni",
  "settings.externalAccountInviteRequired":
    "Scegli un utente e un account del media server.",
  "settings.externalAccountInviteCreated": "Invito per account esterno creato.",
  "settings.externalAccountInviteFailed":
    "Impossibile creare l'invito per account esterno.",
  "settings.mediaServerUser": "Utente del media server",
  "settings.mediaServerUserSearchPlaceholder": "Cerca utenti del media server",
  "settings.mediaServerUserSearchFailed":
    "Ricerca degli utenti del media server non riuscita.",
  "settings.mediaServerUserPickerEmpty":
    "Nessun utente del media server trovato.",
  "settings.mediaServerUserPickerServerEmpty":
    "Nessun utente trovato su questo server.",
  "settings.previousExternalAccountInvites": "Inviti precedenti",
  "settings.noExternalAccountInvites": "Nessun invito per account esterni.",
  "settings.externalAccountInviteStatusDisabled": "Disattivato",
  "settings.externalAccountInviteStatusLoggedIn": "Accesso effettuato",
  "settings.externalAccountInviteStatusPending": "In sospeso",
  "settings.externalAccountInviteStatusActive": "Attivo",
  "settings.externalAccountInviteProviderUser": "Utente del provider",
  "settings.externalAccountInviteCreatedAt": "Creato",
  "settings.externalAccountInviteLastLogin": "Ultimo accesso",
  "settings.provider": "Provider",
  "settings.createInvite": "Crea invito",
  "settings.users": "Utenti",
  "settings.indexers": "Indexer",
  "settings.indexerSearch": "Ricerca indexer",
  "settings.indexerClients": "Gestione dei client",
  "indexerClients.endpoints": "Endpoint",
  "indexerClients.existing": "Client degli indexer",
  "indexerClients.none": "Nessun client degli indexer.",
  "indexerClients.key": "Chiave",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "Rigenerare la chiave di {{name}}?",
  "indexerClients.revokeConfirmTitle": "Revocare la chiave di {{name}}?",
  "indexerClients.mfaTitle": "Verifica per modificare i client degli indexer",
  "indexerClients.mfaDescription":
    "Inserisci un codice dell'autenticatore o di recupero per continuare a modificare i client degli indexer.",
  "indexerClients.secretOnce":
    "Salva subito questa chiave. Non verrà più mostrata.",
  "indexerClients.apiKey": "Chiave API",
  "indexerClients.keyActive": "Chiave attiva",
  "indexerClients.keyRevoked": "Chiave revocata",
  "indexerClients.lastUsed": "Ultimo utilizzo",
  "indexerClients.never": "Mai",
  "indexerClients.outcome.caps": "Risposta delle capacità preparata",
  "indexerClients.outcome.search": "Risposta di ricerca preparata",
  "indexerClients.outcome.partial": "Risposta di ricerca parziale preparata",
  "indexerClients.outcome.artifact": "Download recuperato",
  "indexerClients.outcome.refused": "Richiesta rifiutata",
  "indexerClients.outcome.unavailable":
    "Richiesta temporaneamente non disponibile",
  "indexerClients.outcome.failed": "Richiesta non riuscita",
  "indexerClients.outcome.unknown": "Esito non disponibile",
  "indexerClients.edit": "Modifica client",
  "indexerClients.rotate": "Rigenera chiave",
  "indexerClients.revoke": "Revoca chiave",
  "indexerClients.create": "Crea client",
  "indexerClients.name": "Nome del client",
  "indexerClients.protocols": "Protocolli consentiti",
  "indexerClients.grants": "Indexer concessi",
  "indexerClients.allCategories":
    "Consenti tutte le categorie su questo indexer",
  "indexerClients.grantAll": "Concedi tutti gli indexer",
  "indexerClients.grantIndexer": "Indexer",
  "indexerClients.granted": "Concesso",
  "indexerClients.grantAllCategories": "Tutte le categorie",
  "indexerClients.enableRequiresKey":
    "Rigenera la chiave prima di attivare questo client.",
  "indexerClients.error.enableRequiresKey":
    "La chiave di questo client è stata revocata. Rigenera la chiave prima di attivarlo.",
  "indexerClients.categories": "Categorie consentite",
  "indexerClients.noCategories":
    "Nessuna categoria selezionata: questo indexer non restituirà risultati al client.",
  "indexerClients.save": "Salva client",
  "indexerClients.keyChangeWarning":
    "La chiave attuale e i suoi link di recupero smetteranno subito di funzionare. Aggiorna lo strumento con una nuova chiave per ripristinare l'accesso.",
  "indexerClients.error.session":
    "Accedi con il tuo account per gestire i client degli indexer. Saltare l'accesso per gli IP locali non vale per le chiavi dei client.",
  "indexerClients.error.permissions":
    "Per gestire i client degli indexer servono tutti i permessi dell'applicazione.",
  "indexerClients.error.key":
    "La chiave del client non è valida, è stata revocata o è disattivata.",
  "indexerClients.error.unavailable":
    "La gestione dei client degli indexer non è disponibile.",
  "indexerClients.error.missing":
    "Questo client non esiste più. Aggiorna l'elenco dei client.",
  "indexerClients.error.changed":
    "Questo client è cambiato. Aggiorna l'elenco dei client e riaprilo prima di salvare.",
  "indexerClients.error.name":
    "Inserisci un nome del client da 1 a 120 byte, senza caratteri di controllo.",
  "indexerClients.error.grant":
    "Seleziona indexer singoli esistenti, ciascuno una sola volta, con restrizioni di categoria valide.",
  "indexerClients.error.revision":
    "La capacità di revisioni di questo client è esaurita.",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Deprecato",
  "settings.pluginBlocked": "Bloccato",
  "settings.pluginBlockedNotRunning": "Non in esecuzione",
  "settings.pluginSource": "Sorgente",
  "settings.pluginDocs": "Documentazione",
  "settings.pluginInstallManually": "Installa manualmente",
  "settings.pluginManualUploadTitle": "Caricamento file locale",
  "settings.pluginManualUploadHelp":
    "Carica una build locale di un plugin per iterare rapidamente. Scryer accetta file .wasm grezzi e pacchetti .wasm.zst.",
  "settings.pluginManualUploadSelect": "Scegli il file del plugin",
  "settings.pluginManualUploadInstall": "Esamina e installa il file",
  "settings.pluginManualUploadNoFile": "Nessun file plugin selezionato.",
  "settings.pluginManualUploadFormats": "Formati accettati: .wasm e .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Il caricamento manuale del plugin deve essere un file .wasm o .wasm.zst.",
  "settings.pluginManualUploadConfirmTitle":
    "Installare il file plugin locale?",
  "settings.pluginManualUploadConfirmDescription":
    "Stai per eseguire codice plugin locale non verificato all'interno di Scryer. Installa solo file che hai compilato tu o di cui ti fidi esplicitamente.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Sono consapevole che questo plugin eseguirà codice personalizzato con i permessi dichiarati nel suo manifest.",
  "settings.pluginManualUploadConfirmAction": "Installa plugin locale",
  "settings.pluginManualRepoTitle": "Installazione da repository GitHub",
  "settings.pluginManualRepoHelp":
    "Installa un plugin non verificato direttamente da un repository GitHub di plugin che pubblica il formato del catalogo plugin di Scryer.",
  "settings.pluginManualRepoUrl": "Repository GitHub del plugin",
  "settings.pluginInspectManual": "Ispeziona repository",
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
  "settings.proxyFamilySolver": "Risolutore",
  "settings.proxyFamilyStandard": "Standard",
  "settings.proxyFamilyTunnel": "Tunnel",
  "settings.proxyFamilyOther": "Altro",
  "settings.proxyHealth": "Stato",
  "settings.proxyLastError": "Ultimo errore",
  "settings.proxyHealthHealthy": "Integro",
  "settings.proxyHealthUnhealthy": "Non integro",
  "settings.proxyEmpty": "Nessun proxy configurato.",
  "settings.proxyTest": "Prova",
  "settings.proxyTestTitle": "Testa {{name}}",
  "settings.proxyTestUrl": "URL di test",
  "settings.proxyTestDescription":
    "Recupera questo URL tramite il proxy salvato e mostra l'IP pubblico riportato dall'endpoint.",
  "settings.proxyTestSolverDescription":
    "Chiede al risolutore di recuperare questo URL e mostra il suo IP in uscita. Verifica il recupero, ma non la risoluzione delle challenge né il percorso usato dal resto del traffico di Scryer.",
  "settings.proxyTestRunning": "Test della connessione in uscita…",
  "settings.proxyTestExitIp": "IP di uscita del proxy",
  "settings.proxyTestSolverIp": "IP di uscita del risolutore",
  "settings.proxyTestNoIp": "La risposta non conteneva un IP riconoscibile.",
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
    "SSH richiede un nome utente e una chiave privata Ed25519 o ML-DSA. L’autenticazione con password non è supportata.",
  "settings.proxyPrivateKey": "Chiave privata",
  "settings.proxyPrivateKeyHelp":
    "sono supportate chiavi private Ed25519 e ML-DSA (ssh-mldsa44-ed25519); generane una con `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 o successivo) o `ssh-keygen -t ed25519` e incolla qui la chiave privata OpenSSH",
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
    "Un tunnel SSH richiede una chiave privata Ed25519 o ML-DSA.",
  "settings.downloadClientProxyHelp":
    "Si può assegnare qualsiasi tipo di proxy. Un solver non ha effetto su un client nativo, le cui richieste non partono da un plugin.",
  "status.proxyCreated": "Proxy creato.",
  "status.proxyUpdated": "Proxy aggiornato.",
  "status.proxyDeleted": "Proxy {{name}} eliminato.",
  "status.proxyTestPassed": "Prova del proxy riuscita.",
  "status.proxyTestFailed": "Prova del proxy non riuscita.",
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
  "settings.mediaServers": "Media server",
  "settings.downloadClientRouting": "Routing client di download",
  "settings.moviesSettings": "Impostazioni film",
  "settings.seriesSettings": "Impostazioni serie",
  "settings.animeSettings": "Impostazioni anime",
  "facetSettings.general": "Generali",
  "facetSettings.quality": "Qualità",
  "facetSettings.renaming": "Rinomina",
  "facetSettings.routing": "Instradamento",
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
  "settings.librariesLabel": "Librerie",
  "settings.libraryNameLabel": "Nome della libreria",
  "settings.libraryNamePlaceholder": "Bambini",
  "settings.libraryNewButton": "Nuova libreria",
  "settings.librarySaveAndScanButton": "Salva e scansiona",
  "settings.librarySaveOnlyButton": "Salva soltanto",
  "settings.libraryDeleteButton": "Elimina libreria",
  "settings.libraryDeleteConfirm":
    "Eliminare {{name}}? I file multimediali sul disco non verranno rimossi.",
  "settings.libraryRemoveRootsTitle": "Rimuovi cartelle radice",
  "settings.libraryRemoveRootsConfirm":
    "La rimozione di {{paths}} rimuove dal catalogo anche tutti i titoli al suo interno. I file multimediali sul disco non verranno rimossi.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} titoli)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} titolo)",
  "settings.libraryRootsRemovedTitles":
    "Libreria salvata. Titoli rimossi dal catalogo: {{count}}.",
  "settings.libraryEmpty": "Nessuna libreria disponibile.",
  "settings.libraryCreated": "Libreria creata.",
  "settings.librarySaved": "Libreria salvata.",
  "settings.libraryDeleted": "Libreria eliminata.",
  "settings.librarySaveFailed": "Impossibile salvare la libreria.",
  "settings.libraryDeleteFailed": "Impossibile eliminare la libreria.",
  "settings.libraryDeleteQueued":
    "Eliminazione della libreria in corso. Resta nell'elenco finché i suoi titoli non vengono rimossi.",
  "settings.libraryDeleteProgressClearing":
    "Pulizia dei record dei titoli: {{processed}} di {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Rimozione dei titoli: {{processed}} di {{total}}",
  "settings.librarySettingsLoadFailed":
    "Impossibile caricare le impostazioni della libreria.",
  "settings.libraryRequiredAudioLabel": "Audio richiesto",
  "settings.libraryEffectiveAudio": "Effettivo: {{value}}",
  "settings.libraryEffectiveValue": "Effettivo: {{value}}",
  "settings.searchLanguages": "Lingue di ricerca delle release",
  "settings.searchLanguagesHelp":
    "Nomi delle release da cercare anche, in ordine. Le ricerche automatiche vi ricorrono come riserva; quelle interattive li provano tutti.",
  "settings.searchAliases": "Nomi di release personalizzati",
  "settings.searchAliasesHelp": "Separa i nomi con punto e virgola",
  "settings.libraryMetadataLanguageLabel": "Lingua dei metadati",
  "settings.libraryEffectiveMetadataLanguage": "Effettiva: {{value}}",
  "settings.librarySeasonFoldersLabel": "Cartelle delle stagioni",
  "settings.libraryEffectiveSeasonFolders": "Effettivo: {{value}}",
  "settings.libraryInheritGlobal": "Eredita il predefinito globale",
  "settings.useSeasonFoldersLabel": "Usa cartelle delle stagioni",
  "settings.useSeasonFoldersHelp":
    "Colloca i file degli episodi nella cartella della loro stagione o degli speciali.",
  "settings.libraryQualityProfileLabel": "Profilo qualità",
  "settings.libraryRequestQualityProfilesLabel": "Profili per le richieste",
  "settings.libraryRequestQualityProfilesHelp":
    "Lascia vuoto per far usare alle richieste il profilo qualità della libreria.",
  "settings.libraryInheritFacet": "Eredita il predefinito del catalogo",
  "settings.libraryCustomRouting":
    "Instradamento personalizzato della libreria",
  "settings.libraryEffectiveProfile": "Effettivo: {{value}}",
  "settings.libraryScoringPersonaLabel": "Persona di valutazione",
  "settings.libraryEffectivePersona": "Effettiva: {{value}}",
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
  "settings.rootFolderInvalid": "Non valida",
  "settings.rootFolderInvalidTooltip":
    "Scryer non è riuscito a sfogliare questa cartella radice dall'host.",
  "settings.rootFolderValidationUnavailable":
    "La convalida delle cartelle radice è temporaneamente non disponibile. I percorsi salvati non sono stati segnati come non validi.",
  "settings.unsavedLibraryChangesTitle": "Modifiche alla libreria non salvate",
  "settings.unsavedLibraryChangesConfirm":
    "Annullare le modifiche alla libreria non salvate e lasciare questa pagina?",
  "settings.libraryScanTitle": "Scansione libreria",
  "settings.libraryScanButton": "Scansiona libreria",
  "settings.libraryScanRunning": "Scansione libreria…",
  "settings.libraryScanSummary":
    "{{imported}} importati, {{skipped}} saltati, {{unmatched}} senza corrispondenza.",
  "settings.libraryScanFailed": "Scansione della libreria non riuscita.",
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
  "settings.libraryScanScanningSubtitle":
    "Trovati {{count}} titoli · analisi dei media…",
  "settings.libraryScanDoneSubtitle": "Scansione completata · {{count}} titoli",
  "settings.libraryScanIssuesSubtitle":
    "Completata con problemi · {{count}} titoli",
  "settings.libraryScanFailedSubtitle": "Scansione non riuscita",
  "settings.libraryScanCanceledSubtitle": "Scansione annullata",
  "settings.libraryScanBadgeDone": "Fatto",
  "settings.libraryScanBadgeReview": "Da rivedere",
  "settings.libraryScanBadgeFailed": "Non riuscita",
  "settings.libraryScanBadgeCanceled": "Annullata",
  "settings.libraryScanViewTitles": "Visualizza {{count}} titoli",
  "settings.libraryScanReviewUnmatched": "Rivedi {{count}} non abbinati",
  "jobs.title": "Job",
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
  "jobs.nothingToDo": "Niente da fare, controllato {{value}}",
  "jobs.startedAt": "Avviato {{value}}",
  "jobs.completedAt": "Completato {{value}}",
  "jobs.failedToTrigger": "Impossibile avviare il job",
  "jobs.column.name": "Nome",
  "jobs.column.schedule": "Pianificazione",
  "jobs.column.nextRun": "Prossima esecuzione",
  "jobs.column.lastRun": "Ultima esecuzione",
  "jobs.column.status": "Stato",
  "jobs.action.run": "Esegui",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Questa pianificazione non è più valida, quindi lo script non verrà eseguito secondo essa. Modifica lo script per scegliere una nuova pianificazione.",
  "jobs.scheduleReason.unknown":
    "Questa pianificazione non può essere valutata, quindi lo script non verrà eseguito secondo essa.",
  "jobs.action.runNow": "Esegui ora",
  "jobs.cancelSearchRequested":
    "Annullamento richiesto. Il passaggio di ricerca corrente terminerà prima di fermare i successivi.",
  "jobs.cancelSearchNotRunning": "Questa ricerca non è più in corso.",
  "jobs.cancelSearchFailed": "Impossibile annullare la ricerca.",
  "jobs.action.runArtworkNow": "Esegui ora (ignora la pianificazione)",
  "jobs.status.idle": "Inattivo",
  "jobs.status.queued": "In coda",
  "jobs.status.discovering": "Rilevamento",
  "jobs.status.running": "In esecuzione",
  "jobs.status.completed": "Completato",
  "jobs.status.warning": "Avviso",
  "jobs.status.failed": "Fallito",
  "jobs.status.paused": "In pausa",
  "jobs.status.cancelling": "Annullamento in corso",
  "jobs.status.cancelled": "Annullato",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} aree di lavoro di download contengono {{bytes}} byte di archivi estratti",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} download non sono stati estratti in nessun tentativo; riprova la loro importazione per tentare di nuovo",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "{{unmarked}} elementi nelle cartelle .scry-ex delle radici della libreria non sono stati creati da Scryer e vengono lasciati al loro posto",
  "jobs.triggerSource.manual": "Manuale",
  "jobs.triggerSource.scheduledStartup": "Avvio pianificato",
  "jobs.triggerSource.scheduledInterval": "Intervallo pianificato",
  "jobs.triggerSource.scheduledDaily": "Pianificato giornaliero",
  "jobs.triggerSource.systemInternal": "Interno al sistema",
  "jobs.triggerSource.rule": "Regola",
  "jobs.triggerSource.qualityProfile": "Profilo di qualità",
  "jobs.builtin.title": "Pianificazione dei job",
  "jobs.custom.title": "I tuoi job",
  "jobs.custom.description":
    "Script che esegui secondo una pianificazione o su richiesta.",
  "jobs.custom.add": "Aggiungi job",
  "jobs.custom.addTitle": "Aggiungi job",
  "jobs.custom.editTitle": "Modifica job",
  "jobs.custom.editorDescription":
    "Scrivi uno script o indicane uno sul disco, poi scegli quando viene eseguito.",
  "jobs.custom.empty":
    "Nessun job. Aggiungi uno script per eseguirlo secondo una pianificazione.",
  "jobs.custom.edit": "Modifica job",
  "jobs.custom.enable": "Attiva job",
  "jobs.custom.disable": "Disattiva job",
  "jobs.custom.disabled": "Disattivato",
  "jobs.custom.delete": "Elimina job",
  "jobs.custom.capturedOutput": "Output acquisito",
  "jobs.custom.noOutput": "Nessuna esecuzione con output acquisito.",
  "jobs.custom.started": "Avviato",
  "jobs.custom.duration": "Durata",
  "jobs.custom.exitCode": "Codice di uscita",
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
    "Elimina anche il file del film di {{names}}, che resta nella libreria. Il file viene rimosso dal disco.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Elimina anche il file del film di {{names}}. Entrambi i titoli restano.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · file: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Non puoi rimuovere il nome dell'altro titolo, quindi si può rimuovere solo il nome di questo titolo.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} titoli fuori da questa selezione",
  "title.filmLink.linked":
    "Entrambi i titoli condividono un unico file su disco.",
  "title.filmLink.broken":
    "Questi titoli non condividono più un unico file su disco.",
  "title.filmLink.none": "Ogni titolo ha il proprio file su disco.",
  "title.filmLink.link": "Condividi un file",
  "title.filmLink.unlink": "Smetti di condividere",
  "title.filmLink.linkedStatus": "I due titoli ora condividono un unico file.",
  "title.filmLink.unlinkedStatus":
    "I due titoli non condividono più un file. Entrambi i nomi restano.",
  "title.filmLink.addRefused":
    "Il film è stato aggiunto, ma il suo file non è stato condiviso: {{reason}}",
  "title.filmLink.addHeading": "Condividi un file già su disco",
  "title.filmLink.addNone": "Non condividere un file",
  "title.filmLink.addShareWith": "Condividi il file che {{name}} ha già",
  "title.filmLink.addShareHint":
    "Un unico file su disco serve entrambi i titoli.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Questo film non è quello indicato dal film della serie.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "Uno di questi titoli è già associato a un'altra voce per questo film.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Entrambi i titoli hanno già il proprio file.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "Un titolo ha più di un file per questo film, quindi non è chiaro quale condividere.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "I due titoli si trovano su volumi diversi, dove un file non può essere condiviso.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "Il disco che contiene questi titoli non può condividere un file tra due nomi.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Non è stato possibile confermare il file condiviso, quindi è stato rimosso di nuovo.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Un altro file ha già il nome che prenderebbe il file condiviso.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED":
    "Non è stato possibile condividere il file.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "Il file è stato condiviso su disco, ma non è stato possibile salvarne il record. Il nuovo nome è stato lasciato al suo posto.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "Il profilo qualità dell'altro titolo non ha accettato questo file, quindi ha mantenuto il proprio.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "Il tipo dell'altro titolo è disattivato, quindi il suo file è stato lasciato com'era.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Un titolo è stato spostato su un altro volume, quindi i due non condividono più un file.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "I due nomi non contengono più lo stesso file.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Scegli se rimuovere solo questo nome o entrambi i nomi.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Per rimuovere entrambi i nomi serve anche il permesso di gestire l'altro titolo.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "Il primo nome è stato rimosso, ma il file dell'altro titolo è stato mantenuto.",
  "settings.movieSettingsSaved": "Impostazioni film salvate.",
  "settings.seriesSettingsSaved": "Impostazioni serie salvate.",
  "settings.qualityProfileSection": "Profilo qualità",
  "settings.qualityProfileGlobalLabel": "Profilo qualità predefinito (globale)",
  "settings.qualityProfileNameRequired":
    "Il nome del profilo qualità è obbligatorio.",
  "settings.qualityProfileNameDuplicate":
    "I nomi dei profili qualità devono essere univoci.",
  "settings.qualityProfileGlobalHelp":
    "Usato quando una categoria non lo sovrascrive.",
  "settings.qualityProfileOverrideLabel": "Override qualità per {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Override profilo qualità per categoria",
  "settings.qualityProfileOverrideHelp":
    "Usa eredita per tornare al predefinito globale per questa categoria di contenuti.",
  "settings.qualityProfileInheritLabel": "Eredita dal globale",
  "settings.qualityProfileInheritNamed": "Eredita dal globale ({{name}})",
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
    "RSS è il percorso di acquisizione a regime: ogni elemento ricercato viene cercato attivamente una volta per indexer, poi monitorato via RSS. Il recupero attivo è cadenzato e finito.",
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
  "settings.acquisitionWalkIntensity": "Intensità della scansione di ricerca",
  "settings.acquisitionWalkIntensityHelp":
    "Quanta parte della macchina può usare la scansione di ricerca. Normale passa da sola a Silenziosa quando più di 10.000 elementi mancano o sono sotto il cutoff, così una libreria grande resta in secondo piano. Intensa non cambia mai.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Silenziosa: circa un decimo del tempo, un titolo alla volta",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normale: circa un quinto del tempo, due titoli alla volta",
  "settings.acquisitionWalkIntensity.EAGER":
    "Intensa: circa metà del tempo, quattro titoli alla volta",
  "settings.acquisitionMaxScopesPerCycle":
    "Numero massimo di elementi valutati per ciclo",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Tetto di valutazione per ciclo di recupero. I limiti degli indexer, non questo valore, determinano la frequenza effettiva delle richieste.",
  "settings.acquisitionReconvergeDays": "Riconvergenza dopo (giorni)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 lo disattiva (consigliato): gli elementi convergenti sono monitorati via RSS. Attivalo solo come ricontrollo di emergenza se un feed risulta incompleto.",
  "settings.movieAvailability": "Disponibilità dei film",
  "settings.libraryMovieAvailabilityDescription":
    "Sostituisce le impostazioni di disponibilità del tipo Film per questa libreria. Ogni film può comunque impostare la propria disponibilità minima.",
  "settings.movieAvailabilityFacetDescription":
    "Quando la ricerca automatica inizia a cercare un film. Ogni libreria di film può sostituire queste impostazioni e ogni film può impostare la propria disponibilità minima.",
  "settings.movieDefaultAvailability": "Disponibilità minima predefinita",
  "settings.movieDefaultAvailabilityHelp":
    "Si applica a ogni film che non imposta una propria disponibilità minima.",
  "settings.movieReleaseMarket": "Mercato di uscita",
  "settings.movieReleaseMarketHelp":
    "Codice paese ISO-3166 di due lettere usato per scegliere le date di uscita al cinema, digitale e fisica.",
  "settings.movieAvailabilityDelay": "Scostamento della disponibilità (giorni)",
  "settings.movieAvailabilityDelayHelp":
    "I valori negativi consentono un'acquisizione anticipata; quelli positivi la ritardano. Zero inizia alla data di uscita.",
  "settings.movieAvailabilityStatus.available": "Disponibile",
  "settings.movieAvailabilityStatus.waiting": "In attesa",
  "settings.movieAvailabilityStatus.unknown": "Sconosciuto",
  "settings.movieAvailability.known": "Data nota",
  "settings.movieAvailability.estimated": "Data stimata",
  "settings.movieAvailability.reason.available":
    "La soglia selezionata è stata raggiunta.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Le date di uscita non sono ancora note.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Aggiornamento delle date per il mercato selezionato.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "La data di uscita al cinema è sconosciuta.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "La data di uscita digitale o fisica è sconosciuta.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "Non è stato possibile leggere la data nota di uscita home video.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Stimata dalla prima uscita digitale o fisica in qualsiasi mercato.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Stimata 90 giorni dopo la prima uscita al cinema in qualsiasi mercato.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Stimata dalla prima uscita al cinema in qualsiasi mercato.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Stimata dalla prima uscita home video in qualsiasi mercato.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "In attesa della data di uscita.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "La data di uscita effettiva è fuori intervallo.",
  "settings.delayProfileExisting": "Profili di ritardo esistenti",
  "settings.delayProfileNone":
    "Nessun profilo di ritardo configurato. Le release verranno scaricate immediatamente.",
  "settings.delayProfileCreate": "Crea profilo",
  "settings.delayProfileCreateNew": "Crea un nuovo profilo di ritardo",
  "settings.delayProfileEdit": "Modifica profilo",
  "settings.delayProfileConfirmDiscardTitle":
    "Annullare le modifiche al profilo di ritardo corrente?",
  "settings.delayProfileConfirmDiscardDescription":
    "Le modifiche al profilo di ritardo corrente andranno perse.",
  "settings.delayProfileDeleteConfirm": "Eliminare questo profilo di ritardo?",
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
    "I ritardi vengono misurati dal momento in cui l'indexer pubblica la release. Il protocollo preferito sceglie tra release equivalenti e controlla l'idoneità al bypass.",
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
  "settings.delayProfileSaveError": "Impossibile salvare i profili di ritardo.",
  "settings.seedingProfiles": "Profili di seeding",
  "settings.seedingProfileExisting": "Profili di seeding esistenti",
  "settings.seedingProfileNone":
    "Nessun profilo di seeding configurato. I torrent vengono acquisiti senza obiettivi di seeding di Scryer e seguono i limiti del client di download.",
  "settings.seedingProfileCreate": "Crea profilo",
  "settings.seedingProfileCreateNew": "Crea un nuovo profilo di seeding",
  "settings.seedingProfileEdit": "Modifica profilo",
  "settings.seedingProfileConfirmDiscardTitle":
    "Annullare le modifiche al profilo di seeding corrente?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Le modifiche al profilo di seeding corrente andranno perse.",
  "settings.seedingProfileDeleteConfirm":
    "Eliminare questo profilo di seeding?",
  "settings.seedingProfileNameLabel": "Nome",
  "settings.seedingProfileNamePlaceholder": "es. Tracker privato — ratio 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "Lascia vuoto per usare il limite del client",
  "settings.seedingProfileRatioLabel": "Ratio",
  "settings.seedingProfileRatioHelp":
    "Interrompi il seeding al raggiungimento di questo ratio di condivisione. Inserisci 0.00 per nessun obbligo di seeding; i minimi del tracker rispettati possono aumentarlo. Vuoto rimanda al limite del client di download.",
  "settings.seedingProfileNameRequired":
    "Inserisci un nome per questo profilo.",
  "settings.seedingProfileRatioInvalid":
    "Inserisci un numero pari o superiore a zero, oppure lascia vuoto.",
  "settings.seedingProfileDurationInvalid":
    "Inserisci una durata come 90m, 36h, 1d 12h o 2w, oppure lascia vuoto.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Inserisci un numero intero pari o superiore a 0, oppure lascia vuoto.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Durata come 90m, 36h, 1d 12h o 2w. Un numero semplice indica i minuti.",
  "settings.seedingProfileSeedTimeLabel": "Tempo di seeding",
  "settings.seedingProfileMinimumSeedersLabel": "Seeder minimi",
  "settings.seedingProfileMinimumSeedersHelp":
    "Le release di un indexer che usa questo profilo devono avere almeno questo numero di seeder per essere acquisite. Lascia vuoto per usare il predefinito di sistema; inserisci 0 per disattivare il controllo.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Gli indexer che non riportano il numero di seeder sono sempre idonei.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Un profilo assegnato solo tramite una voce di instradamento del client di download non applica il suo minimo: il controllo avviene prima della scelta del client, quindi considera il profilo dell'indexer, poi un profilo importato da Prowlarr, poi il profilo predefinito.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Un campo vuoto eredita l'impostazione Seeder minimi predefiniti, non un valore importato da Prowlarr: assegnare questo profilo a un indexer gestito da Prowlarr sostituisce il minimo importato.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Lascia vuoto per usare il predefinito di sistema",
  "settings.seedingProfileMinimumSeedersOffBadge":
    "Controllo seeder disattivato",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} seeder",
  "settings.seedingMinimumSeedersFloorLabel": "Seeder minimi predefiniti",
  "settings.seedingMinimumSeedersFloorHelp":
    "Si applica quando nessun profilo di seeding copre l'indexer da cui proviene una release. Inserisci 0 per consentire ovunque release senza seeder.",
  "settings.seedingMinimumSeedersFloorSaved":
    "Seeder minimi predefiniti salvati.",
  "settings.seedingProfileSeedTimeHelp":
    "Interrompi il seeding quando il torrent ha fatto seeding per questo tempo. Vuoto rimanda al limite del client di download.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission non ha un limite di tempo di seeding totale, quindi lì corrisponde al suo limite di inattività.",
  "settings.seedingProfileBehaviorColumn": "Comportamento",
  "settings.seedingProfileSeasonPackSummary": "Pacchetti stagione: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Ignora i minimi del tracker",
  "settings.seedingProfileNoneAvailable":
    "Nessun profilo: creane uno in Impostazioni → Profili di seeding",
  "settings.seedingProfileSeasonPackAdvanced":
    "Sostituzioni per i pacchetti stagione (Avanzate)",
  "settings.seedingProfileSeasonPackModeLabel":
    "Obiettivi per i pacchetti stagione",
  "settings.seedingProfileSeasonPackModeHelp":
    "Eredita usa gli obiettivi sopra anche per i pacchetti stagione. Sostituisci applica invece gli obiettivi specifici per i pacchetti stagione.",
  "settings.seedingProfileSeasonPackInherit": "Eredita",
  "settings.seedingProfileSeasonPackOverride": "Sostituisci",
  "settings.seedingProfileSeasonPackRatioLabel": "Ratio dei pacchetti stagione",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Tempo di seeding dei pacchetti stagione",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Usato solo in modalità sostituzione. Un ratio di 0.00 non comporta obblighi di seeding; i minimi del tracker rispettati possono aumentarlo. Un campo vuoto rimanda quell'obiettivo al client di download.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "Rispetta i minimi del tracker",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Alza gli obiettivi risultanti al ratio e al tempo di seeding minimi dichiarati da una release, così i tracker privati non registrano un hit and run.",
  "settings.seedingProfilePostImportTrackingLabel": "Dopo l'importazione",
  "settings.seedingProfilePostImportTrackingHelp":
    "Se Scryer continua a gestire il torrent dopo l'importazione dei file.",
  "settings.seedingProfilePostImportTrackingPark":
    "Continua a gestire fino al raggiungimento degli obiettivi",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Affida al client di download",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Affidato",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "Dopo l'importazione, Scryer smette di gestire questo torrent: la voce resta nel client, non viene mai rimossa automaticamente ed esce dalla coda. Gli obiettivi di seeding e l'azione al raggiungimento non si applicano più: subentrano i limiti del client. I file vengono comunque importati tramite hardlink o copia mentre il torrent è in seeding.",
  "settings.seedingProfileGoalMetActionLabel":
    "Al raggiungimento dell'obiettivo",
  "settings.seedingProfileGoalMetActionHelp":
    "Cosa succede al torrent quando raggiunge il suo obiettivo di seeding.",
  "settings.seedingProfileGoalMetRemoveEntry": "Rimuovi la voce",
  "settings.seedingProfileGoalMetStopSeeding": "Interrompi il seeding",
  "settings.seedingProfileGoalMetKeep": "Continua il seeding",
  "settings.seedingProfileNeverRemoveLabel": "Non rimuovere mai",
  "settings.seedingProfileNeverRemoveHelp":
    "Blocca qualsiasi rimozione automatica dei torrent acquisiti con questo profilo, anche dopo il raggiungimento dell'obiettivo. Dovrai rimuoverli tu.",
  "settings.seedingProfileNeverRemoveBadge": "Mai rimosso",
  "settings.seedingProfileDefaultTitle": "Profilo di seeding predefinito",
  "settings.seedingProfileDefaultLabel":
    "Si applica quando nulla di più specifico corrisponde",
  "settings.seedingProfileDefaultHelp":
    "Usato per le acquisizioni di torrent quando né l'indexer né la voce di instradamento del client di download indicano un profilo.",
  "settings.seedingProfileDefaultNone":
    "Nessun predefinito: usa i limiti del client",
  "settings.seedingProfileDefaultBadge": "Predefinito",
  "settings.seedingProfileMissing": 'Profilo "{{id}}" mancante',
  "settings.seedingProfileSaved": "Profilo di seeding salvato.",
  "settings.seedingProfileSaveError":
    "Impossibile salvare il profilo di seeding.",
  "settings.seedingProfileDeleted": "Profilo di seeding eliminato.",
  "settings.seedingProfileDeleteError":
    "Impossibile eliminare il profilo di seeding.",
  "settings.seedingProfileDefaultSaved":
    "Profilo di seeding predefinito salvato.",
  "settings.seedingProfileProwlarrManaged": "Gestito da Prowlarr",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Gestito da Prowlarr · minimo {{count}} seeder",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Gestito da Prowlarr · minimo 1 seeder",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Gestito da Prowlarr · controllo seeder disattivato",
  "settings.seedingProfileInherit": "Eredita il predefinito",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Eredita il predefinito · minimo Prowlarr {{count}} seeder",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Eredita il predefinito · minimo Prowlarr 1 seeder",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Eredita il predefinito · controllo seeder di Prowlarr disattivato",
  "settings.seedingProfileRoutingInherit": "Eredita il predefinito globale",
  "settings.seedingProfileColumn": "Profilo di seeding",
  "settings.seedingProfileIndexerLabel": "Profilo di seeding per {{name}}",
  "settings.seedingProfileRoutingLabel": "Profilo di seeding per {{name}}",
  "settings.seedingProfileNotApplicable": "Solo indexer torrent",
  "status.indexerSeedingProfileSaving": "Salvataggio del profilo di seeding…",
  "status.indexerSeedingProfileSaved":
    'Profilo di seeding salvato per "{{name}}".',
  "settings.mediaServersSection": "Connessioni ai media server",
  "settings.mediaServerCreate": "Salva media server",
  "settings.mediaServerCreateNew": "Collega un nuovo media server",
  "settings.mediaServerUpdate": "Aggiorna media server",
  "settings.mediaServerConfirmDiscardTitle":
    "Annullare le modifiche al media server corrente?",
  "settings.mediaServerConfirmDiscardDescription":
    "Le modifiche al media server corrente andranno perse.",
  "settings.mediaServerAuthCapabilities": "Permessi",
  "settings.mediaServerAutoAddEnabled":
    "Aggiungi automaticamente i nuovi utenti verificati",
  "settings.mediaServerRefreshOffer":
    "Aggiorna la libreria di questo server quando Scryer importa, rinomina, elimina o sposta media",
  "settings.mediaServerRefreshOfferHelp":
    "Iscrive questa connessione in Notifiche a: {{events}}. Puoi modificarla o rimuoverla lì.",
  "settings.mediaServerRefreshPluginMissing":
    "L'aggiornamento della libreria dopo le importazioni richiede il plugin di notifica di questo server, che non è installato. Per installarlo, apri",
  "settings.mediaServerPathMappings": "Mappature dei percorsi",
  "settings.mediaServerPathMappingsHelp":
    "Ogni regola viene salvata come percorso del server => percorso di Scryer.",
  "settings.mediaServerValidation": "Nome e URL di base sono obbligatori.",
  "settings.noMediaServersFound": "Nessuna connessione a media server trovata.",
  "settings.capabilities": "Capacità",
  "settings.credentials": "Credenziali",
  "settings.watchHistory": "Cronologia di visione",
  "settings.watchHistoryNotRead": "Non ancora letta",
  "settings.watchHistoryLastFullRead": "Ultima lettura completa {{time}}",
  "settings.watchHistoryIncomplete": "Ultima lettura incompleta",
  "settings.watchHistoryIncompleteHelp":
    "Le regole del ciclo di vita considerano sconosciuta la cronologia di visione finché ogni media server attivo non è stato letto completamente. Motivo: {{reason}}",
  "settings.watchHistorySignalCount":
    "{{count}} elementi visti da {{accounts}} account collegati",
  "settings.watchHistoryDisabled": "Non letta mentre è disattivato",
  "settings.watchHistoryStale": "Non aggiornata",
  "settings.watchHistoryStaleHelp":
    "Le regole del ciclo di vita considerano sconosciuta la cronologia di visione finché ogni media server attivo non è stato letto completamente di recente.",
  "settings.watchSyncReason.credentialMissing":
    "Nessuna chiave API salvata per questa connessione.",
  "settings.watchSyncReason.providerUnsupported":
    "Questo tipo di media server non supporta la lettura della cronologia di visione.",
  "settings.watchSyncReason.baseUrlInvalid":
    "L'URL di base della connessione non è un indirizzo utilizzabile.",
  "settings.watchSyncReason.plexServerNotSelected":
    "Nessun server Plex selezionato per questa connessione.",
  "settings.watchSyncReason.plexServerUnreachable":
    "Il server Plex selezionato non è elencato nell'account oppure non indica alcun indirizzo per raggiungerlo.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "Un account Plex collegato ha un ID che il server non riesce a cercare.",
  "settings.watchSyncReason.participantIdMissing":
    "Un account collegato non ha un ID utente del media server.",
  "settings.watchSyncReason.accessDenied":
    "Il media server ha rifiutato l'accesso.",
  "settings.watchSyncReason.requestRejected":
    "Il media server ha rifiutato la richiesta.",
  "settings.watchSyncReason.requestFailed":
    "Impossibile raggiungere il media server.",
  "settings.watchSyncReason.responseUnreadable":
    "Il media server ha inviato una risposta che Scryer non è riuscito a leggere.",
  "settings.watchSyncReason.itemsUnreadable":
    "Non è stato possibile leggere alcuni elementi visti.",
  "settings.watchSyncReason.pagingNotHonoured":
    "Il media server non ha restituito la cronologia di visione pagina per pagina come richiesto.",
  "settings.watchSyncReason.filterNotHonoured":
    "Il media server ha restituito elementi non visti quando sono stati richiesti quelli visti.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Non è stato possibile abbinare alcuni film visti a un titolo della libreria.",
  "settings.watchSyncReason.unplacedFavorites":
    "Non è stato possibile abbinare alcuni preferiti ai media della libreria, quindi i preferiti di quell'account non sono considerati noti.",
  "settings.watchSyncReason.storeFailed":
    "Scryer non è riuscito a salvare la cronologia di visione letta.",
  "settings.watchSyncReason.sourceUnavailable":
    "La lettura della cronologia di visione non è disponibile in questa build.",
  "settings.apiKeyConfigured": "Chiave API salvata",
  "settings.apiKeyMissing": "Chiave API mancante",
  "settings.plexServerSelected": "Server Plex selezionato",
  "settings.plexServerMissing": "Server Plex non selezionato",
  "settings.discoverPlexServers": "Accedi con Plex per trovare i server",
  "settings.plexServer": "Server Plex",
  "settings.plexServerDiscoveryEmpty":
    "Plex non ha restituito alcun server accessibile.",
  "settings.plexServerDiscoveryRequired":
    "Accedi con Plex e seleziona un server prima di attivare l'accesso, il collegamento o l'aggiunta automatica di Plex.",
  "settings.setupViaApiKey": "Configura tramite chiave API",
  "settings.loginAsAdmin": "Accedi come amministratore",
  "settings.clearSavedApiKey": "Cancella la chiave API salvata",
  "settings.adminUsername": "Nome utente dell'amministratore",
  "settings.adminPassword": "Password dell'amministratore",
  "settings.downloadClientCreate": "Salva client di download",
  "settings.downloadClientCreateNew": "Collega un client di download",
  "settings.downloadClientUpdate": "Aggiorna client di download",
  "settings.downloadClientConfirmDiscardTitle":
    "Annullare le modifiche al client di download corrente?",
  "settings.downloadClientConfirmDiscardDescription":
    "Le modifiche al client di download corrente andranno perse.",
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
    "Mappatura dei percorsi del file system (avanzato)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Le mappature dei percorsi remoti servono raramente. Usale solo quando Scryer e questo client di download vedono la stessa cartella di download in percorsi diversi del file system.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Percorso remoto",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Percorso indicato dal client di download.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Percorso locale",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Percorso che Scryer deve usare su questa macchina.",
  "settings.downloadClientRemotePathMappingsAdd": "Aggiungi mappatura",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Nessuna mappatura dei percorsi configurata. Aggiungine una solo se Scryer non riesce a leggere il percorso indicato dal client di download.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Esempio",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Il percorso remoto è obbligatorio quando è presente una riga di mappatura.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Il percorso locale è obbligatorio quando è presente una riga di mappatura.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Il percorso locale deve essere un percorso assoluto.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Il percorso remoto duplica un'altra mappatura di questo client.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd supporta una chiave API oppure nome utente/password. Per Decypharr, di solito è host :8282, URL base /sabnzbd, nome utente = l'URL della tua app Arr, password = il token della tua app Arr.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "Per NzbDav, punta i download completati compatibili con SAB al percorso montato dei collegamenti simbolici completati, assicurati che Scryer possa leggere quel montaggio localmente e aggiungi mappature dei percorsi remoti se NzbDav indica un percorso visibile diverso.",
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
  "settings.downloadClientLastError": "Errore",
  "settings.downloadClientLastSeen": "Visto {{time}}",
  "settings.downloadClientNoActivity": "Nessuna attività",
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
  "settings.indexerCategorySeries": "Serie",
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
  "settings.folderTemplateLabel": "Modello della cartella",
  "settings.folderTemplatePlaceholder": "Segnaposto",
  "settings.folderTemplateRequired":
    "Il modello della cartella è obbligatorio.",
  "settings.seasonFolderTemplateLabel": "Modello della cartella delle stagioni",
  "settings.seasonFolderTemplatePlaceholder": "Stagione {season}",
  "settings.seasonFolderTemplateRequired":
    "Il modello della cartella delle stagioni è obbligatorio.",
  "settings.specialsFolderTemplateLabel":
    "Modello della cartella degli speciali",
  "settings.specialsFolderTemplatePlaceholder": "Speciali",
  "settings.specialsFolderTemplateRequired":
    "Il modello della cartella degli speciali è obbligatorio.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Il modello della cartella delle stagioni deve includere {season}.",
  "settings.seasonFolderValidationUnknownToken":
    "I modelli delle cartelle delle stagioni supportano {season}, i token di titolo, anno e ID esterno. Token non valido: {{token}}",
  "settings.folderRenameSectionTitle": "Rinomina delle cartelle",
  "settings.renameTemplateLabel": "Template di rinomina",
  "settings.renameTemplateNoExtensionTitle": "Salvare senza {ext}?",
  "settings.renameTemplateNoExtensionDescription":
    "Questo modello di rinomina non ha il token {ext}. Scryer aggiungerà l'estensione di ogni file alla fine del nome.",
  "settings.renameTemplateNoExtensionConfirm": "Salva comunque",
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
  "settings.renameReferenceTitle": "Riferimento",
  "settings.renameReferenceTokens": "Token",
  "settings.renameReferenceFunctions": "Funzioni",
  "settings.renameReferenceFiles": "File",
  "settings.renameReferenceFolders": "Cartelle",
  "settings.renameLiteralBracesLabel": "Parentesi graffe letterali",
  "settings.renameFunctionTruncateTitle": "Lunghezza",
  "settings.renameFunctionOptionalGroupTitle": "Gruppo facoltativo",
  "settings.renameOptionalGroupDescription":
    "Mostra il gruppo solo quando il suo token di controllo ha un valore. I gruppi facoltativi non possono essere annidati.",
  "settings.renameFunctionWhitespaceTitle": "Spazi",
  "settings.renameFunctionWhitespaceDescription":
    "Usa un filtro di spaziatura per scegliere il separatore del testo del token.",
  "settings.renameFunctionPaddingTitle": "Riempimento numerico",
  "settings.renameFunctionChainTitle": "Concatenazione",
  "settings.renameFunctionBracesTitle": "Parentesi graffe",
  "settings.renameTruncateFilterLabel": "Limita un token ai primi N caratteri.",
  "settings.renameNumberPaddingLabel":
    "Riempie i token numerici fino a N cifre.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Sostituisce gli spazi con trattini bassi.",
  "settings.renameSpaceDotFilterLabel": "Sostituisce gli spazi con punti.",
  "settings.renameSpaceDashFilterLabel": "Sostituisce gli spazi con trattini.",
  "settings.renameSpaceRemoveFilterLabel":
    "Rimuove gli spazi dal valore del token.",
  "settings.renameFilterChainLabel": "Esegue i filtri da sinistra a destra.",
  "settings.renameTokenTitle": "Nome del titolo",
  "settings.renameTokenYear": "Anno di uscita",
  "settings.renameTokenTitleWithYear":
    "Nome del titolo seguito dall'anno, aggiunto solo se il nome non termina già con esso",
  "settings.renameTokenTitleWithoutYear":
    "Nome del titolo senza l'eventuale anno finale",
  "settings.renameTokenTitleWithArticle":
    "Titolo con l'articolo iniziale spostato in fondo secondo la lingua dei metadati",
  "settings.renameTokenTitleFirstCharacter":
    "Prima lettera o cifra dopo l'ordinamento che tiene conto degli articoli della lingua; conserva i caratteri non latini e in mancanza usa _",
  "rename.namingLanguage": "Lingua dei nomi: {{language}}",
  "rename.organizingFolderChanges":
    "Titoli che cambiano cartella di organizzazione: {{count}}",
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
  "settings.renameTokenAudioLanguages":
    "Lingue delle tracce audio (es. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Profondità di bit video (es. 10)",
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
  "settings.renameValidationInvalidPadding":
    "Il riempimento numerico deve essere un intero ASCII da 0 a 240: {{padding}}",
  "settings.renameValidationInvalidFilter":
    "Filtro del token non valido: {{filter}}",
  "settings.folderValidationUnknownToken":
    "I template delle cartelle supportano {title}, {year} e i token ID esterni. Token non valido: {{token}}",
  "settings.folderValidationEmpty":
    "Il modello della cartella non può essere vuoto",
  "settings.folderValidationLeafTitleToken":
    "L'ultima cartella del modello deve includere un token di titolo o di ID esterno",
  "settings.folderValidationIllegalCharacter":
    "Il modello della cartella contiene un carattere non consentito dal file system: {{character}}",
  "settings.renameValidationEmpty":
    "Il template di rinomina non può essere vuoto",
  "settings.renameValidationInvalidOptionalGroup":
    "Gruppo facoltativo non valido",
  "settings.renameValidationNestedOptionalGroup":
    "I gruppi facoltativi non possono essere annidati",
  "settings.renameValidationUnsupportedOptionalFallback":
    "I gruppi facoltativi non supportano rami alternativi",
  "settings.mediaSettingsSaved": "Impostazioni media salvate.",
  "rename.previewButton": "Anteprima rinomina",
  "rename.previewing": "Anteprima…",
  "rename.applyButton": "Applica rinomina",
  "rename.applying": "Applicazione…",
  "rename.currentPath": "Attuale",
  "rename.proposedPath": "Proposto",
  "rename.planSummary":
    "{{total}} elemento/i, {{renamable}} rinominabili, {{noop}} invariati, {{conflicts}} conflitti, {{errors}} errori",
  "rename.noRenamableFiles": "Nessun file da rinominare.",
  "rename.blockedFiles":
    "{{count}} file non possono essere rinominati e impediranno la rinomina di questo titolo.",
  "rename.sampleNote":
    "Vengono mostrati i primi {{shown}} di {{renamable}} file da rinominare.",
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
  "settings.uiSaved": "Impostazioni di visualizzazione salvate.",
  "settings.generalPlaceholder": "Configura lingua e altre preferenze globali.",
  "settings.dateTimeFormatLabel": "Formato di data e ora",
  "settings.dateTimeFormatLocale": "Predefinito regionale",
  "settings.dateTimeFormatIso24h": "AAAA-MM-GG, formato 24 ore",
  "settings.dateTimeFormatHelp":
    "Controlla come vengono mostrate date e ore nell'interfaccia.",
  "settings.historyRetentionTitle": "Conservazione cronologia",
  "settings.historyRetentionHelp":
    "Questo conserva la cronologia visibile all’utente e il registro di controllo di Scryer. Le modifiche avranno effetto alla prossima esecuzione della manutenzione.",
  "settings.historyRetentionExternalHelp":
    "La pulizia operativa dei dati temporanei di acquisizione continua comunque e questa impostazione non controlla la cronologia conservata da SABnzbd, NZBGet o Weaver.",
  "settings.featuresHeader": "Funzionalità",
  "settings.apiExplorerLabel": "Attiva l'API explorer",
  "settings.apiExplorerHelp":
    "Aggiunge GraphiQL alla voce di navigazione API per gli utenti con Gestisci impostazioni di sistema. Le richieste vengono eseguite con i permessi della chiave API o dell'app OAuth sulla libreria.",
  "apiExplorer.accessMode": "Accedi come",
  "apiExplorer.renameTab": "Rinomina scheda",
  "apiExplorer.tabName": "Nome della scheda",
  "apiExplorer.apiKey": "Chiave API",
  "apiExplorer.oauth": "App OAuth",
  "apiExplorer.apiKeyHelp":
    "I permessi dell'app e della libreria, senza accesso interattivo all'account. Le sottoscrizioni non sono disponibili.",
  "apiExplorer.oauthHelp":
    "Solo i permessi della libreria. Le impostazioni dell'app e le operazioni sull'account non sono disponibili.",
  "apiExplorer.sessionHelp":
    "Usa la sessione corrente. Non servono credenziali né configurazione del client.",
  "settings.experimentalFeaturesLabel": "Abilita le funzionalità sperimentali",
  "settings.experimentalFeaturesHelp":
    "Mostra le funzionalità ancora in fase di completamento per tutti su questa istanza: lo spostamento dei titoli tra librerie e radici e le regole del ciclo di vita.",
  "settings.personalizedDiscoveryLabel": "Scoperta personalizzata",
  "settings.personalizedDiscoveryHelp":
    "Invia un riepilogo della tua libreria al gateway dei metadati in modo che Scoperta possa consigliare titoli in base a ciò che possiedi. Disattivala per limitare Scoperta ai feed pubblici.",
  "settings.disabledFacetsLabel": "Tipi di media",
  "settings.disabledFacetsHelp":
    "Disattiva un tipo di media per tutti. Scompare da navigazione, Scopri, ricerca e selettori, e le sue ricerche, scansioni e aggiornamenti si fermano. I titoli che hai già restano raggiungibili.",
  "settings.disabledFacetsLastEnabled":
    "Almeno un tipo di media deve restare attivo.",
  "settings.srrdbFilenameRecoveryLabel":
    "Recupera i nomi file offuscati da srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Quando un'importazione automatica da SABnzbd o NZBGet contiene file video con nomi offuscati, Scryer invia il checksum CRC-32 e la dimensione di ogni file a srrdb.com, un servizio di terze parti, per cercare il nome originale. Non viene inviato nient'altro sulla tua libreria o sul file. I file sul disco non vengono mai rinominati.",
  "discovery.personalizedDisabled":
    "La scoperta personalizzata è disattivata per questa istanza.",
  "discovery.browseBy.action": "Azione",
  "discovery.browseBy.adventure": "Avventura",
  "discovery.browseBy.comedy": "Commedia",
  "discovery.browseBy.crime": "Poliziesco",
  "discovery.browseBy.documentary": "Documentari",
  "discovery.browseBy.drama": "Drammatico",
  "discovery.browseBy.family": "Famiglia",
  "discovery.browseBy.fantasy": "Fantasy",
  "discovery.browseBy.history": "Storia",
  "discovery.browseBy.horror": "Horror",
  "discovery.browseBy.mystery": "Mistero",
  "discovery.browseBy.romance": "Romantico",
  "discovery.browseBy.science-fiction": "Fantascienza",
  "discovery.browseBy.thriller": "Thriller",
  "discovery.browseBy.war": "Guerra",
  "discovery.browseBy.western": "Western",
  "discovery.browseBy.sports": "Sport",
  "discovery.browseBy.supernatural": "Soprannaturale",
  "discovery.browseBy.coming-of-age": "Romanzo di formazione",
  "discovery.browseBy.found-family": "Famiglia ritrovata",
  "discovery.browseBy.revenge": "Vendetta",
  "discovery.browseBy.heist": "Colpi grossi",
  "discovery.browseBy.time-travel": "Viaggi nel tempo",
  "discovery.browseBy.dystopia": "Distopia",
  "discovery.browseBy.cyberpunk": "Cyberpunk",
  "discovery.browseBy.superhero": "Supereroi",
  "discovery.browseBy.vampire": "Vampiri",
  "discovery.browseBy.zombie": "Zombie",
  "discovery.browseBy.survival": "Sopravvivenza",
  "discovery.browseBy.space": "Spazio",
  "discovery.browseBy.detective": "Investigatori",
  "discovery.browseBy.organized-crime": "Crimine organizzato",
  "discovery.browseBy.period-drama": "Drammi in costume",
  "discovery.browseBy.psychological": "Psicologico",
  "discovery.browseBy.mythology": "Mitologia",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Arti marziali",
  "discovery.browseBy.music": "Musica",
  "discovery.browseBy.workplace": "Ambiente di lavoro",
  "discovery.browseBy.medical": "Medico",
  "discovery.browseBy.military": "Militare",
  "discovery.browseBy.spy": "Spie",
  "discovery.browseBy.royal-politics": "Intrighi di corte",
  "discovery.browseBy.first-love": "Primo amore",
  "discovery.browseBy.forbidden-love": "Amore proibito",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Samurai",
  "discovery.browseBy.magical-girl": "Majokko",
  "discovery.browseBy.genreHeading": "Sfoglia per genere",
  "discovery.browseBy.themeHeading": "Sfoglia per tema",
  "discovery.browseBy.titleCount": "{{count}} titoli",
  "discovery.railScroll.right": "{{heading}}: scorri a destra",
  "discovery.railScroll.left": "{{heading}}: scorri a sinistra",
  "discovery.section.seeAll": "Vedi tutto",
  "discovery.section.seeAllLabel": "Vedi tutto: {{section}}",
  "discovery.section.backToDiscovery": "Torna a Scopri",
  "discovery.section.titleCount": "{{count}} titoli",
  "discovery.section.sortLabel": "Ordina per",
  "discovery.section.sort.relevance": "Pertinenza",
  "discovery.section.sort.popularity": "Popolarità",
  "discovery.section.sort.rating": "Valutazione",
  "discovery.section.sort.releaseDate": "Data di uscita",
  "discovery.section.sort.title": "Titolo",
  "discovery.section.hideOwned": "Nascondi posseduti",
  "discovery.section.hideRequested": "Nascondi richiesti",
  "discovery.section.empty": "Nessun titolo corrisponde a questi filtri.",
  "discovery.section.loadMore": "Carica altri",
  "discovery.section.preferenceSaveFailed":
    "Impossibile salvare la preferenza della griglia.",
  "discovery.section.fromYourWatchlist": "Dalla tua lista da guardare",
  "discovery.section.almostComplete": "Quasi completi",
  "discovery.section.nextAnimeSeason": "Prossima stagione anime",
  "discovery.section.popularInAnime": "Popolari negli anime",
  "discovery.section.thisSeasonInAnime": "Questa stagione negli anime",
  "discovery.section.comingSoonMovies": "In arrivo: film",
  "discovery.section.comingSoonSeries": "In arrivo: serie",
  "discovery.section.topRatedForYou": "I più votati per te",
  "discovery.section.topRated": "I più votati",
  "discovery.section.recommended": "Consigliati",
  "discovery.notInterested": "Non mi interessa",
  "discovery.hiddenTitles": "Titoli nascosti",
  "discovery.showHidden": "Mostra nascosti",
  "discovery.updatePending": "Aggiornamento in sospeso",
  "discovery.updatePendingHint":
    "Le nuove modifiche alla libreria appariranno dopo la prossima sincronizzazione.",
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
  "settings.generalSaved": "Impostazioni generali salvate.",
  "settings.historyRetentionValidation":
    "I giorni di conservazione della cronologia devono essere almeno 1, a meno che la cronologia non venga conservata per sempre.",
  "settings.imageCacheTitle": "Cache delle immagini",
  "settings.imageCacheMaxSizeLabel": "Dimensione della cache delle immagini",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES è attiva. Vale il suo valore; il limite salvato si applica dopo la rimozione della variabile d'ambiente.",
  "settings.imageCacheMaxSizeValidation":
    "La dimensione massima della cache delle immagini deve essere di almeno 1 MiB.",
  "settings.clearImageCache": "Svuota la cache delle immagini",
  "settings.clearingImageCache": "Svuotamento della cache delle immagini…",
  "settings.imageCacheClearQueued":
    "Reimpostazione della cache delle immagini in coda.",
  "settings.pluginHttpTrustTitle": "Certificati HTTPS attendibili per i plugin",
  "settings.pluginHttpTrustAdvancedLabel": "Funzione avanzata",
  "settings.pluginHttpTrustStoredCount": "{{count}} salvati",
  "settings.pluginHttpTrustDescription":
    "Estende l'attendibilità HTTPS in uscita dei plugin WASM con autorità di certificazione private o autogestite aggiuntive.",
  "settings.pluginHttpTrustWarningTitle":
    "Usalo solo se ti fidi dell'autorità di certificazione",
  "settings.pluginHttpTrustWarningBody":
    "Questi certificati estendono l'attendibilità HTTPS per le richieste in uscita dei plugin. Carica solo file di autorità di certificazione che controlli o di cui ti fidi esplicitamente.",
  "settings.pluginHttpTrustUploadButton": "Carica certificati attendibili",
  "settings.pluginHttpTrustClearButton": "Cancella tutto",
  "settings.pluginHttpTrustEmpty":
    "Nessun certificato attendibile aggiuntivo caricato.",
  "settings.pluginHttpTrustEntryLabel": "Certificato attendibile",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "Il file caricato non conteneva un blocco di certificato PEM né un certificato DER.",
  "settings.pluginHttpTrustUploadTrailingText":
    "Il file PEM caricato conteneva testo inatteso che non è un certificato.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Impossibile analizzare il certificato caricato.",
  "settings.pluginHttpTrustUploadReadError":
    "Impossibile elaborare il file del certificato caricato.",
  "settings.languageChangeTitle": "Cambia lingua",
  "settings.languageChangeWarning":
    "Il passaggio a {{language}} scaricherà nuovamente i metadati per tutti i titoli nella tua libreria (nomi, descrizioni, ordinamento dei titoli) nella nuova lingua. L'operazione potrebbe richiedere diversi minuti a seconda delle dimensioni della libreria. L'interfaccia cambierà immediatamente.",
  "settings.languageChangeConfirm": "Cambia lingua",
  "settings.metadataRehydrationStarted":
    "È iniziata la reidratazione dei metadati. I titoli verranno aggiornati in background.",
  "settings.metadataLanguageMismatch":
    "Titoli e descrizioni vengono recuperati in questa lingua: {{current}}.",
  "settings.metadataLanguageApply": "Usa {{language}} per i metadati",
  "theme.label": "Tema",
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
    "Non lo trovi? Prova un altro termine o controlla gli indexer.",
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
    "Usa un termine più ampio prima di controllare gli indexer per titoli assenti dai metadati.",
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
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Nessuna data di uscita è ancora nota. Le ricerche automatiche attendono finché non lo sarà.",
  "search.addConfigMonitorType": "Tipo di monitoraggio",
  "search.addConfigNoQualityProfiles": "Nessun profilo qualità configurato.",
  "search.seasonFolder.enabled": "Abilitato",
  "search.seasonFolder.disabled": "Disabilitato",
  "search.monitorType.monitored": "Monitorato",
  "search.monitorType.unmonitored": "Non monitorato",
  "search.monitorType.futureEpisodes": "Episodi futuri",
  "search.monitorType.missingAndFutureEpisodes": "Episodi mancanti + futuri",
  "search.monitorType.allEpisodes": "Tutti gli episodi",
  "search.monitorType.firstSeason": "Prima stagione",
  "search.monitorType.pilot": "Episodio pilota",
  "search.monitorType.allSeasonPilots": "Primo episodio di ogni stagione",
  "search.monitorType.none": "Nessuno",
  "search.monitorType.advanced": "Avanzato",
  "monitorSelection.seasons": "Stagioni",
  "monitorSelection.seriesMovies": "Film della serie",
  "monitorSelection.specials": "Speciali",
  "monitorSelection.season": "Stagione {{number}}",
  "monitorSelection.seasonNamed": "Stagione {{number}}: {{name}}",
  "monitorSelection.selectAll": "Seleziona tutto",
  "monitorSelection.clear": "Cancella",
  "monitorSelection.retry": "Riprova",
  "monitorSelection.loading": "Caricamento delle stagioni…",
  "monitorSelection.loadFailed":
    "Impossibile caricare le stagioni di questo titolo.",
  "monitorSelection.noSeasons":
    "Non sono state restituite stagioni per questo titolo.",
  "monitorSelection.unavailable":
    "Il monitoraggio avanzato richiede un abbinamento TVDB, che questo risultato non ha.",
  "monitorSelection.emptyHint":
    "Scegli almeno una stagione o un film della serie.",
  "monitorSelection.summaryPrefix": "Richiesto: {{selection}}",
  "monitorSelection.summaryMovies": "Film: {{movies}}",
  "search.adding": "Aggiunta…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Serie",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Ricerca metadati",

  "toast.catalogAdded": "Aggiunto al catalogo",
  "toast.catalogAddedAutoSearch": "Ricerca automatica in coda.",
  "toast.releaseGrabbed": "Release acquisita",
  "toast.titleImported": "Titolo importato",
  "toast.viewInCatalog": "Vedi nel catalogo",
  "toast.viewInActivity": "Vedi nell’attività",

  "label.back": "Indietro",
  "label.close": "Chiudi",
  "label.copy": "Copia",
  "label.copied": "Copiato",
  "label.dismiss": "Chiudi",
  "pwa.offline":
    "Sei offline. Alcune funzionalità potrebbero non essere disponibili.",
  "pwa.installApp": "Installa Scryer",
  "pwa.iosInstallHint":
    'Tocca il pulsante di condivisione e seleziona "Aggiungi alla schermata Home" per installare.',
  "smgUpgrade.deprecatedTitle": "Aggiornamento di Scryer consigliato",
  "smgUpgrade.deprecatedBody":
    "Questa versione di Scryer è vicina alla fine del supporto. Aggiorna presto per continuare a usare Scryer.",
  "smgUpgrade.blockedTitle": "Aggiornamento di Scryer necessario",
  "smgUpgrade.blockedBody":
    "Questa versione di Scryer non è più supportata. Aggiorna ora per continuare a usare Scryer.",
  "smgUpgrade.minimumVersion": "Versione minima supportata: {{version}}",
  "smgUpgrade.deadline": "Fine del supporto: {{date}}",
  "smgUpdate.title": "Aggiornamento di Scryer disponibile",
  "smgUpdate.body": "Stai usando {{current}}. L'ultima versione è {{latest}}.",
  "smgUpdate.releaseNotes": "Note di rilascio",
  "title.addAndQueue": "Aggiungi titolo e accoda",
  "title.addToCatalog": "Aggiungi al catalogo",
  "title.name": "Nome titolo",
  "title.namePlaceholder": "Cerca su TVDB per titolo",
  "title.facet": "Tipo",
  "title.manageMovies": "Gestisci film",
  "title.manageSeries": "Gestisci serie",
  "title.manageAnime": "Gestisci anime",
  "title.monitored": "Monitorato",
  "title.unmonitored": "Non monitorato",
  "title.ended": "Finito",
  "title.continuing": "In Corso",
  "title.upcoming": "In arrivo",
  "title.backToFacet": "Torna a {{facet}}",
  "title.notFound": "Titolo non trovato.",
  "title.noPoster": "Nessun poster",
  "title.addedAt": "Aggiunto il {{date}}",
  "title.monitorAction": "Monitora",
  "title.unmonitorAction": "Rimuovi monitoraggio",
  "title.renameAction": "Rinomina",
  "title.moveAction": "Sposta",
  "title.filterPlaceholder": "Filtra titoli gestiti",
  "title.loading": "Nessun dato caricato",
  "title.noManaged": "Nessun titolo trovato per questa sezione.",
  "title.statusTemplate": "Caricati {{count}} titolo/i.",
  "title.contextPanelTitle": "Dettagli titolo",
  "title.contextTitleList": "Elenco dei titoli",
  "title.contextListDisclosure": "Elenco",
  "title.showTitleList": "Mostra elenco",
  "title.sortBy": "Ordina per",
  "title.sortAscending": "Crescente",
  "title.sortDescending": "Decrescente",
  "title.sameFilmAsSeriesMovie":
    "Tracciato anche come film della serie di {{titles}}.",
  "title.sameFilmAsMovieTitle": "Tracciato anche come film: {{titles}}.",
  "title.sameFilmBeforeAdd":
    "Già tracciato come film della serie di {{titles}}.",
  "title.sameFilmMarker": "Tracciato anche come film",
  "title.hideTitleList": "Nascondi elenco",
  "title.contextForYouTitle": "Scopri",
  "title.contextForYouTop": "Top",
  "title.contextPopular": "Popolari",
  "title.contextForYouTopMoviesThisWeek": "Film top della settimana",
  "title.contextForYouTopSeriesThisWeek": "Serie top della settimana",
  "title.contextForYouTopAnimeThisWeek": "Anime top della settimana",
  "title.contextForYouGenre": "Perché ti piace {{genre}}",
  "title.contextForYouTag": "Perché ti piace {{tag}}",
  "title.contextForYouAcclaimed": "Acclamati - Non nella tua libreria",
  "title.contextForYouCompleteCollection": "Completa la collezione",
  "title.contextForYouReasonTop": "Forte affinità con la libreria",
  "title.contextForYouReasonWeekly": "Segnale settimanale della libreria",
  "title.contextForYouReasonGenre": "In linea con il tuo scaffale {{genre}}",
  "title.contextForYouReasonTag": "In linea con il tuo scaffale {{tag}}",
  "title.contextForYouReasonAcclaimed":
    "Molto apprezzato e non nella tua libreria",
  "title.contextForYouReasonCollection": "Parte di una collezione che possiedi",
  "title.contextForYouEmptyTitle": "Ancora nessun consiglio",
  "title.contextForYouEmptyBody":
    "Aggiungi o scansiona titoli per creare questa vista libreria.",
  "title.topBilledCast": "Cast principale",
  "title.dubCast": "Cast di doppiaggio",
  "title.dubCastLanguage": "Lingua",
  "title.contextMoreLikeThis": "Titoli simili",
  "title.contextBlockedReleases": "Release bloccate",
  "title.clearBlockedRelease": "Rimuovi {{releaseName}} dalla lista di blocco",
  "title.clearBlockedReleaseHint":
    "Rimuovi questa release dalla lista di blocco perché possa essere acquisita di nuovo",
  "title.markedBadFile": "Segnato come difettoso",
  "title.badFileEntry": "File difettoso ({{size}})",
  "title.unmarkBadFile": "Togli il segno di difettoso da {{releaseName}}",
  "title.unmarkBadFileAction": "Togli segno di difettoso",
  "title.unmarkBadFileHint":
    "Togli il segno a questo file perché lo stesso contenuto possa essere importato di nuovo.",
  "title.contextAdded": "Aggiunto",
  "title.columns": "Colonne",
  "title.toggleColumns": "Mostra/nascondi colonne",
  "title.table.groupCore": "Principali",
  "title.table.groupRatings": "Valutazioni",
  "title.table.groupMedia": "Media",
  "title.table.groupOperational": "Operative",
  "title.table.facet": "Tipo",
  "title.table.library": "Libreria",
  "title.table.monitored": "Monitorato",
  "title.table.qualityTier": "Qualità",
  "title.table.profile": "Profilo",
  "title.table.episodes": "Episodi",
  "title.table.year": "Anno",
  "title.table.runtime": "Durata",
  "title.table.avgRuntime": "Durata media",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} episodi",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} episodi (totale: {{total}})",
  "title.table.status": "Stato",
  "title.table.root": "Radice",
  "title.table.popularity": "Popolarità",
  "title.table.resolution": "Risoluzione",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Codec audio",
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
  "title.bulkSelectionCount": "{{count}} selezionati",
  "title.bulkSelectionPanelTitle": "Selezione multipla",
  "title.bulkEditTitle": "Modifica titoli selezionati",
  "title.bulkEditDescription":
    "Applica le modifiche a {{count}} titoli selezionati.",
  "title.bulkDeleteTitle": "Elimina titoli selezionati",
  "title.bulkDeleteDescription":
    "Rimuovi {{count}} titoli selezionati dal catalogo.",
  "title.bulkRenameTitle": "Rinomina titoli selezionati",
  "title.bulkRenameDescription":
    "Visualizza in anteprima e applica la rinomina di {{count}} titoli selezionati.",
  "title.selectTitle": "Seleziona {{name}}",
  "title.selectAllTitles": "Seleziona tutti i titoli visibili",
  "title.seasonMonitored": "Stagione monitorata",
  "title.episodeMonitored": "Episodio monitorato",
  "title.seriesMovieMonitored": "Film della serie monitorato",
  "title.deleteFilesOnDisk": "Elimina file sul disco",
  "title.seasonsAndEpisodes": "Stagioni ed episodi",
  "title.noTrackedSeasons":
    "Nessuna stagione è ancora monitorata per questa serie.",
  "title.fetchingData": "Recupero dati",
  "title.files": "File",
  "title.noFilesTracked": "Nessun file tracciato.",
  "title.noFilesTrackedHint":
    "Esegui una scansione della libreria per rilevare i file presenti sul disco.",
  "title.configureRootFoldersHint":
    "Configura le cartelle radice dei dati nelle impostazioni di questa sezione prima di analizzare questa libreria.",
  "title.invalidRootFoldersTitle": "Una o più cartelle radice non sono valide.",
  "title.invalidRootFoldersHint":
    "Correggi le cartelle radice dei dati configurate nelle impostazioni del tipo prima di eseguire una scansione della libreria.",
  "title.configureRootFoldersButton": "Configura cartelle radice",
  "title.descriptionUnavailable": "Nessuna descrizione disponibile.",
  "title.canon": "Canonico",
  "title.mixed": "Misto",
  "title.specials": "Speciali",
  "title.seasonNumber": "Stagione {{number}}",
  "title.episodeRange": "Episodi {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} episodio",
  "title.episodeCountOther": "{{count}} episodi",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} release · {{indexerCount}} indexer interrogati",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} release · {{done}}/{{total}} indexer",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} release · {{searched}}/{{total}} indexer interrogati",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} indexer non riusciti: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} indexer saltati: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} indexer interrogati solo in parte, oltre il loro budget di query: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: può essere interrogato di nuovo tra {{seconds}} s",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "{{count}} release Usenet nascoste, nessun client di download Usenet attivo: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "{{count}} release torrent nascoste, nessun client di download torrent attivo: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "{{count}} release a download diretto nascoste, nessun client di download HTTP attivo: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "{{count}} release Usenet nascoste, il plugin di un client di download attivo non è caricato: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "{{count}} release torrent nascoste, il plugin di un client di download attivo non è caricato: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "{{count}} release a download diretto nascoste, il plugin di un client di download attivo non è caricato: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "{{count}} release nascoste, nessun client di download attivo le accetta: {{names}}",
  "title.noReleasesFound": "Nessun rilascio trovato per {{name}}.",
  "title.searchNeedsDownloadClientTitle":
    "La ricerca richiede un client di download",
  "title.searchNeedsDownloadClientDescription":
    "Configura almeno un client di download prima di usare la ricerca o la ricerca interattiva da questa pagina del titolo.",
  "title.searchNeedsDownloadClientAction": "Apri client di download",
  "title.qualityProfile": "Profilo qualità",
  "title.rootFolder": "Cartella radice",
  "title.catalogFilters.allRootFolders": "Tutte le cartelle radice",
  "title.catalogFilters.selectedCount": "{{count}} selezionati",
  "title.catalogFilters.minimumYear": "Anno di uscita minimo",
  "title.catalogFilters.maximumYear": "Anno di uscita massimo",
  "title.catalogFilters.loadError":
    "Impossibile aggiornare le opzioni dei filtri.",
  "title.catalogFilters.retry": "Riprova a caricare le opzioni dei filtri",
  "title.defaultRootFolder": "Predefinita ({{path}})",
  "title.inheritDefault": "Eredita predefinito",
  "title.inheritQualityProfile": "Eredita ({{name}})",
  "title.monitoredSection": "{{facet}} monitorati",
  "title.searchReleasesAction": "Cerca release",
  "title.queueLatest": "Accoda ultimo",
  "search.addConfigRequiredAudio": "Lingua audio richiesta",
  "search.addConfigPreferredAudio": "Lingua audio preferita",
  "search.addConfigAudioChoose": "Scegli le lingue",
  "search.addConfigAudioRequireNone": "Non richiederne nessuna",
  "search.addConfigInheritLibrary": "Eredita dalla libreria",
  "title.preferredAudioLanguages": "Lingue audio preferite",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer non riconosce questa lingua audio.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "I backup automatici richiedono una chiave di backup.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "La chiave dei backup automatici non può essere cancellata mentre i backup automatici sono attivi. Disattiva prima i backup automatici.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "La chiave di backup automatico non può essere sostituita e cancellata nella stessa richiesta.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "La chiave di backup automatico deve contenere almeno 8 caratteri diversi da spazi.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "Il percorso di backup deve essere una directory.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "Il percorso di backup non è scrivibile.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Impossibile rimuovere questo profilo qualità perché è il predefinito globale.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Impossibile rimuovere questo profilo qualità perché una libreria lo consente per le richieste.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Impossibile rimuovere questo profilo qualità perché una libreria lo usa.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Impossibile rimuovere questo profilo qualità perché è il profilo configurato per un tipo di media.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Impossibile rimuovere questo profilo qualità perché lo usano richieste di media in sospeso.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Impossibile rimuovere questo profilo qualità perché lo usano dei titoli.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Impossibile salvare e reimpostare insieme i proxy attendibili.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Le colonne della vista del catalogo devono corrispondere alla classe di dispositivo e al tipo salvati.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "Il pacchetto di certificati attendibili non conteneva alcun certificato X.509 leggibile.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Cambia la password dell'amministratore predefinito prima di attivare l'accesso tramite modulo.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Configura l'accesso di un amministratore completo attivo prima di attivare l'accesso tramite modulo.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Il limite di ambito per ciclo della convergenza deve essere almeno 1.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Questo tipo di media non ha una libreria predefinita.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "La disponibilità predefinita dei film deve essere announced, in_cinemas o released.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "L'ID del profilo di ritardo è obbligatorio.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Un profilo di ritardo indica una libreria sconosciuta.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Profilo di ritardo non trovato.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Ogni voce di routing dei client di download deve indicare un client di download.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Ogni voce di certificato attendibile deve contenere esattamente un certificato X.509.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Impossibile creare la directory di backup.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Impossibile analizzare il contenuto PEM finale del certificato attendibile.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Impossibile analizzare il blocco PEM del certificato attendibile.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Impossibile rimuovere il file di prova del percorso di backup.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "L'accesso tramite modulo non può essere disattivato mentre SCRYER_DISABLE_DEFAULT_ADMIN è true, perché l'uso senza accesso si basa sull'account amministratore predefinito; rimuovi prima quell'impostazione e riavvia.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "I giorni di conservazione della cronologia devono essere almeno 1.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "La dimensione massima della cache delle immagini deve essere di almeno 1 MiB.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Ogni voce di routing degli indexer deve indicare un indexer.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "La lingua deve essere un codice di lingua di al massimo 16 lettere, cifre o trattini.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "Non hai accesso a questa libreria.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "Libreria non trovata.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "Il limite è obbligatorio e deve essere maggiore di zero.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "È necessaria almeno una modifica alle impostazioni dei media.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "La lingua dei metadati deve essere una tra eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces o rus.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "«Monitora speciali e OVA» è disponibile solo per le librerie anime.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Le impostazioni della tabella dei film non possono includere la colonna degli episodi.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Le impostazioni di disponibilità dei film richiedono una libreria di film.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Le impostazioni di disponibilità dei film richiedono l'ambito film.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "Il mercato di uscita dei film deve essere un codice paese ISO-3166 di due lettere.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "L'interprete deve essere un percorso assoluto o il nome di un comando senza separatori di percorso.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "Il colore deve essere un colore esadecimale #RRGGBB.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "La lunghezza minima della password deve essere almeno 8.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "Il gruppo dei permessi non è valido: il suo ID numerico è fuori intervallo.",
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
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Due ID di profilo qualità differiscono solo per maiuscole e minuscole.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Questo ID di profilo qualità è ambiguo perché alcuni ID differiscono solo per maiuscole e minuscole.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "L'ID del profilo qualità è obbligatorio.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Profilo qualità non trovato.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "Il profilo qualità è sconosciuto.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "Il percorso del cestino non è sicuro o si sovrappone ai media gestiti.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "La conservazione nel cestino deve essere compresa tra 1 e 3650 giorni.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Un profilo qualità per le richieste è sconosciuto.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "Il limite di sicurezza della riconvergenza non può essere negativo.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Il percorso della cartella radice è obbligatorio.",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "È obbligatoria almeno una cartella radice.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Le cartelle delle stagioni sono valide solo per le librerie di serie e anime.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "I modelli delle cartelle delle stagioni sono supportati solo per serie e anime.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "La durata della sessione deve essere compresa tra 1 e 365 giorni.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "Il valore di questa impostazione non è valido. Una maschera dei permessi accetta un numero ottale di 3 o 4 cifre.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "L'origine è obbligatoria.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Le percentuali di punteggio minimo dei sottotitoli devono essere comprese tra 0 e 100.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "L'intervallo di ricerca dei sottotitoli deve essere di almeno 1 ora.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "Lo scostamento massimo della sincronizzazione dei sottotitoli non può essere negativo.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Le percentuali di soglia della sincronizzazione dei sottotitoli devono essere comprese tra 0 e 100.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "L'ordine delle colonne della tabella deve essere maggiore o uguale a 0.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Una colonna della tabella non è supportata.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "L'aggiornamento della cache delle immagini dei titoli è già in esecuzione.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "Il pacchetto di certificati attendibili deve contenere certificati X.509 codificati in PEM.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "Il pacchetto di certificati attendibili può contenere solo blocchi PEM di certificati X.509.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Almeno un tipo di media deve restare visibile.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Almeno un tipo di media deve restare attivo.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Questo tipo di media è disattivato per questa istanza.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "Le impostazioni delle colonne di una tabella elencano la stessa colonna più di una volta.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "Non hai il permesso di visualizzare i profili qualità.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "Non hai il permesso di visualizzare le impostazioni del cestino.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "Non hai il permesso di visualizzare le impostazioni di verifica.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "Il plugin di archivio non supporta questo formato di archivio di sottotitoli.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "L'output del plugin di archivio è uscito dalla radice di output.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "L'archivio dei sottotitoli non conteneva un file di sottotitoli supportato.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "File troppo piccolo per l'hash dei sottotitoli.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND":
    "File multimediale non trovato.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Non è configurato alcun provider di sottotitoli attivo.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Il file di sottotitoli affiancato non deve essere un collegamento simbolico.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "L'archivio dei sottotitoli contiene troppi file.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "L'archivio dei sottotitoli contiene più file di sottotitoli con la stessa priorità.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Gli artefatti dei sottotitoli contengono troppi file.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "L'artefatto dei sottotitoli supera i limiti di annidamento o di input.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "L'artefatto dei sottotitoli, una volta espanso, supera il limite di 128 MiB.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Formato dell'artefatto dei sottotitoli non supportato.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Formato dei sottotitoli non supportato.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Codice lingua dei sottotitoli non valido.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Nessun plugin di sottotitoli installato supporta questo tipo di provider.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Devi fornire almeno un campo di configurazione del provider di sottotitoli.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Le impostazioni del provider di sottotitoli devono essere un oggetto JSON valido.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "Il nome della configurazione del provider di sottotitoli non può essere vuoto.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Configurazione del provider di sottotitoli non trovata.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Questo provider di sottotitoli non è configurato.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Il tipo di provider di sottotitoli non può essere vuoto.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "Il file di sottotitoli affiancato è cambiato durante l'analisi del contenuto.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Il file di sottotitoli affiancato supera il limite di dimensione per l'analisi del contenuto.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Il file di sottotitoli affiancato deve essere un file normale.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "Titolo non trovato.",
  "error.reason.TITLE_NOT_FOUND": "Impossibile trovare il titolo.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "La ricerca del ciclo di vita richiede una ricevuta accettata per l'esecuzione del job di acquisizione.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "La pulizia manuale richiede titolo e tipo.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "Il download è in attesa della riconciliazione del nuovo tentativo.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "Il vincolo del download è cambiato durante il nuovo tentativo; è necessaria una riconciliazione.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Questo download non ha ancora un'identità stabile; le sue origini restano trattenute.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "Il nuovo tentativo di download non controlla più questo job.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Impossibile trovare l'invio del download.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND":
    "Impossibile trovare l'importazione.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "L'importazione è cambiata mentre ne veniva richiesto il rilascio; aggiorna la coda.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "Impossibile trovare il download del nuovo tentativo di importazione.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Questo download è ancora in fase di importazione; rilascia le sue origini al termine.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Un'altra importazione di questo download trattiene le sue origini; aggiorna la coda.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND":
    "Impossibile trovare l'operazione.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "Il nuovo tentativo con password è in attesa di riconciliazione; vincolo conservato.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "La risposta al nuovo tentativo appartiene a un altro download; è necessaria una riconciliazione.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "La risposta al nuovo tentativo è in conflitto con l'avanzamento osservato; è necessaria una riconciliazione.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "La pulizia delle origini controlla già questo download.",
  "error.ruleUnknownInputPath":
    "Percorso di input della regola sconosciuto: {{path}}. Scegli un campo documentato.",
  "error.ruleDynamicInputPath":
    "Questo percorso di input della regola non può essere risolto staticamente: {{path}}. Indica direttamente il campo.",
  "error.rulePackageRequired":
    "La regola deve dichiarare il pacchetto assegnato.",
  "error.ruleInputImportUnsupported":
    "Fai riferimento direttamente all'input della regola invece di importarlo con un altro nome.",
  "error.ruleActionValueNotLiteral":
    "Assegna a questa head un letterale semplice: una stringa tra virgolette, un numero intero per set_lease_days oppure un elenco di stringhe tra virgolette per le head dei tag e della lingua audio.",
  "error.ruleActionValueInvalid":
    "Il valore di questa head non è valido: un nome non può essere vuoto, i tag devono essere etichette di tag valide, una concessione va da 0 a 3650 giorni e i valori di monitoraggio e lingua devono essere tra quelli offerti da Scryer.",
  "error.ruleActionUnknownQualityProfile":
    "Nessun profilo qualità ha questo nome, quindi la regola non può applicarlo.",
  "error.ruleActionUndefinedTag":
    "Questo tag non è definito in Impostazioni › Tag, quindi viene scartato quando la regola si applica.",
  "settings.regoSnippet.shapeRequest":
    "Imposta la concessione scritta da un'approvazione quando un fatto è vero.",
  "settings.regoSnippet.tagRequest":
    "Aggiungi un tag al titolo richiesto quando un fatto è vero.",
  "error.ruleHostHelperRedefined":
    "days_since è fornito da Scryer e non può essere ridefinito. Dai un altro nome al tuo helper.",
  "error.ruleUnreferencedRule":
    "Questa regola non è un'azione e nient'altro nel sorgente la usa. Controlla l'ortografia se doveva essere un'azione.",
  "error.ruleMatchRequired":
    "Definisci una regola booleana match per questo criterio del ciclo di vita.",
  "error.ruleVoteRequired":
    "Definisci un voto (approve, deny o manual), un valore che determina l'approvazione oppure add_tags per questa regola delle richieste.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Scegli un'azione o una sequenza di azioni, non entrambe.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Scegli un'azione o una sequenza di azioni.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Usa un input di sequenza di azioni per creare una sequenza.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "La versione dello schema della sequenza di azioni non può essere negativa.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Un passaggio di rimozione dal monitoraggio accetta solo l'opzione dei discendenti.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Scegli se il passaggio di rimozione dal monitoraggio include i discendenti.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Un passaggio del profilo qualità accetta solo un profilo di destinazione.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Scegli un profilo qualità di destinazione per il passaggio.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Un passaggio di ricerca accetta solo una condizione di ricerca.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Scegli una condizione di ricerca per il passaggio.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Un passaggio dei tag accetta solo tag.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED":
    "Scegli i tag per il passaggio.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Questo passaggio dell'azione non accetta parametri.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Scegli una durata della concessione per l'anteprima oppure una concessione illimitata, non entrambe.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Scegli una disponibilità tra annunciato, al cinema o uscito.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "La disponibilità minima può essere impostata solo su un film.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Le cartelle delle stagioni possono essere impostate solo per serie o anime.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "La numerazione delle release può essere impostata solo per serie o anime.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "La numerazione della libreria può essere impostata solo per serie o anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "Il monitoraggio avanzato può essere impostato solo per serie o anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Scegli almeno una stagione o un film della serie per il monitoraggio avanzato.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Usa il monitoraggio avanzato per scegliere stagioni o film della serie.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Scegli una lingua dei metadati supportata.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Scegli al massimo 32 opzioni di ricerca.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Gli alias di ricerca devono contenere da 1 a 200 caratteri, senza caratteri di controllo.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Scegli una radice della libreria configurata.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Scegli una radice della libreria del titolo.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "La libreria del titolo non è disponibile.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Scegli una lingua di ricerca supportata.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "La configurazione deve essere un JSON valido.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "La configurazione delle notifiche deve essere un JSON valido.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Attiva l'accesso tramite modulo prima di attivare l'accesso tramite media server.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Usa una sessione OAuth per questa operazione.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING": "La directory non esiste.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "La directory non può essere letta.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "La directory non può essere aperta.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "La definizione dell'azione del ciclo di vita non è valida.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "L'esempio della regola delle richieste non è valido.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "La ricerca automatica richiede un titolo ed eventualmente una stagione, senza filtri dei ricercati.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Scegli un percorso di directory assoluto.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Scegli una directory.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer non riconosce la lingua audio di un percorso.",
  "lists.refusal.syncCapInvalid":
    "Il numero massimo di titoli per sincronizzazione deve essere almeno 1.",
  "lists.refusal.disabled":
    "Questa lista è disattivata. Attivala per sincronizzarla.",
  "lists.refusal.exclusionIdsRequired": "Un'esclusione richiede almeno un ID.",
  "lists.refusal.exclusionTitleRequired": "Un'esclusione richiede un titolo.",
  "lists.refusal.accountRequired": "Scegli un account collegato.",
  "lists.refusal.accountReconnectRequired":
    "Ricollega questo account per continuare a usarlo.",
  "lists.refusal.accountProviderMismatch":
    "Quell'account appartiene a un provider diverso.",
  "lists.refusal.accountIdentityMissing":
    "Il provider non ha indicato di chi sia questo account. Collegalo di nuovo.",
  "lists.refusal.accountIdentityUnverified":
    "Non è stato possibile verificare l'account. Ricollegalo.",
  "lists.refusal.accountLinkingUnsupported":
    "Questo provider non supporta il collegamento di un account.",
  "lists.refusal.accountLinkOriginInvalid":
    "Il collegamento dell'account non può partire da questo indirizzo.",
  "lists.refusal.accountLinksTooMany":
    "Troppi collegamenti di account sono in attesa di essere completati. Completane uno o attendi che scada, poi collegati di nuovo.",
  "lists.refusal.accountLinkResultInvalid":
    "La risposta del provider non era utilizzabile. Avvia di nuovo il collegamento.",
  "lists.refusal.accountLinkIssuerInvalid":
    "La risposta non proveniva dal provider. Avvia di nuovo il collegamento.",
  "lists.refusal.accountKeyUnsupported":
    "Gli account di questo provider non si collegano con una chiave.",
  "lists.refusal.accountKeyRequired":
    "Questo provider si collega con una tua chiave, ma il plugin del provider installato non la richiede. Un amministratore deve aggiornare il plugin.",
  "lists.refusal.accountKeyInvalid":
    "Non sembra una chiave. Incollala su una sola riga, senza spazi.",
  "lists.refusal.accountKeyRejected":
    "Il provider non ha accettato quella chiave. Controlla di averla copiata per intero, poi riprova.",
  "lists.refusal.accountAuthUnavailable":
    "I collegamenti degli account non sono disponibili su questo server.",
  "lists.refusal.accountAuthAccessDenied":
    "Il provider non ha concesso l'accesso. Collegati di nuovo e approva la richiesta.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "Il provider non ha accettato l'approvazione. Avvia di nuovo il collegamento.",
  "lists.refusal.accountAuthBusy":
    "Scryer sta gestendo troppi collegamenti di account in questo momento. Riprova tra poco.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Il servizio di accesso di Scryer non è riuscito a confermare questo server. Riprova tra qualche minuto. Se continua a succedere, un amministratore dovrebbe verificare che l'orologio del server sia corretto e che il server possa raggiungere internet.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "L'app di questo server per il provider ha un indirizzo di callback che non corrisponde all'indirizzo da cui è aperto Scryer. Un amministratore deve correggerlo nelle impostazioni del provider.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "La risposta del provider non era utilizzabile. Avvia di nuovo il collegamento.",
  "lists.refusal.accountAuthInvalidRequest":
    "La richiesta di collegamento non era utilizzabile. Avvia di nuovo il collegamento.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Questo provider non è ancora configurato per il collegamento degli account. Un amministratore deve completarne la configurazione.",
  "lists.refusal.accountAuthProviderRejected":
    "Il provider ha rifiutato il collegamento. Avvia di nuovo il collegamento.",
  "lists.refusal.accountAuthProviderUnavailable":
    "Il provider non risponde al momento. Riprova più tardi.",
  "lists.refusal.accountAuthRateLimited":
    "Il provider ha chiesto a Scryer di rallentare. Attendi un minuto, poi riprova.",
  "lists.refusal.accountAuthReconnectRequired":
    "Il provider non accetta più questo accesso. Avvia di nuovo il collegamento.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Il servizio di accesso di Scryer non risponde al momento. Riprova più tardi.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Questo server non è riuscito a raggiungere il provider. Controlla la sua connessione a internet, poi riprova.",
  "lists.refusal.accountAuthUnsupported":
    "Gli account di questo provider non possono essere collegati in questo modo.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Questo provider non accetta un'app tua. Un amministratore deve rimuoverla dalle impostazioni del provider.",
  "lists.refusal.providerAppUnsupported":
    "Questo provider non accetta un'app tua.",
  "lists.refusal.providerAppRedirectInvalid":
    "L'URI di reindirizzamento non è un URL valido.",
  "lists.refusal.providerAppIncomplete":
    "Un'app del provider richiede un client ID, un secret dove il provider lo richiede e un URI di callback dell'account valido.",
  "requests.requestedAudioLanguages": "Lingue audio richieste",
  "requests.requestedRequiredAudio": "Richieste: {{languages}}",
  "requests.requestedPreferredAudio": "Preferite: {{languages}}",
  "requests.requestedMonitorType": "Monitoraggio richiesto",
  "requests.libraryDefaultProfile": "Predefinito della libreria",
  "requests.updated": "Aggiornata",
  "requests.status.pending": "In sospeso",
  "requests.status.approved": "Approvata",
  "requests.status.canceled": "Annullata",
  "status.requestApproved": "{{name}} approvato.",
  "status.requestApprovedSearchFailed":
    "{{name}} approvato, ma la ricerca dei ricercati non è stata accodata: {{error}}",
  "status.requestDismissed": "Richiesta per {{name}} ignorata.",
  "status.requestUpdated": "Richiesta per {{name}} aggiornata.",
  "status.requestCanceled": "Richiesta per {{name}} annullata.",
  "title.requiredAudioLanguages": "Lingue audio richieste",
  "title.originalAudioLanguagePerTitle": "Lingua originale (per titolo)",
  "title.requiredAudioLanguagesFacetInfo":
    "Queste lingue vengono applicate durante la selezione del rilascio e la convalida dell'importazione per questo aspetto.",
  "title.fixMatchHeading": "Correggi la corrispondenza dei metadati",
  "title.fixMatchAction": "Correggi la corrispondenza",
  "title.fixMatchDescriptionMovie":
    "Correggi l'abbinamento TVDB di questo film. Il titolo locale e il nome della cartella restano invariati.",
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
  "pendingImports.ownershipConflictHelp":
    "Questo titolo è assegnato a {{folder}}. Sposta lì i file di questa cartella oppure elimina la cartella duplicata, poi esegui di nuovo la scansione.",
  "pendingImports.bindEpisodes": "Associa episodi",
  "pendingImports.bindPreviewLoadFailed":
    "Impossibile caricare l'anteprima dell'associazione",
  "pendingImports.bindFailed":
    "Impossibile associare l'importazione in sospeso.",
  "pendingImports.selectAtLeastOneEpisode": "Seleziona almeno un episodio.",
  "pendingImports.loadingEpisodeBindings":
    "Caricamento delle associazioni degli episodi...",
  "pendingImports.parsedHints": "Indizi rilevati:",
  "pendingImports.parsedHintSeason": " stagione {{season}}",
  "pendingImports.parsedHintEpisodes": " • episodi {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • assoluto {{absolute}}",
  "pendingImports.useSuggested": "Usa suggeriti",
  "pendingImports.specials": "Speciali",
  "pendingImports.seasonNumber": "Stagione {{number}}",
  "pendingImports.selectSeason": "Seleziona stagione",
  "pendingImports.bindSelectedEpisodes": "Associa episodi selezionati",
  "pendingImports.episodeNumberLabel": "Episodio {{number}}",
  "pendingImports.title": "Importazioni in sospeso",
  "pendingImports.description":
    "Risolvi gli elementi su disco senza corrispondenza per {{facet}} selezionando la corrispondenza dei metadati corretta.",
  "pendingImports.unresolvedCountOne": "1 non risolto",
  "pendingImports.unresolvedCountOther": "{{count}} non risolti",
  "pendingImports.loading": "Caricamento delle importazioni in sospeso…",
  "pendingImports.loadFailed":
    "Impossibile caricare le importazioni in sospeso.",
  "pendingImports.empty": "Nessuna importazione in sospeso per questo aspetto.",
  "pendingImports.path": "Percorso",
  "pendingImports.searchPlaceholder": "Cerca titoli di metadati",
  "pendingImports.searchYearLabel": "Anno",
  "pendingImports.searchYearPlaceholder": "Anno",
  "pendingImports.searchYearClear": "Cancella anno",
  "pendingImports.searchYearHint":
    "L'anno proviene dalla scansione. Cancellalo per ampliare la ricerca quando l'anno nel nome del file è sbagliato.",
  "pendingImports.searching": "Ricerca metadati…",
  "pendingImports.searchFailed": "Impossibile cercare i metadati.",
  "pendingImports.searchRequestFailed":
    "Ricerca dei metadati non riuscita: {{error}}",
  "pendingImports.noSearchResults":
    "Nessuna corrispondenza di metadati trovata.",
  "pendingImports.searchAction": "Cerca e abbina",
  "pendingImports.match": "Abbina",
  "pendingImports.alreadyInLibrary": "Già in questa libreria",
  "pendingImports.attachToExistingTitle": "Associa a un titolo esistente",
  "pendingImports.attachSuccess":
    "Importazione in sospeso associata a {{name}}.",
  "pendingImports.ignoredSection": "Importazioni ignorate",
  "pendingImports.ignore": "Ignora",
  "pendingImports.ignoreConfirmTitle": "Ignorare l'importazione?",
  "pendingImports.selectItem": "Seleziona {{name}}",
  "pendingImports.selectAll": "Seleziona tutte le importazioni",
  "pendingImports.bulkIgnoreConfirmTitle":
    "Ignorare le importazioni selezionate?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "Spostare {{count}} importazioni selezionate in Importazioni ignorate?",
  "pendingImports.bulkIgnoreResult":
    "{{ignored}} importazioni ignorate; {{failed}} non riuscite.",
  "pendingImports.ignoreSuccess": "Importazione ignorata per {{name}}.",
  "pendingImports.ignoreFailed":
    "Impossibile ignorare l'importazione in sospeso.",
  "pendingImports.resolveSuccess":
    "Risolta l'importazione in sospeso per {{name}}.",
  "pendingImports.resolveFailed":
    "Impossibile risolvere l'importazione in sospeso.",
  "pendingImports.prev": "Precedente",
  "pendingImports.next": "Prossimo",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Libreria:",
  "pendingImports.knownTitle": "Titolo noto:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "La cartella del titolo deve essere recuperata",
  "pendingImports.invalidOwnershipHelp":
    "Questo titolo rivendica erroneamente una radice della libreria o la sua cartella superiore. Controlla il recupero della cartella del titolo in Attività. I file originali sono conservati; non spostare file nella radice registrata.",
  "pendingImports.reason.title_already_owns_another_folder":
    "Il titolo possiede già un'altra cartella",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "La ricerca dei metadati non ha risolto l'ID esterno di questa cartella; la prossima scansione riproverà",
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
  "nzb.currentFile": "File corrente",
  "nzb.searchFailed": "Ricerca release non riuscita.",
  "nzb.queue": "Coda",
  "nzb.movieAvailabilityWarning":
    "La ricerca automatica è in attesa: {{reason}}",
  "nzb.queueAdditionalFile": "Accoda come file aggiuntivo",
  "nzb.noConsideredResults": "Nessuna release ha superato il profilo qualità.",
  "nzb.showScoringLog": "Mostra log valutazione",
  "nzb.hideScoringLog": "Nascondi log valutazione",
  "nzb.score": "Punteggio",
  "nzb.recommended": "Consigliato",
  "nzb.size": "Dimensione",
  "nzb.scoringLog": "Log valutazione",
  "nzb.total": "Totale",
  "media.posterAlt": "Locandina di {{name}}",
  "activity.filterBarLabel": "Filtro delle attività di download",
  "activity.import": "Importazione",
  "activity.activity": "Attività",
  "media.posterCountdown.leavingToday": "In uscita oggi",
  "media.posterCountdown.leavingTomorrow": "In uscita domani",
  "media.posterCountdown.leavingInDays": "In uscita tra {{count}} giorni",
  "media.posterCountdown.leavingInDays.one": "In uscita tra {{count}} giorno",
  "activity.history": "Storico",
  "activity.jobs": "Job",
  "activity.jobs.running": "In esecuzione ora",
  "activity.jobs.noRunning": "Nessun job in esecuzione.",
  "activity.jobs.noHistory": "Nessuna esecuzione terminata corrisponde a questi filtri.",
  "activity.jobs.runsInScryer": "Eseguito in Scryer",
  "activity.jobs.runsOnWorker": "Eseguito su {{worker}}",
  "activity.jobs.finishesAt": "Fine prevista {{value}}",
  "activity.jobs.pause": "Pausa",
  "activity.jobs.resume": "Riprendi",
  "activity.jobs.cancel": "Annulla",
  "activity.jobs.controlFailed": "Impossibile modificare il job.",
  "activity.jobs.services.title": "Servizi in background",
  "activity.jobs.services.wantedWalk": "Scansione dei ricercati",
  "activity.jobs.services.titleHydration": "Metadati dei titoli",
  "activity.jobs.services.posterOverlays": "Overlay dei poster",
  "activity.jobs.services.mediaServerPlayback":
    "Abbinamento con i media server",
  "activity.jobs.services.downloadQueue": "Coda dei download",
  "activity.jobs.services.weaverBridge": "Ponte Weaver",
  "activity.jobs.services.jobScheduler": "Pianificatore dei job",
  "activity.jobs.services.libraryRefresh": "Aggiornamento delle librerie",
  "activity.jobs.services.artworkSchedule": "Codifica delle illustrazioni",
  "activity.jobs.services.fullHashBackfill":
    "Completamento degli hash completi",
  "activity.jobs.services.subtitleSchedule": "Ricerca sottotitoli",
  "activity.jobs.services.autoBackupSchedule": "Backup automatico",
  "activity.jobs.services.customJobSchedule": "Script pianificati",
  "activity.jobs.services.manualImports": "Importazioni manuali",
  "activity.jobs.services.downloadDeletes": "Rimozione dei download",
  "activity.jobs.services.notifications": "Notifiche",
  "activity.jobs.services.navigationBadges": "Badge di navigazione",
  "activity.jobs.services.storageCapacity": "Spazio di archiviazione",
  "activity.jobs.services.lifecyclePlaybackWatch":
    "Controllo della riproduzione del ciclo di vita",
  "activity.jobs.services.runtimeHealth": "Stato del runtime",
  "activity.jobs.services.imageCache": "Cache delle immagini",
  "activity.jobs.services.state.idle": "Inattivo",
  "activity.jobs.services.state.working": "Al lavoro",
  "activity.jobs.services.state.waiting": "In attesa",
  "activity.jobs.services.state.failing": "In errore",
  "activity.jobs.services.lastActivity": "Ultima attività {{value}}",
  "activity.jobs.services.nextWake": "Prossimo avvio {{value}}",
  "activity.jobs.services.noActivity": "Nessuna attività dall’avvio di Scryer",
  "activity.jobs.filter.kind": "Job",
  "activity.jobs.filter.allKinds": "Tutti i job",
  "activity.jobs.filter.state": "Stato",
  "activity.jobs.filter.allStates": "Tutti gli stati",
  "activity.jobs.filter.starter": "Avviato da",
  "activity.jobs.filter.allStarters": "Chiunque",
  "activity.jobs.filter.servicePasses": "Mostra i passaggi dei servizi",
  "activity.jobs.starter.user": "Un utente",
  "activity.jobs.starter.schedule": "Pianificazione",
  "activity.jobs.starter.system": "Scryer",
  "activity.jobs.progress.items": "{{done}} di {{total}} elementi",
  "activity.jobs.progress.files": "{{done}} di {{total}} file",
  "activity.jobs.progress.titles": "{{done}} di {{total}} titoli",
  "activity.jobs.progress.bytes": "{{done}} di {{total}}",
  "activity.jobs.progress.frames": "{{done}} di {{total}} fotogrammi",
  "activity.jobs.progressDone.items": "{{done}} elementi",
  "activity.jobs.progressDone.files": "{{done}} file",
  "activity.jobs.progressDone.titles": "{{done}} titoli",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "{{done}} fotogrammi",
  "activity.jobs.refusal.notActive": "Questo job è già terminato.",
  "activity.jobs.refusal.notCancellable": "Questo job non può essere annullato.",
  "activity.jobs.refusal.notPausable": "Questo job non può essere messo in pausa.",
  "activity.jobs.refusal.notPaused": "Questo job non è in pausa.",
  "activity.jobs.refusal.cancelRequested": "L’annullamento di questo job è già in corso.",
  "activity.jobs.refusal.controlDenied": "Solo chi ha avviato questo job o un amministratore può modificarlo.",
  "activity.jobs.refusal.sharedCancelDenied": "Questo job viene eseguito per tutti gli utenti, quindi solo un amministratore può annullarlo.",
  "activity.jobs.outcome.cancelled": "Annullato",
  "activity.jobs.outcome.abandoned": "Interrotto senza riportare un risultato",
  "activity.importFilter.pending": "In sospeso",
  "activity.importFilter.blocked": "Bloccate",
  "activity.importFilter.failed": "Non riuscite",
  "activity.activityFilter.downloading": "In download",
  "activity.activityFilter.queued": "In coda",
  "activity.activityFilter.paused": "In pausa",
  "activity.activityFilter.postProcessing": "Post-elaborazione",
  "activity.activityFilter.seeding": "Seeding",
  "activity.activityFilter.warning": "Avviso",
  "activity.historyFilter.all": "Tutti",
  "activity.scryerSubmitted": "Inviato da Scryer",
  "activity.selectAllImportItems": "Seleziona tutti gli elementi da importare",
  "activity.selectImportItem": "Seleziona elemento da importare",
  "activity.selectedImportCount": "{{count}} selezionati",
  "activity.importEmpty": "Nessun elemento da importare.",
  "activity.activityEmpty": "Nessun download attivo.",
  "activity.queueStale":
    "I dati della coda non sono aggiornati; viene mostrato l'ultimo aggiornamento riuscito.",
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
  "queue.state.importedSeeding": "Importato · Seeding",
  "queue.state.importing": "Importazione",
  "queue.state.importPending": "Importazione in attesa",
  "queue.state.waitingForDiskSpace": "In attesa di spazio su disco",
  "activity.refreshTimedOut": "Aggiornamento scaduto",
  "activity.refreshBehind":
    "L'aggiornamento della coda non ha raggiunto l'ultima modifica. Riprova.",
  "activity.retry": "Riprova",
  "activity.loadMore": "Carica altri",
  "activity.staleData":
    "Viene mostrato l'ultimo risultato riuscito. Aggiornamento non riuscito.",
  "activity.countUnknown":
    "Il numero di importazioni che richiedono attenzione non è ancora disponibile",
  "activity.runningJobs": "Job di lunga durata: {{count}}",
  "activity.countStale":
    "Il numero di importazioni che richiedono attenzione potrebbe non essere aggiornato",
  "queue.state.importBlocked": "Importazione bloccata",
  "queue.state.warning": "Avviso",
  "queue.state.failed": "Fallito",
  "queue.state.ignored": "Ignorato",
  "queue.state.unknown": "Sconosciuto",
  "queue.manualImport": "Importazione manuale",
  "queue.manualImporting": "Aggiunta alla coda…",
  "queue.transfer.copying": "Copia",
  "queue.transfer.extracting": "Estrazione",
  "queue.transfer.finalizing": "Finalizzazione",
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
  "queue.seeding.stateSeeding": "Seeding",
  "queue.seeding.stateGoalMet": "Obiettivo di seeding raggiunto",
  "queue.seeding.stateHeldPrivate": "Seeding · privato",
  "queue.seeding.stateNeverRemove": "Seeding per sempre",
  "queue.seeding.ratio": "Ratio {{value}}",
  "queue.seeding.seedTime": "Seeding per {{value}}",
  "queue.seeding.private": "Tracker privato",
  "queue.seeding.privateTooltip":
    "Tracker privato. Scryer non rimuove mai di sua iniziativa questo torrent dal client, a meno che non venga raggiunto un obiettivo del profilo di seeding.",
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
  "queue.assignTitleSearchHint": "Digita il nome di un titolo per cercarlo…",
  "queue.assignTitleQueued":
    "Titolo assegnato. L'importazione verrà rivalutata.",
  "queue.assignTitleFailed": "Impossibile assegnare il titolo.",
  "queue.assignTitleBeforeImport":
    "Assegnare un titolo prima di avviare l'importazione manuale.",
  "queue.ignore": "Ignorare",
  "queue.dismissImportWarning": "Ignora l'avviso: continua il seeding",
  "queue.resumeImportTracking": "Riprendi il monitoraggio dell'importazione",
  "queue.state.importDismissed": "Avviso di importazione ignorato",
  "activity.importFilter.dismissed": "Avvisi ignorati",
  "queue.importTrackingFailed":
    "Impossibile cambiare il monitoraggio dell'importazione.",
  "queue.importDismissedSuccess":
    "Avviso ignorato. La voce nel client di download, il seeding e i file non sono stati toccati. Lo trovi in Avvisi ignorati per riprendere il monitoraggio.",
  "queue.importTrackingResumed":
    "Monitoraggio dell'importazione ripreso. Si applicano ancora i normali controlli di importazione.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Solo un'importazione bloccata può essere ignorata e solo un'importazione ignorata può essere ripresa. Aggiorna la coda e riprova.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Questo download non ha una cronologia di acquisizione Scryer verificata. Non è stato aggiunto alla lista di blocco né eliminato, e non è stata richiesta alcuna ricerca sostitutiva.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Questo elemento del client ora appartiene a un download diverso. Aggiorna la coda e riprova.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Questo download è già stato importato, non è riuscito o è stato ignorato, quindi il suo avviso non può più cambiare.",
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
  "queue.markFailedSearchAgain":
    "Lista di blocco, elimina dati e cerca di nuovo",
  "queue.markFailedOnly": "Lista di blocco ed elimina dati",
  "queue.markFailedSearchSuccess":
    "Richiesti l'aggiunta alla lista di blocco e la rimozione dei dati; riacquisizione attivata.",
  "queue.markFailedOnlySuccess":
    "Richiesti l'aggiunta alla lista di blocco e la rimozione dei dati senza riacquisizione.",
  "queue.markFailedFailed":
    "Impossibile segnare il download come non riuscito.",
  "queue.bulkIgnoreSuccess": "{{count}} download ignorati.",
  "queue.bulkIgnorePartial":
    "{{count}} download ignorati; {{failed}} non riusciti.",
  "queue.bulkIgnoreFailed": "Impossibile ignorare i download selezionati.",
  "queue.pause": "Pausa",
  "queue.pauseSuccess": "Download messo in pausa.",
  "queue.pauseFailed": "Impossibile mettere in pausa il download.",
  "queue.resume": "Riprendi",
  "queue.resumeSuccess": "Download ripreso.",
  "queue.passwordRetryAccepted":
    "Password aggiornata e nuovo tentativo accettato.",
  "queue.passwordRetryRefused":
    "Il client di download ha rifiutato il nuovo tentativo. Il download è stato mantenuto.",
  "queue.passwordRetryUncertain":
    "L'esito del nuovo tentativo è incerto. Il download viene mantenuto in attesa della riconciliazione; non è stato inviato un altro tentativo.",
  "queue.passwordRetryFailed":
    "Impossibile avviare il nuovo tentativo con la password. Aggiorna il job per verificarne lo stato attuale.",
  "queue.resumeFailed": "Impossibile riprendere il download.",
  "queue.deleting": "Eliminazione…",
  "queue.deleteQueued": "Rimozione dal downloader accodata.",
  "queue.deleteFailed": "Impossibile rimuovere il download dal downloader.",
  "queue.removeFromDownloader": "Rimuovi dal downloader",
  "queue.deleteConfirmTitle": "Rimuovi dal downloader",
  "queue.deleteConfirmDescription":
    "Rimuovere questo download dal downloader? Verrà ignorato quando il downloader conferma la rimozione.",
  "queue.bulkDeleteQueued":
    "Rimozione dal downloader accodata per {{count}} download.",
  "queue.bulkDeletePartial":
    "Rimozione accodata per {{count}} download; {{failed}} non riuscite.",
  "queue.bulkDeleteFailed": "Impossibile eliminare i download selezionati.",
  "queue.bulkDeleteConfirmTitle": "Rimuovi i selezionati dal downloader",
  "queue.bulkDeleteConfirmDescription":
    "Rimuovere {{count}} download selezionati dal downloader? Verranno ignorati una volta completata la rimozione.",
  "queue.manualUnavailableForResult":
    "L'accodamento manuale non è disponibile per questo risultato.",
  "queue.belowMinimumSeeders":
    "Troppo pochi seeder per il minimo di questo indexer.",
  "importHistory.retry": "Riprova importazione",
  "importHistory.retryHelp":
    "Rivaluta i file già scaricati con l’assegnazione e il profilo di qualità attuali. Non avvia un nuovo download.",
  "importHistory.retryWithPassword": "Riprova importazione con password",
  "importHistory.passwordRequired": "Password richiesta",
  "importHistory.passwordPlaceholder": "Password dell'archivio",
  "importHistory.showPassword": "Mostra password",
  "importHistory.hidePassword": "Nascondi password",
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
  "system.jobsTitle": "Job",
  "system.auditTitle": "Audit",
  "system.auditLoaded": "Registro di audit caricato.",
  "system.auditEmpty": "Nessun evento di audit trovato.",
  "system.auditTarget": "Destinazione",
  "system.auditStream": "Flusso",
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
  "settings.user": "Utente",
  "settings.createUser": "Crea utente",
  "settings.username": "Nome utente",
  "settings.password": "Password",
  "settings.passwordMinLengthError":
    "La password deve contenere almeno {{min}} caratteri.",
  "settings.permissions": "Permessi",
  "settings.noUsers": "Nessun utente caricato.",
  "settings.temporaryPassword": "Password temporanea",
  "settings.resetPassword": "Reimposta password",
  "settings.setTemporaryPassword": "Imposta password temporanea",
  "settings.temporaryPasswordHelp":
    "L'utente deve sostituire questa password dopo l'accesso locale. Comunicala attraverso un canale sicuro separato.",
  "settings.passwordChangeRequired": "Cambio password obbligatorio",
  "settings.temporaryPasswordResetTitle": "Impostare una password temporanea?",
  "settings.temporaryPasswordResetDescription":
    "Questa operazione revoca le sessioni attive di {{name}} e lo obbliga a scegliere una nuova password dopo l'accesso locale.",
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
  "settings.indexerSyncNow": "Sincronizza ora",
  "settings.indexerUpdate": "Aggiorna indexer",
  "settings.indexerCreate": "Crea indexer",
  "settings.indexerCreateNew": "Collega un indexer",
  "settings.indexerManagedParentHint":
    "Le configurazioni padre di Prowlarr servono solo alla gestione. Le modalità di ricerca provengono dagli indexer figli sincronizzati.",
  "settings.indexerConfirmDiscardTitle":
    "Scartare le modifiche correnti all'indexer?",
  "settings.indexerConfirmDiscardDescription":
    "Le modifiche correnti all'indexer andranno perse.",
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
  "settings.advancedConfig": "Avanzate",
  "settings.managedIndexerBadge": "Gestito",
  "settings.managedByIndexer": "Gestito da {{name}}",
  "settings.managedByParent": "Gestito dal padre",
  "settings.managesIndexerCount": "Gestisce {{count}} indexer",
  "settings.managedIndexerReadOnly":
    "Gli indexer gestiti sono controllati dalla sincronizzazione del padre e non possono essere modificati direttamente.",
  "settings.indexerRateLimits": "Limiti di frequenza",
  "settings.indexerDownloadClient": "Client di download",
  "settings.indexerDownloadClientLabel": "Client di download per {{name}}",
  "settings.indexerDownloadClientAutomatic": "Automatico",
  "settings.indexerDownloadClientLoading":
    "Caricamento dei client di download…",
  "settings.indexerDownloadClientLoadRetry":
    "Riprova a caricare i client di download",
  "settings.indexerDownloadClientCatalogStale":
    "Le opzioni dei client di download potrebbero non essere aggiornate.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Scegli Automatico o un client di download compatibile con questo indexer.",
  "settings.indexerDownloadClientNotApplicable": "Non applicabile",
  "settings.indexerDownloadClientDisabled": "Disattivato",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} è disattivato. Le acquisizioni non riusciranno finché non verrà attivato.",
  "settings.indexerDownloadClientChooseAutomatic": "Scegli Automatico",
  "settings.indexerDownloadClientInvalidOption": "Non valido: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "Il client di download associato non esiste. Scegli un client valido o Automatico.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "Il client di download associato non è compatibile con questo indexer.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "Il client di download associato non è disponibile. Scegli un client valido o Automatico.",
  "settings.downloadClientDeleteConfirmDescription":
    "Eliminare {{name}}? Gli indexer associati torneranno ad Automatico.",
  "settings.mfa": "MFA",
  "settings.passkey": "Passkey",
  "settings.setUp": "Configurato",
  "settings.notSetUp": "Non configurato",
  "settings.resetMfa": "Reimposta i fattori di autenticazione",
  "settings.resetMfaConfirm":
    "Reimpostare i fattori di autenticazione di {{name}}? Tutte le sessioni attive e i fattori di autenticazione registrati verranno revocati. L'utente dovrà usare di nuovo le credenziali principali. Se la policy di accesso richiede la MFA, dovrà registrare una nuova passkey o un nuovo autenticatore; altrimenti il prossimo accesso con password riuscirà senza registrazione.",
  "settings.loginEnabled": "Accesso attivato",
  "settings.loginDisabled": "Accesso disattivato",
  "settings.accountOrigin.scryer": "Account Scryer",
  "settings.accountOrigin.mediaServerLogin":
    "Creato dall'accesso con {{provider}}",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Creato dall'accesso con un media server",
  "settings.linkedMediaServer": "Collegato a {{provider}}",
  "settings.enableLogin": "Attiva accesso",
  "settings.disableLogin": "Disattiva accesso",
  "settings.disableLoginConfirm":
    "Disattivare l'accesso per {{name}}? Credenziali e fattori verranno mantenuti, ma le sessioni esistenti verranno revocate.",
  "settings.rules": "Regole personalizzate",
  "settings.noRulesFound": "Nessuna regola personalizzata configurata.",
  "settings.trashPacksTitle": "Pacchetti lingua TRaSH Guides",
  "settings.trashPacksHelp":
    "Pacchetti di solo punteggio derivati dalle TRaSH Guides. Seleziona un pacchetto per applicare la relativa politica di lingua predefinita.",
  "settings.trashPackFrenchConflict":
    "«{{name}}» è già attivo. Disattivalo prima di attivare un altro pacchetto francese.",
  "settings.ruleCreate": "Crea regola",
  "settings.ruleCreateNew": "Crea nuova regola",
  "settings.ruleCopyAsCustom": "Copia come regola personalizzata",
  "settings.ruleUpdate": "Aggiorna regola",
  "settings.ruleApplyTemplate": "Applica modello",
  "settings.ruleConfirmDiscardTitle":
    "Scartare le modifiche correnti alla regola?",
  "settings.ruleConfirmDiscardDescription":
    "Le modifiche correnti alla regola andranno perse.",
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
  "settings.scoringNavRules": "Regole",
  "settings.scoringNavCommunity": "Community",
  "settings.communityRulePacks": "Pacchetti di regole disponibili",
  "settings.communityRulePacksAllInstalled":
    "Tutti i pacchetti di regole della community sono già installati.",
  "settings.rulePackAuthor": "Autore",
  "settings.rulePackInstall": "Installa",
  "settings.rulePackInstalling": "Installazione…",
  "settings.rulePackTagFilter": "Filtro tag",
  "settings.rulePackTagFilterAll": "Tutti i titoli",
  "settings.ruleLibraryCommunityEmpty":
    "Nessun pacchetto di regole della community disponibile. Aggiorna il registro dei plugin per verificare la presenza di nuovi pacchetti.",
  "settings.arrImportAction": "Importa da Arr",
  "settings.ruleAiPrompt": "Prompt IA",
  "settings.ruleAiPromptTitle": "Crea una regola con l'IA",
  "settings.ruleAiPromptDescription":
    "Descrivi il risultato che vuoi, poi copia il prompt in un assistente IA.",
  "settings.ruleAiPromptOutcome": "Risultato desiderato",
  "settings.ruleAiPromptOutcomePlaceholder":
    "Per esempio: assegna 100 punti alle release con audio giapponese.",
  "settings.ruleAiPromptCopy": "Copia prompt",
  "settings.ruleAiPromptCopied": "Copiato",
  "settings.arrImportTitle": "Importa i formati personalizzati di Arr",
  "settings.arrImportSource": "Applicazione di origine",
  "settings.arrImportJson": "JSON dei formati personalizzati",
  "settings.arrImportJsonPlaceholder":
    "Incolla un formato personalizzato o un array di formati personalizzati.",
  "settings.arrImportReviewAction": "Esamina i formati",
  "settings.arrImportReview":
    "{{count}} formati personalizzati pronti per la traduzione",
  "settings.arrImportNoFormats":
    "Nessun formato personalizzato valido trovato in questo JSON.",
  "settings.arrImportInvalidJson":
    "Incolla un JSON valido esportato da Sonarr o Radarr.",
  "settings.arrImportRefusalTooLarge":
    "Incolla al massimo {{maxBytes}} byte di JSON.",
  "settings.arrImportRefusalEmpty": "Incolla almeno un formato personalizzato.",
  "settings.arrImportRefusalTooMany":
    "Incolla al massimo {{maxFormats}} formati personalizzati alla volta.",
  "settings.arrImportReviewFailed":
    "Impossibile esaminare questi formati personalizzati.",
  "settings.arrImportScore": "Punteggio",
  "settings.arrImportScoreRequired":
    "Inserisci un punteggio intero per {{name}} prima di tradurre.",
  "settings.arrImportSuggestedScore": "Punteggio suggerito: {{score}}.",
  "settings.arrImportUseSuggestion": "Usa il suggerimento",
  "settings.arrImportScoreReasonExported":
    "Usa il punteggio incluso nell'esportazione.",
  "settings.arrImportScoreReasonDefault":
    "Usa il punteggio predefinito dell'esportazione; altre scelte di profilo sono disponibili qui sotto.",
  "settings.arrImportScoreReasonPreference":
    "Il nome del formato esprime una preferenza.",
  "settings.arrImportScoreReasonPenalty":
    "Il nome del formato identifica qualcosa di indesiderato.",
  "settings.arrImportScoreReasonExtras":
    "Il formato sembra identificare contenuti extra o campioni.",
  "settings.arrImportAmbiguousScore":
    "Questo formato ha più di un punteggio suggerito. Scegli il punteggio da applicare.",
  "settings.arrImportTranslate": "Traduci in Rego",
  "settings.arrImportTranslationFailed":
    "Traduzione non riuscita. Il JSON incollato è ancora disponibile per l'esame o un nuovo tentativo.",
  "settings.arrImportResultSummary":
    "{{translated}} tradotti; {{disabled}} disattivati per la correzione manuale.",
  "settings.arrImportDraftName": "Formati personalizzati Arr importati",
  "settings.arrImportDraftDescription":
    "Importato da JSON di formati personalizzati Arr.",
  "settings.arrImportDiagnostics": "Note di traduzione",
  "settings.arrImportApply": "Usa la bozza importata",
  "settings.arrImportDialogDescription":
    "Importa i formati personalizzati di Sonarr o Radarr come regole di punteggio.",
  "settings.arrImportTabConnect": "Connetti",
  "settings.arrImportTabPaste": "Incolla JSON",
  "settings.arrImportBaseUrl": "URL di base",
  "settings.arrImportApiKey": "Chiave API",
  "settings.arrImportStart": "Avvia importazione",
  "settings.arrImportStartAnother": "Importa di nuovo",
  "settings.arrImportRunning": "Importazione dei formati personalizzati…",
  "settings.arrImportRunFailed":
    "L'importazione si è interrotta prima di poter salvare qualsiasi regola.",
  "settings.arrImportCounts":
    "{{total}} formati personalizzati: {{saved}} salvati, {{review}} da esaminare, {{skipped}} saltati, {{failed}} non riusciti",
  "settings.arrImportStateSaved": "Salvato, disattivato",
  "settings.arrImportStateNeedsReview": "Salvato, disattivato, da esaminare",
  "settings.arrImportStateSavedFailedTranslation": "Salvato senza traduzione",
  "settings.arrImportStateSkipped": "Già esistente, saltato",
  "settings.arrImportStatePending": "In sospeso",
  "settings.arrImportStateFailed": "Non importato",
  "settings.arrImportUnmatchedProfiles":
    "Profili qualità senza un profilo Scryer con lo stesso nome: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Nomi di profili qualità che l'origine ripete con punteggi diversi: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Migra da Maintainerr",
  "settings.maintainerrImportTitle": "Migra da Maintainerr",
  "settings.maintainerrImportDescription":
    "Scryer legge i gruppi di regole di un'istanza Maintainerr in esecuzione e salva ciascuno come regola del ciclo di vita.",
  "settings.maintainerrImportBaseUrl": "URL di Maintainerr",
  "settings.maintainerrImportStart": "Avvia importazione",
  "settings.maintainerrImportStartAnother": "Importa di nuovo",
  "settings.maintainerrImportRunning": "Importazione dei gruppi di regole…",
  "settings.maintainerrImportRunningCount":
    "Importazione dei gruppi di regole… {{done}} di {{total}}",
  "settings.maintainerrImportRunFailed":
    "L'importazione si è interrotta prima che tutti i gruppi di regole fossero salvati.",
  "settings.maintainerrImportCounts":
    "{{total}} gruppi di regole: {{saved}} salvati, {{untranslated}} salvati senza traduzione, {{skipped}} saltati, {{failed}} non importati",
  "settings.maintainerrImportStateSaved": "Salvato, disattivato",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Salvato senza traduzione, disattivato",
  "settings.maintainerrImportStateSkipped": "Già esistente, saltato",
  "settings.maintainerrImportStatePending": "In sospeso",
  "settings.maintainerrImportStateFailed": "Non importato",
  "settings.maintainerrImportSeverityError": "Non tradotto",
  "settings.maintainerrImportSeverityWarning": "Da verificare",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (regola {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Le regole del gruppo, così come Maintainerr le combina, non possono mai corrispondere.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "Il gruppo non usa regole.",
  "settings.maintainerrImportCode.groupRulesEmpty": "Il gruppo non ha regole.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "Il gruppo ha più regole di quante ne possa contenere una regola del ciclo di vita.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "Il tipo di media del gruppo non è uno su cui Scryer agisce.",
  "settings.maintainerrImportCode.ruleInvalid": "Una regola non è valida.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Una regola fa un confronto con un'altra proprietà che manca.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Una regola per utente non indica alcun utente.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Una regola legge un'applicazione che Maintainerr non elenca, di solito una a cui non è collegato.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Una regola legge una proprietà che Maintainerr non elenca.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Una regola legge una proprietà per cui Scryer non ha un dato corrispondente.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Una regola legge collezioni, playlist o etichette del media server.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Una regola legge una proprietà che Scryer ha solo per un altro tipo di media.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "Il confronto di una regola non può essere espresso esattamente in Scryer.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Una regola confronta date per uguaglianza, il che dipende dal fuso orario di Maintainerr.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Una regola legge una lista di cui Scryer ha solo una parte, in un modo che potrebbe far corrispondere titoli che Maintainerr escluderebbe.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Una regola corrisponde all'assenza di un valore, che in Scryer può mancare dove Maintainerr ce l'ha.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Una regola confronta una data che Scryer può registrare diversamente da Maintainerr, in una direzione che potrebbe far corrispondere titoli che Maintainerr escluderebbe.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Una regola indica un utente che non corrisponde ad alcun utente Scryer, e corrisponderebbe a ogni titolo senza riproduzioni da parte sua.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "In Maintainerr il gruppo si applica a una sola libreria del media server; la regola importata si applica a ogni libreria Scryer.",
  "settings.maintainerrImportCode.customValueInvalid":
    "Il valore di una regola non può essere letto come lo legge Maintainerr.",
  "settings.maintainerrImportCode.actionMissing": "Il gruppo non ha un'azione.",
  "settings.maintainerrImportCode.actionUnsupported":
    "L'azione del gruppo non ha un equivalente in Scryer per il suo tipo di media.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "Il profilo qualità del gruppo non è tra quelli elencati da Sonarr o Radarr.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Nessun profilo qualità di Scryer ha il nome del profilo qualità del gruppo.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "La regola tradotta supera la dimensione consentita per una regola del ciclo di vita.",
  "settings.maintainerrImportCode.sourceInvalid":
    "La regola tradotta non ha superato la validazione delle regole del ciclo di vita.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Una regola indica un utente che non corrisponde ad alcun utente Scryer, quindi per quell'utente non corrisponde a nulla.",
  "settings.maintainerrImportCode.factApproximate":
    "Una regola legge un dato di Scryer leggermente diverso da quello di Maintainerr.",
  "settings.maintainerrImportCode.actionApproximate":
    "L'azione del gruppo corrisponde ad azioni di Scryer leggermente diverse da quelle di Maintainerr.",
  "settings.arrImportDiagnosticAtCondition":
    "{{message}} (condizione {{number}})",
  "settings.refTitle": "Riferimento del contesto di input",
  "settings.refSubtitle":
    "Fai clic per espandere il riferimento completo di tutti i campi disponibili per le tue regole Rego.",
  "settings.refIntro":
    "Ogni regola riceve un oggetto input con cinque documenti di primo livello. Il codice Rego vi accede tramite input.release, input.profile, input.context, input.builtin_score e input.file. input.file è null quando viene valutato un risultato di un indexer, ed è valorizzato ogni volta che il file stesso è stato analizzato: al controllo di importazione dopo il download e quando un file già presente in libreria viene rivalutato.",
  "settings.refColField": "Campo",
  "settings.refColType": "Tipo",
  "settings.refColDescription": "Descrizione",
  "settings.refColFunction": "Funzione",
  "settings.refColReturns": "Restituisce",
  "settings.refSectionRelease": "— Metadati della release analizzati",
  "settings.refReleaseRawTitle":
    "Titolo originale non analizzato della release fornito dall'indexer",
  "settings.refReleaseQuality":
    "Livello di qualità rilevato, in minuscolo (es. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Sorgente come ricavata dal nome (es. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source restituisce la forma in maiuscolo (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Codec video (es. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Codec audio principale (es. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs": "Tutti i codec audio rilevati, come array",
  "settings.refReleaseNormalizedTokens":
    "Token normalizzati e ordinati prodotti dal parser delle release",
  "settings.refReleaseAudioChannels":
    "Configurazione dei canali audio (es. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "Codici lingua audio ISO 639-3 (es. eng, jpn). Include le lingue riportate dall'annuncio dell'indexer, fissate al momento dell'acquisizione della release, e le lingue dedotte da Scryer: un marcatore dual-audio o MULTi aggiunge la lingua originale del titolo (ed eng quando non è indicata alcuna lingua), e una release senza etichetta aggiunge la lingua originale quando il profilo richiede lingue audio. I file scansionati, adottati o importati prima che venissero conservate le istantanee degli annunci contribuiscono solo con ciò che mostrano il nome e il file",
  "settings.refReleaseIndexerLanguages":
    "Codici lingua audio ISO 639-3 riportati dall'annuncio dell'indexer stesso, fissati al momento dell'acquisizione della release. Mai dedotti dal nome o dal titolo; vuoto quando l'indexer non ha indicato nulla",
  "settings.refReleaseLangsSub": "Codici lingua dei sottotitoli ISO 639-3",
  "settings.refReleaseIsDualAudio":
    "Vero quando il nome della release contiene un marcatore dual-audio",
  "settings.refReleaseIsAtmos": "Vero quando è presente audio Dolby Atmos",
  "settings.refReleaseIsDV":
    "Vero quando vengono rilevati metadati Dolby Vision",
  "settings.refReleaseHasHdrFallback":
    "Vero quando il parser delle release rileva un livello HDR di fallback",
  "settings.refReleaseDetectedHdr": "Vero quando viene rilevato HDR (non DV)",
  "settings.refReleaseIsRemux":
    "Vero per un remux completo (senza transcodifica)",
  "settings.refReleaseIsBdDisk": "Vero per sorgente disco Blu-ray",
  "settings.refReleaseStereoscopy":
    "Presentazione dichiarata dal nome della release; null significa sconosciuta",
  "settings.refSectionStereoscopy": "— Presentazione stereoscopica",
  "settings.refStereoPresentation":
    "two_d, three_d o mixed_2d_3d; sono dichiarazioni del nome, non proprietà verificate dei flussi",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard o anaglyph; null quando non specificato, contraddittorio o misto",
  "settings.refStereoSampling":
    "half o full per side-by-side o top/bottom; null quando sconosciuto",
  "settings.refStereoEncoding":
    "mvc quando esplicitamente confermato da un marcatore 3D; null quando sconosciuto",
  "settings.refReleaseStereoscopyTokens":
    "Token stereo canonici: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc e stereo:<field>_conflict. Vuoto significa sconosciuto. I normalized_tokens grezzi conservano il loro significato originale.",
  "settings.refReleaseRevision":
    "Revisione numerica della release: 0 per l'originale, 1 per PROPER/REPACK/RERIP, 2 per REPACK2 e così via",
  "settings.refReleaseIsProper":
    "Vero quando la release è contrassegnata come Proper",
  "settings.refReleaseIsRepack":
    "Vero quando la release è contrassegnata come Repack",
  "settings.refReleaseIsAiEnhanced":
    "Vero quando il parser ha rilevato un marcatore di codifica migliorata con IA",
  "settings.refReleaseIsHardcodedSubs":
    "Vero quando nel nome della release vengono rilevati sottotitoli impressi",
  "settings.refReleaseIsPasswordProtected":
    "Vero quando l'annuncio dell'indexer ha segnalato la release come protetta da password. Un dato dell'annuncio dell'indexer fissato al momento dell'acquisizione; null quando l'indexer non lo indicava, e null per i file scansionati, adottati o importati prima che venissero conservate le istantanee degli annunci",
  "settings.refReleaseIsHdr10Plus":
    "Vero quando HDR10+ viene rilevato dai metadati della release",
  "settings.refReleaseIsHlg":
    "Vero quando HLG viene rilevato dai metadati della release",
  "settings.refReleaseIs10Bit":
    "Vero quando il video a 10 bit viene rilevato dai metadati della release",
  "settings.refReleaseIsUncensored":
    "Vero quando la release è contrassegnata come non censurata",
  "settings.refReleaseIsDubsOnly":
    "Vero quando la release è contrassegnata come solo doppiaggio",
  "settings.refReleaseHasReleaseGroup":
    "Vero quando è stato ricavato un gruppo di release non vuoto",
  "settings.refReleaseIsObfuscated":
    "Vero quando il nome della release sembra offuscato",
  "settings.refReleaseIsRetagged":
    "Vero quando il nome della release sembra rietichettato o ripubblicato",
  "settings.refReleaseStreamingService":
    "Tag del servizio di streaming rilevato, se presente",
  "settings.refReleaseEdition":
    "Tag di edizione come extended, IMAX o criterion",
  "settings.refReleaseAnimeVersion":
    "Numero di versione anime come v2 o v3, se presente",
  "settings.refReleaseEpisodeReleaseType":
    "Tipo di confezione degli episodi come single_episode, multi_episode, season_pack o unknown",
  "settings.refReleaseIsSeasonPack":
    "Vero quando la release sembra contenere un pacchetto stagione completo o parziale",
  "settings.refReleaseIsMultiEpisode":
    "Vero quando la release sembra contenere più episodi",
  "settings.refReleaseGroup": "Gruppo di release o nome dell'uploader",
  "settings.refReleaseYear": "Anno di uscita",
  "settings.refReleaseParseConf":
    "Punteggio di affidabilità dell'analisi (da 0.0 a 1.0)",
  "settings.refReleaseSizeBytes":
    "Dimensione del file in byte (usa scryer.size_gib() per convertirla)",
  "settings.refReleaseAgeDays":
    "Giorni interi dall'ora di pubblicazione sull'indexer al momento dell'acquisizione della release. Un dato dell'annuncio dell'indexer fissato all'acquisizione: l'età al momento dell'acquisizione, che poi non cambia. Una release non ancora acquisita ha l'età calcolata adesso. Null quando l'ora di pubblicazione è sconosciuta, e null per i file scansionati, adottati o importati prima che venissero conservate le istantanee degli annunci",
  "settings.refReleaseThumbsUp":
    "Voti positivi sull'indexer. Un dato dell'annuncio dell'indexer fissato al momento dell'acquisizione; null quando l'indexer non riportava voti, e null per i file scansionati, adottati o importati prima che venissero conservate le istantanee degli annunci",
  "settings.refReleaseThumbsDown":
    "Voti negativi sull'indexer. Un dato dell'annuncio dell'indexer fissato al momento dell'acquisizione; null quando l'indexer non riportava voti, e null per i file scansionati, adottati o importati prima che venissero conservate le istantanee degli annunci",
  "settings.refReleaseExtra":
    "Attributi dell'annuncio specifici dell'indexer (valori semplici e liste di valori), leggibili come input.release.extra.<key>. Dati dell'annuncio dell'indexer fissati al momento dell'acquisizione della release; un oggetto vuoto per i file scansionati, adottati o importati prima che venissero conservate le istantanee degli annunci, quindi ogni lettura di input.release.extra.<key> è undefined (non null) e un confronto come == null non corrisponde",
  "settings.refReleaseProtocol":
    "Protocollo di download: usenet, torrent o http; null quando sconosciuto. Fissato dall'annuncio per l'importazione e le rivalutazioni successive. I file storici restano sconosciuti a meno che il loro annuncio non abbia conservato i metadati del protocollo.",
  "settings.ruleTestListingProtocol": "Protocollo di download",
  "settings.ruleTestModeLabel": "Cosa testare",
  "settings.ruleTestModeRelease": "Nome della release",
  "settings.ruleTestModeStoredFile": "Testa un file archiviato",
  "settings.ruleTestStoredFile": "File archiviato",
  "settings.ruleTestStoredFileHelp":
    "Valutato con la dimensione effettiva del file e i dati dell'annuncio dell'indexer fissati al momento dell'acquisizione.",
  "settings.ruleTestStoredFileSelectTitle":
    "Seleziona prima un titolo della libreria",
  "settings.ruleTestStoredFileLoading": "Caricamento dei file…",
  "settings.ruleTestStoredFilePlaceholder": "Seleziona un file",
  "settings.ruleTestStoredFileNone": "Nessun file per questo titolo o episodio",
  "settings.ruleTestStoredFileFilter": "Filtra i file",
  "settings.ruleTestStoredFileLoadFailed":
    "Impossibile caricare i file di questo titolo.",
  "settings.ruleTestListingFacts": "Dati dell'annuncio",
  "settings.ruleTestListingFactsHelp":
    "Dati facoltativi dell'annuncio dell'indexer. Ciò che resta vuoto è sconosciuto (null) per le regole. L'età della release è calcolata dall'ora di pubblicazione ad adesso.",
  "settings.ruleTestListingPublishedAt": "Pubblicato il",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z o Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Voti positivi",
  "settings.ruleTestListingThumbsDown": "Voti negativi",
  "settings.ruleTestListingPasswordProtected": "Protetta da password",
  "settings.ruleTestListingUnknown": "Sconosciuto",
  "settings.ruleTestListingYes": "Sì",
  "settings.ruleTestListingNo": "No",
  "settings.ruleTestListingIndexerLanguages":
    "Lingue dell'indexer (separate da virgole)",
  "settings.ruleTestListingExtra": "Attributi extra (oggetto JSON)",
  "settings.ruleTestListingPublishedAtInvalid":
    "La data di pubblicazione deve essere una data (2024-01-31), un orario RFC 3339 con secondi e fuso (2024-01-31T12:00:00Z) o una data RFC 2822 (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "I voti devono essere numeri interi pari o superiori a zero.",
  "settings.ruleTestListingExtraInvalid":
    "Gli attributi extra devono essere un oggetto JSON.",
  "settings.ruleTestResultRelease": "Release valutata",
  "settings.ruleTestResultListingUnknown":
    "Dati dell'annuncio sconosciuti: questo file è stato scansionato, adottato o importato prima che venissero conservate le istantanee degli annunci, quindi ogni dato dell'annuncio è null per le regole.",
  "settings.ruleTestResultAgeDays": "Età (giorni)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} all'acquisizione",
  "settings.ruleTestResultCapturedAt": "Registrato",
  "settings.refSectionProfile": "— Configurazione del profilo qualità attivo",
  "settings.refProfileId": "Identificatore univoco del profilo",
  "settings.refProfileName": "Nome visualizzato del profilo",
  "settings.refProfileMain":
    "Indica se questo è il profilo qualità principale del titolo; false per un profilo qualità aggiunto",
  "settings.refProfileQualityTiers":
    "Elenco ordinato dei livelli di qualità accettabili",
  "settings.refProfileArchivalQuality":
    "Livello di qualità più alto considerato da archivio",
  "settings.refProfileAllowUnknown":
    "Se le qualità non riconosciute sono accettate",
  "settings.refProfileSourceAllow":
    "Sorgenti consentite (vuoto significa tutte consentite)",
  "settings.refProfileSourceBlock": "Sorgenti bloccate",
  "settings.refProfileVCodecAllow":
    "Codec video consentiti (vuoto significa tutti consentiti)",
  "settings.refProfileVCodecBlock": "Codec video bloccati",
  "settings.refProfileACodecAllow":
    "Codec audio consentiti (vuoto significa tutti consentiti)",
  "settings.refProfileACodecBlock": "Codec audio bloccati",
  "settings.refProfileAtmosPreferred":
    "Il profilo preferisce Dolby Atmos quando disponibile",
  "settings.refProfileDVAllowed": "Le release Dolby Vision sono accettate",
  "settings.refProfileHdrAllowed": "Le release HDR sono accettate",
  "settings.refProfilePreferRemux":
    "Il profilo preferisce release remux complete",
  "settings.refProfileAllowBdDisk": "Le sorgenti disco Blu-ray sono accettate",
  "settings.refProfileAllowUpgrades":
    "L'aggiornamento dei file esistenti è consentito",
  "settings.refProfilePreferDualAudio":
    "Il profilo preferisce release dual-audio",
  "settings.refProfileRequiredLangs":
    "Lingue audio obbligatorie (codici ISO 639-3)",
  "settings.refProfileScoringPersona":
    "Persona risolta: balanced, audiophile, efficient o compatible",
  "settings.refProfileScoringOverrides":
    "Scelte esplicite del profilo; null lascia invariato il valore predefinito della persona",
  "settings.refSectionScoringOverrides": "— Sostituzioni del punteggio",
  "settings.refOverrideX265":
    "Consenti HEVC non 4K; null eredita il valore predefinito della persona",
  "settings.refOverrideDolbyVision":
    "Rifiuta Dolby Vision senza fallback; null eredita il valore predefinito della persona",
  "settings.refOverrideCompact":
    "Preferisci codifiche compatte; null eredita il valore predefinito della persona",
  "settings.refOverrideLossless":
    "Preferisci audio lossless; null eredita il valore predefinito della persona",
  "settings.refOverrideUpscaled":
    "Penalizza le release upscalate; null eredita il valore predefinito della persona",
  "settings.refCtxCoverageTotalRuntime":
    "Durata complessiva in minuti di ciò che la release copre, se nota",
  "settings.refCtxCoverageMemberRuntime":
    "Durata in minuti di un elemento coperto, se nota",
  "settings.refCtxCoverageMemberCount": "Numero di elementi coperti, se noto",
  "settings.refSectionContext": "— Contesto del titolo e della ricerca",
  "settings.refCtxTitleId":
    "ID interno del titolo Scryer quando un titolo concreto è già noto",
  "settings.refCtxLibraryName":
    "Nome della libreria risolta quando la valutazione è limitata a una libreria specifica",
  "settings.refCtxMediaType":
    "Tipo di media valutato, di solito movie, series o anime",
  "settings.refCtxCategory":
    "Indicazione di categoria usata per il punteggio e la valutazione delle regole",
  "settings.refCtxOriginalLanguage":
    "Lingua originale normalizzata del titolo, quando i metadati la forniscono",
  "settings.refCtxOriginalCountry":
    "Paese d'origine normalizzato del titolo, quando i metadati lo forniscono",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Lingua audio originale normalizzata dedotta per le release senza etichetta",
  "settings.refCtxTags":
    "Tag definiti dall'utente sul titolo, in minuscolo, dal registro dei tag che un amministratore gestisce nelle Impostazioni; le voci riservate scryer: delle impostazioni sono escluse",
  "settings.refCtxHasExisting":
    "Vero quando un file occupa già questo slot. Valorizzato solo al controllo di importazione dopo il download; sempre falso quando viene valutato un risultato di un indexer",
  "settings.refCtxExistingScore":
    "Punteggio completo del file già presente nello slot, regole incluse. Valorizzato solo al controllo di importazione dopo il download; null negli altri casi",
  "settings.refCtxSearchMode":
    "Dove viene usato il punteggio: canonical (ricerca, acquisizione e punteggio della libreria) o post_download (il controllo di importazione sul file scaricato)",
  "settings.refCtxRuntimeMin":
    "Durata in minuti di ciò che viene valutato; sommata sugli episodi per una release multi-episodio o di stagione",
  "settings.refCtxIsAnime": "Vero quando il titolo è classificato come anime",
  "settings.refCtxIsFiller":
    "Vero quando l'episodio è contrassegnato come filler",
  "settings.refSectionBuiltinScore":
    "— Risultati del motore di punteggio integrato",
  "settings.refBuiltinTotal":
    "Punteggio totale del motore di punteggio integrato. Quando esistono regole di base, le regole successive vedono qui il subtotale di base, e una regola di base stessa vede 0",
  "settings.refBuiltinBlocked":
    "Vero quando le regole integrate hanno bloccato questa release",
  "settings.refBuiltinCodes":
    "Elenco dei codici di punteggio applicati (es. quality_resolution_1080p). Quando esistono regole di base, i loro codici sono inclusi",
  "settings.refSectionFile":
    "— Metadati del file analizzato (null quando viene valutato un risultato di un indexer)",
  "settings.refFileVideoCodec":
    "Codec video verificato dall'analisi multimediale",
  "settings.refFileVideoWidth": "Larghezza video verificata in pixel",
  "settings.refFileVideoHeight": "Altezza video verificata in pixel",
  "settings.refFileVideoBitrateKbps": "Bitrate video verificato in kbps",
  "settings.refFileVideoBitDepth": "Profondità di bit video verificata",
  "settings.refFileVideoHdrFormat":
    "Formato HDR verificato, come Dolby Vision, HDR10, HDR10+ o HLG",
  "settings.refFileDoviProfile": "Numero del profilo Dolby Vision, se presente",
  "settings.refFileDoviBlCompatId":
    "ID di compatibilità del livello base Dolby Vision, se presente",
  "settings.refFileVideoFrameRate":
    "Stringa della frequenza dei fotogrammi verificata dall'analisi multimediale",
  "settings.refFileVideoProfile":
    "Profilo codec verificato, come Main 10 o High",
  "settings.refFileAudioCodec": "Codec audio principale verificato",
  "settings.refFileAudioProfile":
    "Profilo audio principale verificato o etichetta dell'estensione, come LC, Dolby TrueHD + Dolby Atmos o DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels":
    "Numero di canali audio principale verificato",
  "settings.refFileAudioBitrateKbps":
    "Bitrate audio principale verificato in kbps",
  "settings.refFileAudioLanguages":
    "Tutte le lingue audio rilevate nel file effettivo",
  "settings.refFileAudioStreams":
    "Dettagli per ogni flusso audio; vedi input.file.audio_streams[] qui sotto",
  "settings.refFileSubtitleLanguages":
    "Tutte le lingue dei sottotitoli rilevate nel file effettivo",
  "settings.refFileSubtitleCodecs":
    "Tutti i codec dei sottotitoli rilevati nel file effettivo",
  "settings.refFileSubtitleStreams":
    "Dettagli per ogni flusso di sottotitoli; vedi input.file.subtitle_streams[] qui sotto",
  "settings.refFileHasMultiAudio":
    "Vero quando nel file effettivo sono presenti più flussi audio",
  "settings.refFileDurationSeconds": "Durata verificata in secondi",
  "settings.refFileNumChapters":
    "Numero di capitoli verificato quando il contenitore espone i capitoli",
  "settings.refFileContainerFormat":
    "Formato del contenitore verificato, come matroska o mp4",
  "settings.refSectionAudioStreams": "— Voci annidate dei flussi audio",
  "settings.refAudioStreamCodec": "Codec audio del flusso",
  "settings.refAudioStreamProfile":
    "Profilo audio verificato o etichetta dell'estensione del flusso",
  "settings.refAudioStreamChannels": "Numero di canali del flusso",
  "settings.refAudioStreamLanguage": "Codice lingua del flusso",
  "settings.refAudioStreamName":
    "Titolo della traccia audio del flusso, se disponibile",
  "settings.refAudioStreamBitrateKbps": "Bitrate del flusso in kbps",
  "settings.refSectionSubtitleStreams":
    "— Voci annidate dei flussi di sottotitoli",
  "settings.refSubtitleStreamCodec": "Codec dei sottotitoli del flusso",
  "settings.refSubtitleStreamLanguage": "Codice lingua del flusso",
  "settings.refSubtitleStreamName":
    "Titolo della traccia di sottotitoli del flusso, se disponibile",
  "settings.refSubtitleStreamForced":
    "Vero quando il flusso di sottotitoli è contrassegnato come forzato",
  "settings.refSubtitleStreamDefault":
    "Vero quando il flusso di sottotitoli è contrassegnato come predefinito",
  "settings.refSectionBuiltins": "Funzioni Scryer personalizzate",
  "settings.refBuiltinsIntro":
    "Queste funzioni di supporto sono disponibili nelle regole Rego oltre alle funzioni integrate principali di Rego, regex e time. Altri gruppi di funzioni integrate di OPA, come encoding, glob, semver, net e http, non sono disponibili.",
  "settings.subtitles": "Sottotitoli",
  "settings.subtitlesDescription":
    "Configura lingue dei sottotitoli, soglie di corrispondenza, comportamento di sincronizzazione e connessioni ai provider.",
  "settings.existingSubtitleProviders": "Provider di sottotitoli configurati",
  "settings.subtitleProviderType": "Provider",
  "settings.subtitleProviderStatus": "Stato",
  "settings.subtitleProviderFacets": "Tipi di contenuto",
  "settings.subtitleProviderFacetsHelp":
    "Scryer cerca su questo provider solo per i tipi di contenuto selezionati. I consigli del plugin impostano questi valori predefiniti, ma non limitano le tue scelte.",
  "settings.subtitleProviderEmpty":
    "Nessun provider di sottotitoli ancora configurato.",
  "settings.subtitleProviderCreate": "Aggiungi provider di sottotitoli",
  "settings.subtitleProviderCreateNew": "Crea nuovo provider di sottotitoli",
  "settings.subtitleProviderEdit": "Modifica provider di sottotitoli",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Scartare le modifiche correnti al provider di sottotitoli?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Le modifiche correnti al provider di sottotitoli andranno perse.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Provider di sottotitoli creato.",
  "settings.subtitleProviderUpdated": "Provider di sottotitoli aggiornato.",
  "settings.subtitleProviderDeleted": "{{name}} eliminato.",
  "settings.subtitleProviderNoActivity": "Ancora nessuna attività",
  "settings.subtitleProviderDisabledUntil": "Disattivato fino a {{time}}",
  "settings.subtitleProviderLastError": "Ultimo errore {{time}}",
  "settings.subtitleProviderUnknownType":
    "Questo tipo di provider è installato ma lo schema dei suoi campi non è ancora disponibile.",
  "settings.subtitleProviderSecretStored":
    "Il valore salvato viene mantenuto se non viene sostituito",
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
  "settings.sub.syncPluginRequiredTitle":
    "Richiesta la sincronizzazione avanzata dei sottotitoli",
  "settings.sub.syncPluginRequiredDescription":
    "Installa {{plugin}} per sbloccare le impostazioni di correzione automatica dei tempi.",
  "settings.sub.syncPluginLoadingCatalog": "Verifica del catalogo plugin...",
  "settings.sub.syncPluginInstall": "Installa plugin",
  "settings.sub.syncPluginInstalling": "Installazione...",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync non è disponibile nel catalogo plugin.",
  "settings.sub.syncPluginBlocked":
    "Impossibile installare Enhanced Subtitle Sync: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync è installato ma disattivato. Attivalo in Plugin per usare la correzione dei tempi.",
  "settings.sub.syncPluginInstalled": "{{plugin}} installato",
  "settings.sub.syncPluginLoadFailed":
    "Impossibile caricare il catalogo plugin.",
  "settings.sub.syncPluginInstallFailed":
    "Impossibile installare {{plugin}}: {{error}}",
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
  "settings.pp.envDescription":
    "Gli script ricevono un contenuto JSON in SCRYER_METADATA, oltre alle variabili di comodo mostrate qui sotto. I valori possono essere null quando Scryer non li conosce.",
  "settings.pp.created": "Script creato.",
  "settings.pp.updated": "Scritto aggiornato.",
  "settings.pp.deleted": "Copione eliminato.",
  "settings.pp.toggled": "Script {{state}}.",
  "settings.pp.createNewScript": "Crea nuovo script",
  "settings.pp.confirmDiscardTitle":
    "Scartare le modifiche correnti allo script di post-elaborazione?",
  "settings.pp.confirmDiscardDescription":
    "Le modifiche correnti allo script di post-elaborazione andranno perse.",
  "settings.pp.inlineShellConfirmTitle": "Consentire lo script shell inline?",
  "settings.pp.inlineShellConfirmDescription":
    "Gli script di post-elaborazione inline vengono eseguiti tramite la shell del server dopo le importazioni. Salva solo script che hai esaminato e di cui ti fidi.",
  "settings.pp.inlineShellConfirm": "Consenti shell inline",
  "settings.plugins": "Plugin",
  "settings.scripts": "Script",
  "settings.pluginRuntimeMemoryEstimate":
    "Uso di memoria stimato del runtime dei plugin",
  "settings.pluginsRefresh": "Aggiorna registro",
  "settings.pluginAutoUpdateEnabled":
    "Aggiorna automaticamente le patch dei plugin",
  "settings.pluginAutoUpdateEnabledHelp":
    "Se attivo, l’attività pianificata «Plugin Catalog Refresh» (o la sua esecuzione manuale) aggiorna i plugin ufficiali all’ultima versione patch, ad es. 1.0.1 → 1.0.2, e installa build ottimizzate della versione installata quando ne è disponibile una. Le versioni minor e major restano a carico dell’operatore.",
  "settings.pluginsUpdateAll": "Aggiorna tutti",
  "settings.pluginsUpdatingAll": "Aggiornamento di tutti…",
  "settings.host": "Host",
  "settings.port": "Porta",
  "settings.baseUrl": "URL base",
  "settings.externalUrl": "URL esterno",
  "settings.externalUrlHint":
    "URL rivolto al browser usato per i link di riproduzione di Jellyfin o Emby.",
  "label.watchIn": "Guarda su",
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
  "settings.pluginVerifiedCommunity": "Community verificato",
  "settings.pluginUnverified": "Non verificato",
  "settings.pluginOverride": "Sostituzione",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Aggiornamento: v{{version}}",
  "settings.pluginUpgrade": "Aggiorna a v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "Build ottimizzata disponibile",
  "settings.pluginInstallOptimizedBuild": "Installa build ottimizzata",
  "status.pluginInstalled": "Plugin '{{name}}' installato.",
  "status.pluginInstallAlreadyInProgress":
    "Il plugin '{{name}}' è già in fase di installazione o aggiornamento.",
  "status.pluginInstallFailedWithReason":
    "Impossibile installare il plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "Il plugin '{{name}}' è tornato alla versione integrata.",
  "status.pluginUninstalled": "Plugin '{{name}}' disinstallato.",
  "status.pluginUpgraded": "Plugin '{{name}}' aggiornato a v{{version}}.",
  "status.pluginsUpgradeQueued": "Aggiornamenti accodati per {{count}} plugin.",
  "status.pluginAutoUpdateSettingsSaved":
    "Impostazione di aggiornamento automatico dei plugin salvata.",
  "status.pluginToggled": "Plugin '{{name}}' {{state}}.",
  "status.catalogRefreshed": "Catalogo plugin aggiornato.",
  "form.indexerNamePlaceholder": "Il mio indexer Newznab",
  "form.indexerRateLimitSeconds": "Secondi minimi tra le query",
  "form.indexerRateLimitSecondsPlaceholder": "Nessun ritardo",
  "form.indexerRateLimitSecondsInvalid":
    "I secondi minimi tra le query devono essere un numero intero, oppure vuoti per nessun ritardo.",
  "form.indexerMaxQueriesPerMinute": "Query massime al minuto",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Nessun limite",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Le query massime al minuto devono essere un numero intero pari almeno a 1, oppure vuote per nessun limite.",
  "form.indexerMaxRequestsPerMonth": "Richieste massime al mese",
  "form.indexerMaxGrabsPerMonth": "Acquisizioni massime al mese",
  "form.indexerMonthlyLimitPlaceholder": "Nessun limite",
  "form.indexerMonthlyLimitHelp":
    "Conta solo il traffico osservato da questa istanza di Scryer. Un'acquisizione viene riservata prima di scaricare la release e resta conteggiata se l'esito è incerto. I limiti si azzerano alle 00:00 UTC del primo giorno di ogni mese.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Le richieste massime al mese devono essere un numero intero pari almeno a 1, oppure vuote per nessun limite.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Le acquisizioni massime al mese devono essere un numero intero pari almeno a 1, oppure vuote per nessun limite.",
  "form.providerTypePlaceholder": "Tipo provider",
  "form.subtitleProviderValidation":
    "Nome e tipo di provider sono obbligatori.",
  "form.subtitleProviderFacetsRequired":
    "Seleziona almeno un tipo di contenuto. Scryer non cerca mai su un provider che non ne ha.",
  "form.apiKeyInputPlaceholder": "chiave API",
  "form.apiKeyStoredPlaceholder": "memorizzata (lascia vuoto per mantenere)",
  "form.usernamePlaceholder": "nome utente",
  "form.passwordPlaceholder": "password",
  "form.newPasswordPlaceholder": "nuova password",
  "form.indexerValidation": "Nome, tipo provider e URL base sono obbligatori.",
  "qualityProfile.noProfilesFound": "Nessun profilo trovato.",
  "qualityProfile.createNewProfile": "Crea nuovo profilo qualità",
  "qualityProfile.editProfile": "Modifica profilo qualità",
  "qualityProfile.confirmDiscardTitle":
    "Scartare le modifiche correnti al profilo qualità?",
  "qualityProfile.confirmDiscardDescription":
    "Le modifiche correnti al profilo qualità andranno perse.",
  "qualityProfile.profileNameLabel": "Nome profilo",
  "qualityProfile.qualityTiersAndArchival":
    "Livelli di qualità e qualità archivistica",
  "qualityProfile.qualityPreference": "Preferenza di qualità",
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
  "qualityProfile.personaAudiophile": "Audiofilo",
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
  "episode.recap": "Riepilogo",
  "episode.titleTba": "Da annunciare",
  "episode.special": "Speciale",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternativo",
  "seasonSection.seasonSearchResults": "Risultati di ricerca di {{season}}",
  "seasonSection.noEpisodeRecords":
    "Nessun episodio registrato per questa stagione.",
  "seriesOverview.selectColumn": "Seleziona",
  "seriesOverview.layoutSeasonOther": "Altri episodi",
  "seriesOverview.officialEpisodeNumber": "Numero ufficiale: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Seleziona {{name}}",
  "seriesOverview.selectSeasonForDelete":
    "Seleziona tutti gli episodi di {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles": "Elimina {{count}} selezionati",
  "seriesOverview.deleteEpisodeFilesTitle":
    "Elimina i file degli episodi selezionati",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Questa operazione elimina definitivamente dal disco i file degli episodi selezionati. Gli episodi restano registrati.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{files}} file in {{episodes}} episodi",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "Non è stato possibile visualizzare l'anteprima di {{count}} file, la cui eliminazione potrebbe non riuscire.",
  "mediaFile.pendingScan": "Scansione in attesa",
  "mediaFile.scanFailed": "Scansione fallita",
  "mediaFile.reviewRequired": "Esame richiesto",
  "mediaFile.discReviewInventory":
    "Titoli dall'ultima ispezione. La selezione salvata e le associazioni degli episodi restano invariate finché non salvi una scelta validata.",
  "scoring.current": "Punteggio attuale",
  "scoring.score": "Punteggio",
  "scoring.previous": "Punteggio precedente",
  "scoring.change": "Variazione",
  "scoring.decision": "Decisione",
  "scoring.manualOverride": "Selezione manuale",
  "scoring.needsRefresh": "Da aggiornare",
  "scoring.timeSensitive": "Sensibile al tempo",
  "scoring.customRule": "Regola personalizzata",
  "scoring.systemRule": "Regola di sistema",
  "scoring.rejected": "Rifiutata",
  "scoring.refreshOne": "Aggiorna punteggio",
  "scoring.refreshSelected": "Aggiorna punteggi",
  "scoring.refreshFailed":
    "Impossibile aggiornare i punteggi. Controlla la selezione e i permessi.",
  "mediaFile.primary": "Principale",
  "mediaFile.additional": "Aggiuntivo",
  "mediaFile.makePrimary": "Rendi principale",
  "mediaFile.audioCount": "{{count}} audio",
  "mediaFile.commentary": "Commento",
  "mediaFile.audioDescription": "Audiodescrizione",
  "mediaFile.hearingImpaired": "Per non udenti",
  "mediaFile.program": "Programma {{id}}",
  "mediaFile.discTitle": "Titolo di riproduzione del disco",
  "mediaFile.discReviewAction": "Il disco richiede attenzione",
  "mediaFile.discOutcomeAutomatic":
    "Riproduzione del titolo {{id}} ({{duration}}), scelto automaticamente come il titolo completo più lungo.",
  "mediaFile.discOutcomeManual":
    "Riproduzione del titolo {{id}} ({{duration}}), scelto da te. La selezione automatica è disattivata per questo disco.",
  "mediaFile.discOutcomeUnselected":
    "Non è stato possibile scegliere alcun titolo riproducibile. Scegline uno qui sotto.",
  "mediaFile.discOutcomeIncomplete":
    "L'ispezione del titolo scelto non è stata completata ({{status}}). Scegli un titolo completo o ricontrolla il file.",
  "mediaFile.discChooseTitle": "Quale titolo riprodurre",
  "mediaFile.discAutomaticCurrent": "Attualmente il titolo {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} capitoli",
  "mediaFile.discTitleAudioCount": "{{count}} tracce audio",
  "mediaFile.discTitleNotSelectable": "Ispezione {{status}}",
  "mediaFile.discTitleMissing": "Non più presente sul disco",
  "mediaFile.discPlaying": "In riproduzione",
  "mediaFile.discUseTitle": "Usa questo titolo",
  "mediaFile.discStreamsAndChapters": "Flussi e capitoli",
  "mediaFile.discTechnicalDetails": "Dettagli tecnici",
  "mediaFile.discTitleIdentity": "Titolo {{id}}",
  "mediaFile.discInspectTitles": "Ispeziona flussi e capitoli dei titoli",
  "mediaFile.discAngleInventory":
    "{{count}} angolazioni. L'ispezione multimediale copre la prima angolazione, quando disponibile.",
  "mediaFile.discTitleAliases": "ID di titoli equivalenti: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "L'ispezione di questo titolo ha raggiunto il suo limite di analisi.",
  "mediaFile.discTitleStreams": "Flussi del titolo",
  "mediaFile.discTitleStreamsUnknown":
    "Non sono stati recuperati metadati dei flussi per questo titolo.",
  "mediaFile.discTitleChapters": "Capitoli del titolo",
  "mediaFile.discTitleChaptersUnknown":
    "Non sono stati recuperati metadati dei capitoli per questo titolo.",
  "mediaFile.discChapterIdentity": "Capitolo {{id}}",
  "mediaFile.discEpisodeMapping": "Associa i titoli del disco agli episodi",
  "mediaFile.discMappingScope":
    "Scegli un episodio per ogni titolo di riproduzione creato sul disco. I titoli non associati non rendono disponibili episodi. L'ISO resta un unico file.",
  "mediaFile.discMappingSave": "Salva le associazioni degli episodi",
  "mediaFile.discMappingFailed":
    "Impossibile salvare le associazioni degli episodi",
  "mediaFile.discMappingLoading": "Caricamento degli episodi…",
  "mediaFile.discMappingNone": "Nessun episodio",
  "mediaFile.discAutomatic": "Automatico: titolo valido più lungo",
  "mediaFile.discSaving": "Ispezione del titolo…",
  "mediaFile.discSelectionFailed":
    "Impossibile salvare la selezione del titolo del disco",
  "mediaFile.analysisHeading": "Ispezione multimediale {{status}}",
  "mediaFile.analysisLatestInspection":
    "Ultima ispezione {{status}} alle {{time}}",
  "mediaFile.analysisPreviousRetained":
    "L'ispezione salvata precedente viene mantenuta.",
  "mediaFile.analysisNoneSaved": "Nessuna ispezione salvata per questo file.",
  "mediaFile.analysisBudgetExhausted":
    "Il limite dell'ispezione è stato esaurito.",
  "mediaFile.analysisSummary":
    "Durata {{duration}} · complessivo {{overall}} · video {{video}}",
  "mediaFile.analysisBudgetStopped":
    "Ispezione interrotta al raggiungimento del limite di analisi.",
  "mediaFile.analysisProgram": "Programma {{id}}",
  "mediaFile.analysisProgramStreams": "flussi {{ids}}",
  "mediaFile.analysisSelected": "selezionato",
  "mediaFile.analysisChapters": "Capitoli",
  "mediaFile.analysisAttachments": "Allegati",
  "mediaFile.analysisUnknownType": "tipo sconosciuto",
  "mediaFile.analysisBytes": "{{count}} byte",
  "mediaFile.analysisCaptionService":
    "Servizio di didascalie {{standard}} {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "lingua sconosciuta",
  "mediaFile.streamUnknownCodec": "codec sconosciuto",
  "mediaFile.streamLanguage": "Lingua",
  "mediaFile.streamProfileLevel": "Profilo / livello",
  "mediaFile.streamBitrate": "Bitrate",
  "mediaFile.streamEstimatedBitrate": "Bitrate stimato",
  "mediaFile.streamDimensions": "Dimensioni",
  "mediaFile.streamPixelFormat": "Formato pixel / profondità",
  "mediaFile.streamFieldOrder": "Ordine dei campi",
  "mediaFile.streamAspectRotation": "Proporzioni / rotazione",
  "mediaFile.streamDeclaredFrameRate": "Frequenza dei fotogrammi dichiarata",
  "mediaFile.streamObservedFrameRate": "Frequenza dei fotogrammi osservata",
  "mediaFile.streamVfrUnknown":
    "frequenza dei fotogrammi variabile sconosciuta",
  "mediaFile.streamVfrObserved": "frequenza dei fotogrammi variabile osservata",
  "mediaFile.streamVfrNotObserved": "frequenza dei fotogrammi costante",
  "mediaFile.streamHdr": "Segnali HDR",
  "mediaFile.streamNoHdr": "nessuno",
  "mediaFile.streamColor": "Primari colore / trasferimento / matrice",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Luminanza di mastering",
  "mediaFile.streamDolbyVision": "Profilo / compatibilità Dolby Vision",
  "mediaFile.streamChannels": "Canali / disposizione",
  "mediaFile.streamSampleRate": "Frequenza di campionamento / formato",
  "mediaFile.streamSampleDepth": "Profondità di campionamento",
  "mediaFile.streamUnknownLayout": "disposizione sconosciuta",
  "mediaFile.diagnose": "Ispeziona le intestazioni strutturali",
  "mediaFile.diagnosing": "Ispezione delle intestazioni…",
  "mediaFile.diagnosticsFailed": "Impossibile ispezionare questo file",
  "mediaFile.diagnosticsScope":
    "Il campionamento limitato delle intestazioni non convalida ogni pacchetto né il contenuto decodificato di immagini e audio.",
  "mediaFile.diagnosticsRead": "{{bytes}} byte letti in {{milliseconds}} ms",
  "mediaFile.diagnosticsSamples":
    "{{packets}} pacchetti di trasporto e {{frames}} intestazioni di fotogramma campionati",
  "mediaFile.diagnosticsCoverage": "{{percent}}% dei byte sorgente ispezionati",
  "mediaFile.diagnosticsRanges": "Intervalli di byte ispezionati",
  "mediaFile.diagnosticsTruncated":
    "Alcuni intervalli o avvisi sono stati omessi perché è stato raggiunto il limite del rapporto.",
  "mediaFile.subtitleCount": "{{count}} sottotitoli",
  "mediaFile.delete": "Elimina file",
  "mediaFile.markBad": "Segna come difettoso",
  "mediaFile.markBadFile": "Segna come difettoso: {{file}}",
  "mediaFile.numberedVersion": "Versione del file {{number}}",
  "mediaFile.markBadDescription":
    "Segnala {{file}} come difettoso. Le regole di segnalazione o un operatore decidono cosa succede dopo.",
  "mediaFile.markBadOnly": "Segna solo come difettoso",
  "mediaFile.markBadOnlyHint":
    "Mantieni il file su disco e segnalo come difettoso, così lo stesso file non viene importato di nuovo per questo titolo.",
  "mediaFile.markBadDeleteSearch": "Segna come difettoso, elimina e cerca",
  "mediaFile.markBadDeleteSearchHint":
    "Chiedi anche a un operatore di eliminare il file e cercarne un sostituto.",
  "mediaFile.markBadReason": "Cosa non va in questo file?",
  "mediaIssue.reasonLabel": "Motivo",
  "mediaIssue.reason.corrupted": "Non si riproduce o si riproduce danneggiato",
  "mediaIssue.reason.wrongContent": "Film o episodio sbagliato",
  "mediaIssue.reason.wrongLanguage": "Lingua audio sbagliata",
  "mediaIssue.reason.audioOutOfSync": "Audio non sincronizzato",
  "mediaIssue.reason.poorQuality":
    "Molto peggiore di quanto indichi la sua qualità",
  "mediaIssue.reason.other": "Altro",
  "mediaFile.submitBadReport": "Invia segnalazione",
  "mediaFile.markBadSubmitted": "Segnalazione di media difettoso inviata",
  "mediaFile.markBadSubmitFailed":
    "Impossibile inviare la segnalazione. Verifica che questa versione sia ancora disponibile e riprova.",
  "mediaIssue.reviewTitle": "Revisione dei media difettosi",
  "mediaIssue.reviewHint":
    "Un file segnato come difettoso può essere ripristinato dalle release bloccate del suo titolo.",
  "mediaIssue.library": "Libreria",
  "mediaIssue.reviewStatus": "Stato della revisione",
  "mediaIssue.pending": "In attesa di revisione",
  "mediaIssue.approved": "Accettata",
  "mediaIssue.rejected": "Rifiutata",
  "mediaIssue.canceled": "Annullata",
  "mediaIssue.allReports": "Tutte le segnalazioni",
  "mediaIssue.noPending":
    "Nessuna segnalazione in attesa di revisione in questa libreria.",
  "mediaIssue.noReports":
    "Nessuna segnalazione di media difettosi in questa libreria.",
  "mediaIssue.reportsFailed":
    "Impossibile caricare le segnalazioni. Aggiorna per riprovare.",
  "mediaIssue.previousPage": "Pagina precedente",
  "mediaIssue.nextPage": "Pagina successiva",
  "mediaIssue.viewReport": "Visualizza segnalazione",
  "mediaIssue.hideReport": "Nascondi segnalazione",
  "mediaIssue.episodes": "Episodi",
  "mediaIssue.requestedAction": "Azione richiesta",
  "mediaIssue.approvedAction": "Azione eseguita",
  "mediaIssue.executionError": "Errore di esecuzione",
  "mediaIssue.notStarted": "Nessuna azione avviata",
  "mediaIssue.blocked": "Segnato come difettoso",
  "mediaIssue.deleting": "Eliminazione in corso",
  "mediaIssue.deleteFailed": "Eliminazione non riuscita",
  "mediaIssue.noEligibleRelease": "Nessuna release sostitutiva idonea",
  "mediaIssue.downloadQueued": "Download sostitutivo accodato",
  "mediaIssue.replacementImported": "Sostituto importato",
  "mediaIssue.searching": "Ricerca del sostituto",
  "mediaIssue.delete": "Elimina",
  "mediaIssue.deleteTitle": "Eliminare questo file e cercare di nuovo?",
  "mediaIssue.deleteHint":
    "Il file viene segnato come difettoso ed eliminato, insieme a qualsiasi copia rimasta nella sua cartella di download. Scryer cerca poi un sostituto.",
  "mediaIssue.deleteRecycleHint":
    "Il file viene segnato come difettoso e spostato nel cestino, insieme a qualsiasi copia rimasta nella sua cartella di download. Scryer cerca poi un sostituto.",
  "mediaIssue.deletePermanentHint":
    "Il cestino è disattivato. Il file viene segnato come difettoso ed eliminato definitivamente, insieme a qualsiasi copia rimasta nella sua cartella di download. Scryer cerca poi un sostituto.",
  "mediaIssue.deleteAndSearch": "Elimina e cerca",
  "mediaIssue.markBadKeepFile": "Segna come difettoso, mantieni il file",
  "mediaIssue.markBadTitle": "Segnare questo file come difettoso?",
  "mediaIssue.markBadHint":
    "Il file resta su disco. Lo stesso file non viene importato di nuovo per questo titolo.",
  "mediaIssue.rejectTitle": "Rifiutare questa segnalazione?",
  "mediaIssue.hardLinkedPair":
    "Questo file ha un hardlink alla sua copia nella cartella di download, quindi entrambi i nomi puntano agli stessi dati. L'eliminazione libera spazio solo se vengono rimossi entrambi i nomi. Elimina entrambi i nomi oppure annulla.",
  "mediaIssue.deleteBothNames": "Elimina entrambi i nomi",
  "mediaIssue.unexpectedPreviewScope":
    "L'anteprima non identifica esattamente un file multimediale, quindi questo file non può essere eliminato.",
  "mediaIssue.reviewSaved":
    "Revisione salvata. Passa a Tutte le segnalazioni per vederne lo stato di esecuzione.",
  "mediaIssue.recycleBinUnavailable":
    "Il cestino è attivo ma non può essere usato, quindi non è stato eliminato nulla. Controlla le sue impostazioni oppure segna il file come difettoso e mantienilo.",
  "mediaIssue.remediationUnavailable":
    "Questa segnalazione non è idonea per l'azione selezionata.",
  "mediaIssue.reportedFileChanged":
    "Il file segnalato non corrisponde più alla segnalazione. Richiedi una nuova segnalazione sul file attuale.",
  "mediaIssue.reject": "Rifiuta",
  "mediaIssue.rejectHint":
    "Il file non viene segnato come difettoso e nulla cambia sul disco.",
  "subtitle.batchProgress":
    "Ricerca dei sottotitoli: {{completed}} di {{total}} elaborati.",
  "subtitle.batchCompleted":
    "Ricerca dei sottotitoli terminata: {{downloaded}} scaricati, {{warnings}} elementi con avvisi.",
  "subtitle.batchRunFailed":
    "Ricerca dei sottotitoli non riuscita. Controlla i dettagli del job e riprova.",
  "subtitle.batchSearch": "Cerca sottotitoli",
  "subtitle.batchQueued": "Ricerca dei sottotitoli accodata in background.",
  "subtitle.batchFailed": "Impossibile accodare la ricerca dei sottotitoli.",
  "subtitle.batchSelectionInvalid":
    "Seleziona da uno a 1000 episodi della stessa serie.",
  "subtitle.batchLanguagesRequired":
    "Configura le lingue dei sottotitoli desiderate prima di cercare.",
  "subtitle.batchAlreadyRunning":
    "È già in esecuzione un gruppo di ricerca sottotitoli per episodi.",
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
  "subtitle.providersRequiredTitle": "Provider di sottotitoli richiesto",
  "subtitle.providersRequiredBody":
    "Aggiungi e attiva almeno un provider di sottotitoli prima di cercare i sottotitoli.",
  "subtitle.providersRequiredAction": "Apri i provider di sottotitoli",
  "subtitle.providerUnavailableTitle": "Servizio sottotitoli non disponibile",
  "subtitle.providerUnavailableBody":
    "Il servizio sottotitoli non è disponibile per questo file in questo momento.",
  "subtitle.subtitlesDisabledTitle":
    "I download dei sottotitoli sono disattivati",
  "subtitle.subtitlesDisabledBody":
    "Attiva i download dei sottotitoli nelle impostazioni dei sottotitoli prima di cercarli.",
  "subtitle.blocklist": "Lista di blocco",
  "subtitle.blocklisted": "Sottotitolo aggiunto alla lista di blocco",
  "subtitle.deleted": "Sottotitolo eliminato",
  "subtitle.onDisk": "Su disco",
  "subtitle.releaseInfo": "Release",
  "subtitle.provider": "Fornitore",
  "subtitle.flags": "Indicatori",
  "subtitle.synced": "Sincronizzato",
  "settings.fillerPolicyLabel": "Politica episodi filler",
  "settings.fillerPolicyDownloadAll": "Scarica tutti gli episodi",
  "settings.fillerPolicySkipFiller": "Salta episodi filler",
  "settings.recapPolicyLabel": "Politica episodi recap",
  "settings.recapPolicyDownloadAll": "Scarica tutti gli episodi",
  "settings.recapPolicySkipRecap": "Salta episodi recap",
  "settings.releaseNumberingLabel": "Numerazione delle release",
  "settings.releaseNumberingAuto": "Automatica",
  "settings.releaseNumberingOfficial": "Ordine ufficiale",
  "settings.releaseNumberingAlternate": "Ordine alternativo",
  "settings.releaseNumberingDvd": "Ordine DVD",
  "settings.releaseNumberingHelper":
    "Come vengono letti i numeri degli episodi nei nomi delle release.",
  "settings.libraryNumberingLabel": "Numerazione della libreria",
  "settings.libraryNumberingOfficial": "Stagioni ufficiali",
  "settings.libraryNumberingCommunity": "Stagioni della community",
  "settings.libraryNumberingSameAsOfficial":
    "Uguale all'ufficiale per questa serie",
  "settings.libraryNumberingSwitchTitle":
    "Rinomina i file per la nuova numerazione della libreria",
  "settings.libraryNumberingSwitched": "Numerazione della libreria cambiata",
  "settings.monitorSpecialsLabel": "Monitora speciali e OVA",
  "settings.monitorSpecialsDescription":
    "Monitora automaticamente episodi speciali e OVA quando si aggiunge un anime",
  "settings.interSeasonMoviesLabel": "Film tra le stagioni",
  "settings.interSeasonMoviesDescription":
    "Crea voci narrative per i film canonici tra le stagioni",
  "settings.monitorFillerMoviesLabel": "Monitorare i filmati di riempimento",
  "settings.monitorFillerMoviesDescription":
    "Includi i film classificati come riempitivi nella coda di download",
  "settings.importModeLabel": "Modalità di importazione",
  "settings.importModeDescription":
    "Scegli se Scryer conserva il file lato download o lo rimuove dopo un'importazione verificata nella libreria.",
  "settings.importModeHardlinkCopy": "Hardlink / Copia",
  "settings.importModeMove": "Sposta",
  "settings.setPermissionsLinuxLabel": "Imposta i permessi Unix",
  "settings.setPermissionsLinuxDescription":
    "Applica la modalità dei file e il gruppo configurati nelle importazioni su Unix. I gruppi numerici sono trattati come GID.",
  "settings.fileChmodLabel": "Chmod dei file",
  "settings.folderChmodLabel": "Chmod delle cartelle",
  "settings.chownGroupLabel": "Gruppo proprietario",
  "settings.fileChmodDeriveFromFolder": "Deriva dal chmod delle cartelle",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Scrittura per il proprietario, lettura per tutti gli altri",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Scrittura per proprietario e gruppo, lettura per gli altri",
  "settings.chmodPresetOwnerGroupWrite": "Scrittura per proprietario e gruppo",
  "settings.chmodPresetOwnerWriteGroupRead":
    "Scrittura per il proprietario, lettura per il gruppo",
  "settings.chmodPresetEveryoneWrite": "Scrittura per tutti",
  "settings.chmodPresetCustom": "Personalizzato",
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
  "settings.identityStorageTitle": "Identità e archiviazione",
  "settings.mediaProfilesTitle": "Profili multimediali",
  "settings.mediaProfilesHelp":
    "Lascia su Eredita il predefinito del catalogo per seguire il catalogo, oppure sostituiscilo per singola libreria. Il valore risolto è mostrato sotto ogni controllo.",
  "settings.importBehaviorTitle": "Comportamento di importazione",
  "settings.libraryUnsavedChanges": "Modifiche non salvate",
  "settings.nfoWriteOnImportLabel": "Scrivi NFO all'importazione",
  "settings.nfoWriteOnImportDescription":
    "Scrivi file di metadati .nfo compatibili con Kodi/Jellyfin/Emby accanto ai media importati; un file .nfo esistente non viene mai sovrascritto",
  "settings.plexmatchWriteOnImportLabel": "Scrivi .plexmatch all'importazione",
  "settings.plexmatchWriteOnImportDescription":
    "Scrivi file di suggerimento Plex per un abbinamento serie preciso senza indovinare il nome",
  "settings.minAvailabilityLabel": "Disponibilità minima",
  "settings.minAvailability.default": "Usa il predefinito della libreria",
  "settings.minAvailability.announced": "Annunciato",
  "settings.minAvailability.in_cinemas": "Al cinema",
  "settings.minAvailability.released": "Uscito",
  "status.titleRequired": "Il titolo è obbligatorio.",
  "status.facetRequired": "Il tipo è obbligatorio.",
  "status.catalogAddSuccess": "{{name}} aggiunto al catalogo.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} aggiunto al catalogo. Ricerca automatica accodata.",
  "status.requestSubmitted": "Richiesta inviata per {{name}}.",
  "status.queueSuccess": "{{name}} accodato",
  "status.primaryMovieFileUpdated": "File principale del film aggiornato",
  "status.blocklistEntryCleared": "Release bloccata rimossa",
  "status.episodeFilesDeleteQueued":
    "Eliminazione di {{count}} file di episodi accodata",
  "status.episodeFilesDeleted": "{{count}} file di episodi eliminati",
  "status.mediaFileDeleteQueued": "Eliminazione del file multimediale accodata",
  "status.mediaFileDeleted": "File multimediale eliminato",
  "status.queuedLatest": "Accodata l'ultima release per {{name}}",
  "status.nothingFound": "Nessun risultato trovato.",
  "status.searchingTvdb": 'Ricerca metadati TVDB per "{{query}}".',
  "status.foundTvdb": "Trovati {{count}} risultato/i TVDB.",
  "status.foundNzb": "Trovati {{count}} risultato/i NZBGeek.",
  "status.renamePreviewGenerated":
    "Anteprima rinomina pronta: {{renamable}} di {{total}} file rinominabili.",
  "status.renameQueued":
    "Rinomina in background; l'avanzamento appare in Attività.",
  "status.releaseMissingCandidateToken":
    "La release selezionata non dispone di un token candidato verificato.",
  "status.searchResultsExpired": "Risultati di ricerca scaduti, cerca di nuovo",
  "status.deleteCatalogConfirm":
    "Rimuovere {{name}} dal catalogo? Usa l'opzione qui sotto per rimuovere anche i file locali.",
  "status.bulkMonitorSuccess": "{{count}} titoli monitorati.",
  "status.bulkMonitorPartial":
    "{{count}} titoli monitorati; {{failed}} non riusciti.",
  "status.bulkMonitorFailed": "Impossibile monitorare i titoli selezionati.",
  "status.bulkUnmonitorSuccess": "{{count}} titoli rimossi dal monitoraggio.",
  "status.bulkUnmonitorPartial":
    "{{count}} titoli rimossi dal monitoraggio; {{failed}} non riusciti.",
  "status.bulkUnmonitorFailed":
    "Impossibile rimuovere dal monitoraggio i titoli selezionati.",
  "status.bulkTitleUpdateSuccess": "{{count}} titoli aggiornati.",
  "status.bulkTitleUpdatePartial":
    "{{count}} titoli aggiornati; {{failed}} non riusciti.",
  "status.bulkTitleUpdateFailed":
    "Impossibile aggiornare i titoli selezionati.",
  "status.bulkDeletePreviewFailed":
    "Impossibile preparare l'anteprima di eliminazione per {{failed}} titoli selezionati.",
  "status.bulkTitleDeleteFailed": "Impossibile eliminare i titoli selezionati.",
  "status.bulkRenamePreviewFailed":
    "Impossibile visualizzare l'anteprima delle rinomine per {{failed}} titoli.",
  "status.bulkRenameFailed": "Impossibile rinominare i titoli selezionati.",
  "status.bulkRenameQueued":
    "Rinomina di {{count}} titoli in background; l'avanzamento appare in Attività.",
  "status.bulkRenameForbidden":
    "Non hai il permesso di rinominare titoli in tutte le librerie selezionate.",
  "status.titleMatchUpdated": "Corrispondenza aggiornata per {{name}}.",
  "status.languageChanged":
    "Lingua dell'interfaccia impostata su {{language}}.",
  "status.languageSaveFailed":
    "Impossibile salvare la lingua nel tuo profilo; gli altri browser mantengono la lingua attuale.",
  "status.catalogViewSaveFailed":
    "Impossibile salvare questo layout nel tuo profilo; si applica solo a questo browser.",
  "status.editingIndexer": "Modifica indexer {{name}}",
  "status.editingDownloadClient": "Modifica client di download {{name}}",
  "status.editingSubtitleProvider":
    "Modifica del provider di sottotitoli {{name}}",
  "status.deletingUser": "Eliminare l'utente {{name}}?",
  "status.deletingUserListsWarning":
    "Anche le liste seguite da questo utente e la loro cronologia di sincronizzazione vengono eliminate.",
  "status.userDeleted": "Utente {{name}} eliminato.",
  "status.userLoginEnabled": "Accesso attivato per {{name}}.",
  "status.userLoginDisabled": "Accesso disattivato per {{name}}.",
  "status.deletingIndexer": "Eliminare l'indexer {{name}}?",
  "status.deletingSubtitleProvider":
    "Eliminare il provider di sottotitoli {{name}}?",
  "status.userRequired": "Nome utente e password sono obbligatori.",
  "status.passwordRequired": "La password è obbligatoria.",
  "status.failedToCreate": "Impossibile creare l'elemento.",
  "status.failedToDelete": "Impossibile eliminare l'elemento.",
  "status.failedToLoad": "Impossibile caricare i dati.",
  "status.failedToUpdate": "Impossibile aggiornare l'elemento.",
  "status.managePermissionsRequired":
    "Per modificare i permessi è necessario Gestisci permessi.",
  "status.indexerCreated": "Indexer salvato.",
  "status.indexerUpdated": "Indexer aggiornato.",
  "status.indexerSynced": "Indexer gestiti da {{name}} sincronizzati.",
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
  "status.indexerConnectionTestFailed":
    "Test di connessione dell'indexer non riuscito.",
  "status.testingSubtitleProviderConnection":
    "Test della connessione al provider di sottotitoli…",
  "status.subtitleProviderConnectionTestPassed":
    "Test della connessione al provider di sottotitoli superato.",
  "status.subtitleProviderConnectionTestFailed":
    "Test della connessione al provider di sottotitoli non riuscito.",
  "status.ruleCreated": "Regola salvata.",
  "status.ruleUpdated": "Regola aggiornata.",
  "status.ruleDeleted": "Regola {{name}} eliminata.",
  "status.ruleToggled": "Regola {{name}} {{state}}.",
  "status.editingRule": "Modifica regola {{name}}",
  "status.deletingRule": "Eliminare la regola {{name}}?",
  "status.mediaServerCreated": "Connessione al media server salvata.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Connessione al media server salvata, ma queste sottoscrizioni di aggiornamento della libreria non sono state create: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Connessione al media server aggiornata.",
  "status.mediaServerDeleted": "Media server {{name}} eliminato.",
  "status.plexServersDiscovered": "Server Plex caricati.",
  "status.editingMediaServer": "Modifica del media server {{name}}",
  "status.deletingMediaServer": "Eliminare il media server {{name}}?",
  "status.testingMediaServerConnection": "Test della connessione a {{server}}…",
  "status.mediaServerConnectionTestPassed":
    "Test della connessione a {{server}} superato.",
  "status.mediaServerConnectionTestFailed":
    "Test della connessione a {{server}} non riuscito.",
  "status.downloadClientCreated": "Client di download salvato.",
  "status.downloadClientUpdated": "Client di download aggiornato.",
  "status.downloadClientDeletedWithMappings":
    "Client di download {{name}} eliminato. {{count}} indexer sono tornati ad Automatico.",
  "status.indexerDownloadClientMappingSaving":
    "Salvataggio dell'instradamento del client di download…",
  "status.indexerDownloadClientMappingSaved":
    "Instradamento del client di download salvato per {{name}}.",
  "status.testingDownloadClient": "Test connessione {{client}}…",
  "status.downloadClientConnectionTestPassed":
    "Test connessione {{client}} superato.",
  "status.downloadClientConnectionTestFailed":
    "Test di connessione di {{client}} non riuscito.",
  "status.autoSearchNoCandidates":
    "Nessuna release trovata per {{name}}: nessun indexer ha restituito candidati. Controlla le categorie di routing e lo stato degli indexer.",
  "status.autoSearchAllRejected":
    "Nessuna release trovata per {{name}}: la ricerca automatica ha rifiutato tutti i {{count}} candidati. {{reasons}}",
  "status.queueFailed": "Operazione sulla coda non riuscita.",
  "status.grabFailed": "L'acquisizione non è riuscita.",
  "status.grabResultUnavailable":
    "L'acquisizione è terminata, ma il suo risultato non è più disponibile. Controlla la coda dei download.",
  "status.grabOutcomeUnknown":
    "Non è stato possibile seguire l'acquisizione fino alla fine. Controlla la coda dei download.",
  "status.apiError": "Richiesta non riuscita",
  "status.permissionDenied": "Non hai il permesso per questa azione.",
  "user.created": "Utente {{name}} creato.",
  "user.permissionsUpdated": "Permessi aggiornati per {{name}}.",
  "user.passwordUpdated": "Password aggiornata per {{name}}.",
  "user.mfaReset": "Fattori di autenticazione reimpostati per {{name}}.",
  "profile.accountInfo": "Account",
  "profile.appearance": "Aspetto",
  "profile.facetVisibility": "Tipi di media",
  "profile.facetVisibilityDescription":
    "Scegli quali tipi di media compaiono in navigazione, scoperta, ricerca e selettori. I titoli che hai già restano raggiungibili.",
  "profile.facetVisibilityLastVisible":
    "Almeno un tipo di media deve restare visibile.",
  "profile.facetVisibilityDisabledByAdmin":
    "Un amministratore ha disattivato questo tipo di media per tutti.",
  "profile.facetVisibilitySaved": "Preferenza dei tipi di media salvata.",
  "profile.appearanceDescription":
    "Personalizza l'aspetto di Scryer per il tuo account.",
  "profile.highlightColor": "Colore di evidenziazione",
  "profile.highlightColorHelp":
    "Usato per la selezione, la navigazione attiva, i badge e le azioni principali.",
  "profile.highlightColorCustom": "Colore personalizzato",
  "profile.highlightColorModel": "Modello di colore",
  "profile.highlightColorApply": "Applica colore",
  "profile.highlightColorCancel": "Annulla",
  "profile.highlightColorSaved": "Colore di evidenziazione aggiornato.",
  "profile.highlightColorSaveFailed":
    "Impossibile aggiornare il colore di evidenziazione.",
  "color.indigo": "Indaco",
  "color.violet": "Viola",
  "color.sky": "Cielo",
  "color.teal": "Verde acqua",
  "color.emerald": "Smeraldo",
  "color.green": "Verde",
  "color.cyan": "Ciano",
  "color.rose": "Rosa",
  "color.red": "Rosso",
  "color.fuchsia": "Fucsia",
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
  "profile.passkeyDeleteConfirmTitle": "Eliminare la passkey?",
  "profile.passkeyDeleteConfirmDescription":
    "Questa passkey non potrà più accedere al tuo account.",
  "profile.passkeyDeleteFailed": "Impossibile rimuovere la passkey.",
  "profile.passkeyOperationFailed": "La richiesta passkey non è riuscita.",
  "profile.totp": "App di autenticazione",
  "profile.totpDescription":
    "Usa un codice monouso da 1Password o da un'altra app di autenticazione per la verifica aggiuntiva.",
  "profile.totpStartEnrollment": "Configura l'app di autenticazione",
  "profile.totpOpenSetupLink": "Apri il link di configurazione",
  "profile.totpSecret": "Chiave di configurazione",
  "profile.totpCode": "Codice monouso",
  "profile.totpVerifyAndEnable": "Verifica e attiva",
  "profile.totpEnabled": "App di autenticazione attivata.",
  "profile.totpDisabled": "App di autenticazione scollegata.",
  "profile.totpEnabledAt": "Attivata",
  "profile.totpLastUsedAt": "Ultimo utilizzo",
  "profile.totpRecoveryRemaining": "Codici di recupero rimasti",
  "profile.totpRecoveryCodes": "Codici di recupero",
  "profile.totpActionDescription":
    "Inserisci un codice dell'app di autenticazione per gestirla.",
  "profile.totpDisable": "Scollega l'app di autenticazione",
  "profile.totpRegenerateRecoveryCodes": "Nuovi codici di recupero",
  "profile.totpRecoveryCodesRegenerated": "Codici di recupero rigenerati.",
  "profile.totpOperationFailed":
    "Richiesta all'app di autenticazione non riuscita.",
  "profile.linkedAccountsEmpty": "Nessun account esterno ancora collegato.",
  "profile.linkedAccountsLoadFailed":
    "Impossibile caricare gli account collegati.",
  "profile.linkAccountLoadFailed":
    "Impossibile caricare le opzioni di collegamento.",
  "profile.linkedAccountConnection": "Connessione",
  "profile.linkedAccountUnknownConnection": "Connessione sconosciuta",
  "profile.linkedAccountStatus": "Stato",
  "profile.linkJellyfinAccount": "Collega Jellyfin / Silo",
  "profile.linkPlexAccount": "Collega Plex",
  "profile.linkAccountConnection": "Connessione",
  "profile.linkAccountUsername": "Nome utente",
  "profile.linkAccountChooseAccount": "Scegli un account",
  "profile.linkAccountAlreadyLinked": "{{username}} (già collegato)",
  "profile.linkAccountPassword": "Password",
  "profile.linkAccountPasswordlessHint":
    "Lascia vuoto se questo account Jellyfin non ha una password. Gli account senza password possono essere collegati, ma non possono essere usati per accedere a Scryer.",
  "profile.linkAccountSubmit": "Collega account",
  "profile.linkAccountCancel": "Annulla",
  "profile.linkAccountNoConnections": "Nessuna connessione idonea disponibile.",
  "profile.linkAccountLinked": "Account esterno collegato.",
  "profile.linkAccountFailed": "Impossibile collegare l'account esterno.",
  "profile.signInWithPlexToLink": "Accedi con Plex",
  "profile.unlinkAccount": "Scollega",
  "profile.linkedAccountUnlinked": "Account collegato rimosso.",
  "profile.linkedAccountUnlinkFailed": "Impossibile scollegare l'account.",
  "auth.signIn": "Accedi",
  "auth.signingIn": "Accesso in corso…",
  "auth.username": "Nome utente",
  "auth.password": "Password",
  "auth.totpCode": "Codice monouso",
  "auth.signInFailedGeneric":
    "Accesso non riuscito. Controlla i dati di accesso e riprova.",
  "auth.signInRateLimited":
    "Troppi tentativi di accesso. Attendi un momento e riprova.",
  "auth.signInWithScryerPassword": "Accedi con la password di Scryer",
  "auth.signInWithJellyfin": "Accedi con Jellyfin / Silo",
  "auth.jellyfinFailed": "Accesso con Jellyfin non riuscito.",
  "auth.signInWithPlex": "Accedi con Plex",
  "auth.plexFailed": "Accesso con Plex non riuscito.",
  "auth.plexPinFlowPending": "Completa l'accesso nella finestra di Plex.",
  "auth.passkeySigningIn": "Accesso con passkey…",
  "auth.passkeyUnsupported": "Questo browser non supporta le passkey.",
  "auth.passkeyCancelled": "La richiesta della passkey è stata annullata.",
  "auth.totpCodeRequired":
    "Inserisci il codice monouso di Scryer per completare l'accesso.",
  "auth.mfaSetupTitle": "Configura la MFA di Scryer",
  "auth.mfaSetupDescription":
    "L'accesso è riuscito. Configura ora i codici monouso di Scryer, così i prossimi accessi potranno essere verificati.",
  "auth.mfaSetupStartFailed":
    "Impossibile avviare la configurazione della MFA.",
  "auth.mfaSetupCompleteFailed":
    "Impossibile completare la configurazione della MFA.",
  "auth.mfaSetupCancel": "Torna all'accesso",
  "auth.mfaRecoveryCodesDescription":
    "Conserva questi codici di recupero in un luogo sicuro. Ogni codice può essere usato una volta se non riesci ad accedere alla tua app di autenticazione.",
  "auth.continue": "Continua",
  "auth.logoutButton": "Esci",
  "nav.wanted": "Ricercati",
  "wanted.title": "Elementi ricercati",
  "wanted.refreshing": "Aggiornamento…",
  "wanted.filterTitle": "Filtro titolo",
  "wanted.filterTitlePlaceholder": "Filtra i titoli…",
  "wanted.colLatestDecision": "Ultima decisione",
  "wanted.totalCount": "{{count}} elementi",
  "wanted.colTitle": "Titolo",
  "wanted.colType": "Tipo",
  "wanted.colStatus": "Stato",
  "wanted.colConvergence": "Convergenza",
  "wanted.colLastSearch": "Ultima ricerca",
  "wanted.colIndexers": "Indexer",
  "wanted.convergence.searching": "Ricerca {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Monitoraggio RSS",
  "wanted.convergence.convergedHint":
    "Tutti gli indexer sono stati interrogati: le nuove release arrivano via RSS. Avvia una ricerca per ricontrollare.",
  "wanted.convergence.deferred": "In attesa della quota dell'indexer",
  "wanted.convergence.deferredHint":
    "Tutti gli indexer rimanenti sono in raffreddamento o senza quota; la ricerca riprende automaticamente.",
  "wanted.convergence.queuedHot": "In coda · recente",
  "wanted.convergence.queuedCold": "In coda · lungo periodo",
  "wanted.searchJobStarted": "Ricerca avviata.",
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} passaggi di ricerca completati. {{title}}",
  "wanted.searchNoEligibleWork":
    "Nessun elemento monitorato da scaricare o aggiornare.",
  "wanted.searchNoAcceptableReleases":
    "Ricerca completata; nessuna release accettabile trovata.",
  "wanted.searchSnapshotMissing":
    "La risposta della ricerca era incompleta. Controlla Attività prima di riprovare.",
  "wanted.searchInvalidSeason":
    "Impossibile identificare questa stagione. Aggiorna il titolo e riprova.",
  "wanted.searchJobComplete":
    "Ricerca completata: {{processed}} cercati, {{grabbed}} acquisiti, {{failed}} non riusciti.",
  "wanted.searchJobCancelled":
    "Ricerca annullata dopo {{processed}} elementi; {{grabbed}} acquisiti.",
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
  "wanted.decision.titleYearMismatch": "Anno diverso",
  "wanted.decision.episodicReleaseForMovie": "Episodi, non un film",
  "wanted.decision.episodeMismatch": "Episodio non corrispondente",
  "wanted.decision.categoryMismatch": "Categoria non corrispondente",
  "wanted.decision.ambiguousIdentity": "Identità ambigua",
  "wanted.decision.qualityBlocked": "Bloccato dalla qualità",
  "wanted.decision.episodeAvailabilityBlocked":
    "In attesa della data di messa in onda",
  "wanted.decision.minimumSeeders": "Troppo pochi seeder",
  "wanted.decision.packBelowMissingThreshold":
    "Pacchetto sotto la soglia dei mancanti",
  "wanted.decision.packForSingleEpisode": "Pacchetto per un singolo episodio",
  "wanted.decision.upgradeRejected": "Aggiornamento rifiutato",
  "wanted.decision.pendingDelay": "Ritardo in attesa",
  "wanted.decision.alreadyActive": "Già attivo",
  "wanted.decision.queuedItemBlocksUpgrade": "In attesa del download attuale",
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
  "wanted.scoreBreakdown": "Dettaglio del punteggio",
  "wanted.tabWanted": "Elementi ricercati",
  "wanted.tabCutoff": "Soglia non raggiunta",
  "wanted.tabWaiting": "In attesa di disponibilità",
  "waiting.title": "In attesa di disponibilità",
  "waiting.noItems": "Nessun film monitorato è in attesa di disponibilità.",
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
  "settings.notificationChannelCreateNew": "Crea nuovo canale",
  "settings.notificationChannelUpdate": "Aggiorna canale",
  "settings.notificationSubscriptionCreate": "Aggiungi sottoscrizione",
  "settings.notificationSubscriptionCreateNew": "Crea nuova sottoscrizione",
  "settings.notificationSubscriptionUpdate": "Aggiorna sottoscrizione",
  "settings.notificationChannelConfirmDiscardTitle":
    "Scartare le modifiche correnti al canale?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Le modifiche correnti al canale di notifica andranno perse.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Scartare le modifiche correnti alla sottoscrizione?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Le modifiche correnti alla sottoscrizione di notifica andranno perse.",
  "settings.notificationNoChannels": "Nessun canale di notifica configurato.",
  "settings.notificationNoSubscriptions":
    "Nessuna sottoscrizione di notifica configurata.",
  "settings.notificationEventType": "Tipo di evento",
  "settings.notificationScope": "Ambito",
  "settings.notificationScope.global": "Globale",
  "settings.notificationScope.facet": "Tipo",
  "settings.notificationScope.title": "Titolo",
  "settings.notificationScopeId": "ID dell'ambito",
  "settings.notificationScopeIdPlaceholderTitle": "Titolo identificativo",
  "settings.notificationChannel": "Canale",
  "settings.notificationTest": "Prova",
  "settings.notificationTestSuccess": "Notifica di prova inviata con successo.",
  "settings.notificationTestFailed": "Notifica di prova non riuscita.",
  "settings.notificationProviderType": "Tipo provider",
  "settings.notificationNoProviders":
    "Nessun plugin di notifica installato. Installa prima un plugin di notifica dalla pagina Plugin.",
  "settings.notificationJellyfinSubscriptionHint":
    "Importazione completata è il consueto evento che avvia la scansione di Jellyfin / Silo dopo l'importazione. Qui sono disponibili solo gli eventi Jellyfin / Silo che possono aggiornare la libreria.",
  "settings.notificationEvent.grab": "Release acquisita",
  "settings.notificationEvent.download": "Download non riuscito",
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
  "pending.status.needsReview": "Da revisionare",
  "pending.phase.needsReview": "Revisione",
  "pending.forceGrab": "Scarica ora",
  "pending.dismiss": "Ignora",
  "pending.grabbed": "Release scaricata.",
  "pending.grabRejected":
    "Acquisizione rifiutata: la release è bloccata o non disponibile.",
  "pending.dismissed": "Release ignorata.",
  "setup.welcomeTitle": "Benvenuto in Scryer",
  "setup.welcomeDescription": "Configuriamo l'essenziale per iniziare.",
  "setup.freshSetup": "Configura da zero",
  "setup.freshSetupDescription":
    "Configura percorsi media, installa provider come qBittorrent e aggiungi client e indexer passo dopo passo.",
  "setup.importSetup": "Importa da Sonarr / Radarr",
  "setup.importSetupDescription":
    "Porta la tua configurazione esistente in Scryer.",
  "setup.restoreSetup": "Ripristina da backup",
  "setup.restoreSetupDescription":
    "Carica un pacchetto di backup di Scryer e ripristina questa nuova istanza.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Percorsi media",
  "setup.stepPlugins": "Plugin",
  "setup.stepDownloadClient": "Client di download",
  "setup.stepIndexer": "Indexer",
  "setup.stepSummary": "Riepilogo",
  "setup.stepConnect": "Connetti",
  "setup.stepRestore": "Ripristino",
  "setup.restoreTitle": "Ripristina da un pacchetto di backup",
  "setup.restoreDropTargetTitle": "Trascina qui un pacchetto di backup",
  "setup.restoreDropTargetFormats":
    "Sono supportati solo i backup cifrati .enc.",
  "setup.restoreSelectFile": "Seleziona file",
  "setup.restoreClearFile": "Cancella selezione",
  "setup.restoreNoFile": "Scegli un pacchetto di backup per continuare.",
  "setup.restorePasswordRequired":
    "Inserisci la password del pacchetto prima di continuare.",
  "setup.restoreInspect": "Ispeziona pacchetto",
  "setup.restoreApply": "Ripristina ora",
  "setup.restoreChooseAnother": "Scegli un altro pacchetto",
  "setup.restoreSummaryTitle": "Contenuto del pacchetto",
  "setup.restoreConfirmDescription":
    "Questa operazione sostituisce il database della nuova configurazione, scrive i segreti dell'istanza ripristinata e riavvia Scryer nell'istanza ripristinata.",
  "setup.restoreRefusal.deadlineExceeded":
    "Il ripristino ha superato il limite di un'ora ed è stato interrotto in sicurezza. Riprova.",
  "setup.restoreRefusal.maintenanceActive":
    "Un ripristino o un recupero è già in corso. Attendi che termini.",
  "setup.restoreRefusal.interrupted":
    "Il ripristino è stato interrotto prima di terminare. Riprova.",
  "setup.restoreRefusal.attemptNotFound":
    "Questo tentativo di ripristino non esiste più. Avvia di nuovo il ripristino.",
  "setup.restoreRefusal.recoveryRequired":
    "Non è stato possibile confermare che il ripristino sia sicuro. Controlla i log del server prima di riprovare.",
  "setup.restoreRefusal.operationInvalid":
    "Le richieste di ripristino devono essere inviate da sole. Ricarica la pagina e riprova.",
  "setup.restoreRefusal.restartFailed":
    "Il ripristino è stato preparato, ma Scryer non è riuscito a riavviarsi in esso. Riprova ripristino esegue di nuovo il riavvio senza preparare il backup una seconda volta, oppure riavvia Scryer per completare.",
  "setup.restoreCreatedAt": "Creato",
  "setup.restoreSourceVersion": "Versione di origine",
  "setup.restoreSourceEngine": "Motore di origine",
  "setup.restoreMigrationKey": "Chiave di migrazione di origine",
  "setup.restoreTotalRows": "Righe totali",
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
  "setup.recommendedHeading": "Consigliati",
  "setup.recommendedHint":
    "I plugin che servono alla maggior parte delle configurazioni. Installa quelli adatti a come usi Scryer.",
  "setup.recommendedArchiveTitle": "Estrazione archivi",
  "setup.recommendedArchiveReason":
    "Installalo se usi i torrent o scarichi sottotitoli. Entrambi arrivano spesso in archivi RAR o ZIP.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Sottotitoli",
  "setup.recommendedSubtitlesReason":
    "Installalo se Scryer gestisce i tuoi sottotitoli. Enhanced Sync allinea i sottotitoli al video, OpenSubtitles copre film e TV, e Jimaku e AnimeTosho coprono gli anime.",
  "setup.recommendedAdvancedIndexersTitle": "Indexer avanzati",
  "setup.recommendedAdvancedIndexersReason":
    "Installalo se usi gli indexer più complessi di Prowlarr, quelli basati sul suo motore Cardigann.",
  "setup.recommendedMediaServerTitle": "Media server",
  "setup.recommendedMediaServerReason":
    "Aggiorna il tuo media server quando Scryer importa qualcosa. Scegli quello che usi.",
  "setup.rulePacksHeading": "Pacchetti di regole",
  "setup.rulePacksHint":
    "Regole di punteggio della community che aiutano Scryer a scegliere la release migliore. Puoi modificarle più tardi in Impostazioni → Regole.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Valuta le release secondo i consigli delle TRaSH Guides per gruppi di release, audio, HDR, dimensione e release indesiderate.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Attivalo se collezioni anime. Preferisce le release che SeaDex indica come le migliori disponibili.",
  "setup.rulePackUnavailable":
    "Non disponibile al momento. Aggiorna il registro per riprovare.",
  "setup.otherPluginsHeading": "Altri plugin",
  "setup.mediaPathsTitle": "Dove sono archiviati i tuoi media?",
  "setup.mediaPathsDescription":
    "Imposta le cartelle radice in cui Scryer organizzerà i tuoi film e le tue serie.",
  "setup.moviesPath": "Percorso film",
  "setup.seriesPath": "Percorso serie",
  "setup.animePath": "Percorso anime",
  "setup.optional": "(opzionale)",
  "setup.browse": "Sfoglia",
  "setup.addMediaFolder": "Aggiungi cartella",
  "setup.removeMediaFolder": "Rimuovi cartella",
  "setup.mediaPathsNoneChosen":
    "Nessuna cartella scelta, quindi questa libreria mantiene le cartelle che ha.",
  "setup.mediaPathNotReachable": "Non ancora raggiungibile",
  "setup.mediaPathsNotReachableWarning":
    "Alcuni percorsi multimediali non sono ancora raggiungibili. Sono stati salvati e possono essere modificati in seguito nelle Impostazioni.",
  "setup.mediaPathsStoredRootsLoaded":
    "Le cartelle salvate delle tue librerie sono state caricate e hanno sostituito l'elenco. Controlla le cartelle, poi premi di nuovo Avanti.",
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
  "setup.monitorWarmupTitle":
    "Preparazione dell'importazione dello stato di monitoraggio",
  "setup.monitorWarmupDescription":
    "Scryer sta recuperando lo stato di monitoraggio in background, così il passaggio finale di importazione sarà più rapido.",
  "setup.monitorWarmupQueued": "In attesa dei dettagli di avanzamento…",
  "setup.monitorWarmupLoadingIndexers": "Rilevamento degli indexer",
  "setup.monitorWarmupLoadingMovies": "Caricamento dei film",
  "setup.monitorWarmupLoadingSeries": "Caricamento delle serie",
  "setup.monitorWarmupLoadingEpisodes": "Caricamento degli episodi",
  "setup.monitorWarmupBuildingSnapshot": "Creazione dell'istantanea",
  "setup.monitorWarmupReady": "Pronto",
  "setup.monitorWarmupFailed":
    "La preparazione in background ha incontrato un errore. Scryer riproverà quando avvierai l'importazione.",
  "setup.monitorWarmupCanceled":
    "La preparazione in background è stata annullata. Scryer la riavvierà se necessario.",
  "setup.importFinalizeFailed":
    "Scryer non è riuscito a completare la preparazione dello stato di monitoraggio per questa importazione.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr nasconde questa chiave API. Inseriscila manualmente per continuare l'importazione:",
  "setup.stepLibraries": "Librerie",
  "setup.stepQuality": "Qualità",
  "setup.stepSources": "Sorgenti",
  "setup.continue": "Continua",
  "setup.finishImport": "Completa importazione",
  "setup.connectMultiTitle": "Connetti a Sonarr, Radarr e Prowlarr",
  "setup.connectMultiDescription":
    "Aggiungi URL e chiave API di ogni istanza da cui Scryer deve importare. Puoi collegarne più di una per tipo: almeno una è obbligatoria.",
  "setup.librariesTitle": "Librerie e associazione",
  "setup.librariesDescription":
    "Crea una libreria per ogni modo in cui vuoi ordinare i contenuti, poi associa ogni radice di origine a una di esse.",
  "setup.qualityPersonaTitle": "Qualità e persona",
  "setup.qualityPersonaDescription":
    "Scegli il profilo qualità e la persona di regolazione per ogni libreria associata.",
  "setup.sourcesTitle": "Client e indexer",
  "setup.sourcesDescription":
    "Scegli quali client di download e indexer importare.",
  "setup.importReadyTitle": "Pronto per l'importazione",
  "setup.importReadyDescription":
    "Controlla tutto prima che Scryer lo importi.",
  "setup.addInstance": "Aggiungi {{product}}",
  "setup.instanceName": "Nome dell'istanza",
  "setup.unnamedInstance": "Istanza senza nome",
  "setup.removeInstance": "Rimuovi istanza",
  "setup.testing": "Test in corso…",
  "setup.couldntConnect": "Impossibile connettersi",
  "setup.enterUrlAndKey": "Inserisci URL e chiave API per verificare",
  "setup.apiKeyHelpHint": "Impostazioni → Generali",
  "setup.secretDraftOtherUserWarning":
    "Un altro utente ha una bozza di importazione salvata. Inserendo qui le tue chiavi sostituirai le sue credenziali salvate.",
  "setup.sourceRoots": "Radici di origine",
  "setup.addSourceRoot": "Aggiungi radice di origine",
  "setup.chooseFolder": "Scegli cartella…",
  "setup.unmappedCountOne": "1 non associata",
  "setup.unmappedCountMany": "{{count}} non associate",
  "setup.allRootsMapped":
    "Tutte le radici di origine sono associate: trascinane una qui per rimuovere l'assegnazione",
  "setup.dragRootIntoLibrary": "Trascina ogni radice in una libreria",
  "setup.dropRootsHere": "Rilascia qui le radici",
  "setup.removeSourceRoot": "Rimuovi radice di origine",
  "setup.manualRootPathAria": "Percorso manuale della radice di origine",
  "setup.renameLibraryAria": "Rinomina {{name}}",
  "setup.previewLoading":
    "Caricamento delle radici di origine dalle tue istanze…",
  "setup.previewError": "Impossibile caricare le radici di origine.",
  "setup.retry": "Riprova",
  "setup.noCompatibleLibrary": "Ancora nessuna libreria compatibile.",
  "setup.createFacetLibrary": "Crea una libreria {{facet}}",
  "setup.addLibrary": "Aggiungi libreria",
  "setup.newLibraryFor": "Nuova libreria per…",
  "setup.cancel": "Annulla",
  "setup.renameLibrary": "Rinomina",
  "setup.renameInstance": "Rinomina",
  "setup.deleteLibrary": "Elimina libreria",
  "setup.remap": "Rimappa",
  "setup.assignToLibrary": "Assegna alla libreria",
  "setup.moveToAnotherLibrary": "Sposta in un'altra libreria",
  "setup.assignSheetTitle": "Assegna alla libreria",
  "setup.moveToUnassigned": "Sposta tra le non assegnate",
  "setup.noPathSet": "(nessun percorso impostato)",
  "setup.remapTitle": "Rimappa percorso",
  "setup.remapExplain":
    "Scryer conserva il percorso riportato da {{instance}} come provenienza, così può riapplicare correttamente lo stato di monitoraggio. Se quei file si trovano in un percorso diverso sull'host di Scryer, impostalo qui sotto.",
  "setup.remapAsReported": "Come riportato dall'origine",
  "setup.remapScryerHostPath": "Percorso sull'host di Scryer",
  "setup.remapResetToSource": "Ripristina l'origine",
  "setup.remapSave": "Salva rimappatura",
  "setup.mappedPathValidationChecking":
    "Verifica che Scryer possa accedere a ogni percorso di origine associato…",
  "setup.invalidMappedPathTitle":
    "Scryer non può accedere a questo percorso di origine associato",
  "setup.invalidMappedPathsTitle":
    "Scryer non può accedere a {{count}} percorsi di origine associati",
  "setup.invalidMappedPathsHelp":
    "Queste radici sono assegnate, ma i loro percorsi non sono visibili a Scryer. Rimappa ciascuna sulla cartella equivalente dell'host di Scryer prima di continuare.",
  "setup.remapInvalidRootAria": "Rimappa {{name}} da {{path}}",
  "setup.library": "Libreria",
  "setup.qualityProfile": "Profilo qualità",
  "setup.persona": "Persona",
  "setup.qualityNoLibraries":
    "Associa almeno una radice di origine a una libreria per impostarne la qualità.",
  "setup.persona.balanced.name": "Bilanciato",
  "setup.persona.balanced.desc": "Qualità solida con dimensioni ragionevoli",
  "setup.persona.audiophile.name": "Audiofilo",
  "setup.persona.audiophile.desc": "Massima fedeltà, file più grandi",
  "setup.persona.efficient.name": "Efficiente",
  "setup.persona.efficient.desc":
    "Codifiche più piccole, risparmio di spazio su disco",
  "setup.persona.compatible.name": "Compatibile",
  "setup.persona.compatible.desc":
    "Adatto alla riproduzione diretta, ampio supporto",
  "setup.downloadClients": "Client di download",
  "setup.indexers": "Indexer",
  "setup.merged": "UNITI",
  "setup.from": "DA",
  "setup.passwordRequired": "La password è obbligatoria.",
  "setup.indexerApiKeyHelpLink": "Trova la chiave API del tuo indexer",
  "setup.provenanceSource": "Origine",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Caricamento di client e indexer…",
  "setup.duplicatesMerged": "Duplicati uniti tra le istanze",
  "setup.summaryLibraries": "Librerie",
  "setup.summaryLibrariesDetail": "Tra Film, Serie e Anime",
  "setup.summaryInstancesConnected": "Istanze connesse",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Radici di origine associate",
  "setup.summaryRootsMappedDetail": "Instradate a una libreria Scryer",
  "setup.summaryPathsRemapped": "Percorsi rimappati",
  "setup.summaryPathsRemappedDetail":
    "Provenienza conservata per lo stato di monitoraggio",
  "setup.summaryClientsMerged": "Uniti tra le istanze",
  "setup.summaryIndexersEnabled": "Supportati e attivati",
  "settings.runSetupWizard": "Avvia configurazione guidata",
  "history.title": "Cronologia",
  "history.empty": "Nessun evento nella cronologia",
  "history.loadError": "Impossibile caricare la cronologia.",
  "history.retry": "Riprova",
  "history.event": "Evento",
  "history.initial": "Iniziale",
  "history.upgrade": "Aggiornamento",
  "history.prospectiveEpisodes": "Episodi previsti",
  "history.titleColumn": "Titolo",
  "history.date": "Data",
  "history.actor": "Autore",
  "history.allEvents": "Tutti gli eventi",
  "history.eventTypes": "Tipi di evento",
  "history.eventTypesSelected": "{{count}} tipi di evento",
  "history.grabbed": "Acquisito",
  "history.downloadFailed": "Download non riuscito",
  "history.blocklisted": "Bloccato",
  "history.scanned": "Scansionato",
  "history.imported": "Importato",
  "history.importFailed": "Importazione fallita",
  "history.importSkipped": "Importazione saltata",
  "history.importRejectedByRule": "Rifiutata da regola",
  "history.downloadCompleted": "Scaricato",
  "history.fileUpgraded": "Aggiornato",
  "history.fileRecycled": "Spostato nel cestino",
  "history.fileDeleted": "Eliminato",
  "history.fileRestored": "Ripristinato",
  "history.fileRenamed": "Rinominato",
  "history.titleMoved": "Spostato",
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
  "history.placement": "Collocazione",
  "history.placementHardLink": "Collegato con hardlink",
  "history.placementCopy": "Copiato",
  "history.placementSymlink": "Collegato con collegamento simbolico",
  "history.placementRenamed": "Spostato in posizione",
  "history.placementAlreadyPresent": "Già nella libreria",
  "history.linkFallbackFailed": "Copiato perché l'hardlink non è riuscito",
  "history.linkFallbackNotPossible":
    "Copiato perché qui non è possibile creare un hardlink",
  "history.linkFallbackUnverifiable":
    "Copiato perché non è stato possibile verificare l'hardlink",
  "history.linkFallbackError": "errore {{code}}",
  "indexerErrors.title": "Cronologia degli errori degli indexer",
  "indexerErrors.scopedTitle": "{{indexer}}: cronologia degli errori",
  "indexerErrors.history": "Cronologia degli errori",
  "indexerErrors.refresh": "Aggiorna",
  "indexerErrors.retry": "Riprova",
  "indexerErrors.loading": "Caricamento degli errori degli indexer…",
  "indexerErrors.loadingResponse": "Caricamento della risposta acquisita…",
  "indexerErrors.loadMore": "Carica altri",
  "indexerErrors.noMore": "Nessun'altra risposta acquisita",
  "indexerErrors.loadError":
    "Impossibile caricare la cronologia degli errori degli indexer.",
  "indexerErrors.detailLoadError":
    "Impossibile caricare la risposta acquisita.",
  "indexerErrors.detailMissing":
    "Questa risposta acquisita non è più disponibile.",
  "indexerErrors.empty":
    "Nessun errore degli indexer registrato negli ultimi 30 giorni.",
  "indexerErrors.retentionNotice":
    "Gli errori degli indexer vengono conservati per 30 giorni. Le risposte HTTP includono intestazioni e corpo acquisiti; gli errori di trasporto conservano solo i dati diagnostici.",
  "indexerErrors.occurred": "Avvenuto",
  "indexerErrors.indexer": "Indexer",
  "indexerErrors.operation": "Operazione",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Classificazione",
  "indexerErrors.message": "Messaggio",
  "indexerErrors.contentType": "Tipo di contenuto",
  "indexerErrors.providerCode": "Codice del provider {{code}}",
  "indexerErrors.expand": "Espandi la risposta acquisita",
  "indexerErrors.collapse": "Comprimi la risposta acquisita",
  "indexerErrors.response": "Risposta HTTP acquisita",
  "indexerErrors.noHttpResponse":
    "Non è stata ricevuta alcuna risposta HTTP; per questo errore di trasporto sono disponibili solo i dettagli diagnostici.",
  "indexerErrors.headers": "Intestazioni della risposta",
  "indexerErrors.noHeaders":
    "Non è stata acquisita alcuna intestazione della risposta.",
  "indexerErrors.body": "Corpo della risposta",
  "indexerErrors.formatted": "Formattato",
  "indexerErrors.raw": "Grezzo",
  "indexerErrors.redacted": "[oscurato prima dell'archiviazione]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Anteprima limitata al primo MiB di {{size}}. Scarica il corpo completo per esaminare tutti i byte acquisiti.",
  "indexerErrors.emptyBody": "Il corpo della risposta è vuoto.",
  "indexerErrors.binaryBody":
    "Questa risposta di {{size}} non è UTF-8 valido. Scaricala per esaminare i byte acquisiti.",
  "indexerErrors.downloadFullBody": "Scarica il corpo completo",
  "settings.autoBackupsTitle": "Backup automatici",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "I backup automatici sono stati disattivati",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "I backup automatici ora richiedono una chiave di backup salvata. Apri Backup per impostare una chiave e riattivarli.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Apri Backup",
  "settings.autoBackupsTime": "Ora del backup giornaliero",
  "settings.autoBackupsHour": "Ora",
  "settings.autoBackupsMinute": "Minuto",
  "settings.autoBackupsNextRun": "Prossimo backup automatico",
  "settings.autoBackupsNextRunNeedsKey":
    "Disattivato (salva prima la password)",
  "settings.autoBackupsKeyLabel": "Chiave del backup automatico",
  "settings.autoBackupsKeyHelpLabel":
    "Informazioni sulla chiave del backup automatico",
  "settings.autoBackupsSetKey": "Imposta la chiave del backup automatico",
  "settings.autoBackupsKeyAlreadySetHint": "(chiave di backup già impostata)",
  "settings.autoBackupsKeyCleared": "Chiave di backup cancellata.",
  "settings.autoBackupsClearKeyTitle": "Cancellare la chiave di backup?",
  "settings.autoBackupsClearKeyConfirm":
    "La chiave del backup automatico salvata verrà rimossa. I backup esistenti creati con essa ne avranno ancora bisogno per il ripristino.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "La chiave del backup automatico salvata verrà rimossa e i backup automatici verranno disattivati finché non verrà salvata una nuova chiave. I backup esistenti creati con essa ne avranno ancora bisogno per il ripristino.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Chiave di backup cancellata. I backup automatici restano disattivati finché non viene salvata una nuova chiave.",
  "settings.autoBackupsKeyHelp":
    "Lascia il campo vuoto per mantenere la chiave salvata. Inserisci un nuovo valore di almeno {{count}} caratteri diversi da spazi per sostituirla.",
  "settings.autoBackupsKeyRequired":
    "I backup automatici richiedono una chiave di backup salvata di almeno {{count}} caratteri diversi da spazi.",
  "settings.autoBackupsKeyTooShort":
    "Le chiavi del backup automatico devono contenere almeno {{count}} caratteri diversi da spazi.",
  "settings.autoBackupsShowKey": "Mostra la chiave del backup automatico",
  "settings.autoBackupsHideKey": "Nascondi la chiave del backup automatico",
  "settings.autoBackupsSaved": "Impostazioni dei backup automatici salvate.",
  "settings.backupLocationTitle": "Posizione dei backup",
  "settings.backupLocationCustomPath": "Cartella dei backup",
  "settings.backupLocationBrowse": "Sfoglia",
  "settings.backupLocationEffectivePath": "I backup vengono salvati in",
  "settings.backupLocationReset": "Usa il predefinito",
  "settings.backupLocationResetTitle":
    "Usare la cartella di backup predefinita?",
  "settings.backupLocationResetConfirm":
    "I nuovi backup verranno salvati in {{path}}. I backup esistenti restano dove sono e sono nascosti finché non torni indietro.",
  "settings.backupLocationPickerTitle": "Seleziona la cartella dei backup",
  "settings.backupLocationSaved": "Posizione dei backup salvata.",
  "settings.backupsEmpty": "Nessun backup ancora creato.",
  "settings.backupsCreate": "Crea backup",
  "settings.backupsCreateTitle": "Crea pacchetto di backup",
  "settings.backupsCreateDescription":
    "Proteggi questo backup con una password. La stessa password sarà richiesta durante il ripristino.",
  "settings.backupsConfirmPassword": "Conferma password",
  "settings.backupsPasswordMismatch": "Le password non corrispondono",
  "settings.backupsQueued": "Creazione del backup avviata in background.",
  "settings.backupsDeletedCount": "{{count}} backup eliminati.",
  "settings.backupsDeleteFailedCount":
    "Impossibile eliminare {{count}} backup.",
  "settings.backupsCreating": "Creazione",
  "settings.backupsReady": "Pronto",
  "settings.backupsInvalid": "Non valido",
  "settings.backupsFailed": "Non riuscito",
  "settings.backupsEncrypted": "Cifrato",
  "settings.backupsPlaintext": "In chiaro",
  "settings.backupsManual": "Manuale",
  "settings.backupsAutomatic": "Automatico",
  "settings.backupsDownload": "Scarica",
  "settings.backupsDelete": "Elimina",
  "settings.backupsDeleteConfirm":
    "Eliminare questo pacchetto di backup dal server? Le eventuali copie scaricate non verranno toccate.",
  "settings.backupsDeleteSelected": "Elimina selezionati",
  "settings.backupsDeleteSelectedConfirm":
    "Eliminare {{count}} pacchetti di backup selezionati dal server? Le eventuali copie scaricate non verranno toccate.",
  "settings.backupsSelect": "Seleziona {{name}}",
  "settings.backupsSelectAll": "Seleziona tutti i backup",
  "settings.unsavedBackupChangesTitle": "Impostazioni di backup non salvate",
  "settings.unsavedBackupChangesConfirm":
    "Hai modifiche non salvate alle impostazioni di backup. Uscire senza salvare?",
  "settings.recycleBin": "Cestino",
  "settings.recycleBinEnabled": "Abilita cestino",
  "settings.recycleBinEnabledHelp":
    "I file multimediali eliminati e sostituiti vengono spostati nel cestino prima della rimozione definitiva.",
  "settings.recycleBinEnabledReadonly":
    "Lo stato del cestino è controllato dagli utenti che possono gestire la configurazione.",
  "settings.recycleBinPath": "Cartella del cestino",
  "settings.recycleBinPathPlaceholder":
    ".scryer-recycle in ogni radice della libreria",
  "settings.recycleBinPathHelp":
    "Lascia vuoto per usare una cartella .scryer-recycle all'interno di ogni radice della libreria. Una cartella personalizzata deve essere un percorso assoluto esterno a ogni radice della libreria.",
  "settings.recycleBinPathFilesystemWarning":
    "Tieni la cartella sullo stesso filesystem dei tuoi media. Su un filesystem diverso, lo spostamento nel cestino copia ogni file e poi elimina l'originale, operazione più lenta che interrompe gli hardlink condivisi con il client di download.",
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
  "settings.recycleBinRecycled": "Spostato nel cestino",
  "settings.recycleBinScheduledDeletion": "Eliminazione pianificata",
  "settings.recycleBinFilterPlaceholder":
    "Filtra per nome del file o del titolo",
  "settings.recycleBinFilterAria":
    "Filtra i file del cestino per nome del file o del titolo",
  "settings.recycleBinSelectedCount": "{{count}} selezionati",
  "settings.recycleBinRestoreSelected": "Ripristina selezionati",
  "settings.recycleBinDeleteSelected": "Elimina selezionati",
  "settings.recycleBinClearSelection": "Cancella selezione",
  "settings.recycleBinNoFilterMatches":
    "Nessun file del cestino corrisponde a questo filtro.",
  "settings.recycleBinSelectAllFiltered":
    "Seleziona tutti i file del cestino filtrati",
  "settings.recycleBinSelectTitle": "Seleziona {{title}}",
  "settings.recycleBinSelectFile": "Seleziona {{name}}",
  "settings.recycleBinUnassociatedFiles": "File non associati",
  "settings.recycleBinHistory": "Cronologia del titolo correlata",
  "settings.recycleBinHistoryFor":
    "Mostra la cronologia correlata per {{name}}",
  "settings.recycleBinHistoryEmpty":
    "Nessuna cronologia collegata disponibile in questa istanza. Il titolo o gli eventi potrebbero mancare, oppure la voce potrebbe essere precedente ai collegamenti conservati tra file e acquisizioni.",
  "settings.recycleBinHistoryTruncated":
    "Questo riepilogo mostra fino a 50 eventi correlati tra gli ultimi 5.000 eventi di acquisizione e dei file del titolo. La cronologia correlata più vecchia potrebbe non essere inclusa.",
  "settings.recycleBinFileCountOne": "{{count}} file",
  "settings.recycleBinFileCountOther": "{{count}} file",
  "settings.recycleBinBatchLimit":
    "Seleziona al massimo {{count}} file del cestino alla volta.",
  "settings.recycleBinRestoreQueuedOne":
    "Ripristino accodato per {{count}} file del cestino.",
  "settings.recycleBinRestoreQueuedOther":
    "Ripristino accodato per {{count}} file del cestino.",
  "settings.recycleBinDeleteQueuedOne":
    "Eliminazione accodata per {{count}} file del cestino.",
  "settings.recycleBinDeleteQueuedOther":
    "Eliminazione accodata per {{count}} file del cestino.",
  "settings.recycleBinRestoreSelectedTitle": "Ripristina i file del cestino",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} destinazione è occupata. Scegli se mantenere entrambi i file o spostare il file attuale nel cestino prima del ripristino.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} destinazioni sono occupate. Scegli se mantenere entrambi i file o spostare il file attuale nel cestino prima del ripristino.",
  "settings.recycleBinRestoreDescriptionOne":
    "Ripristina {{count}} file selezionato nel suo percorso originale.",
  "settings.recycleBinRestoreDescriptionOther":
    "Ripristina {{count}} file selezionati nei loro percorsi originali.",
  "settings.recycleBinRestoreBadFileOne":
    "1 elemento è un file contrassegnato come difettoso per il suo titolo.",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} elementi sono file contrassegnati come difettosi per i loro titoli.",
  "settings.recycleBinRestoreClearBadFiles":
    "Ripristinali comunque e rimuovi il contrassegno. Serve il permesso di gestire quei titoli.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Elimina definitivamente {{count}} file del cestino selezionato. L'operazione non può essere annullata.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Elimina definitivamente {{count}} file del cestino selezionati. L'operazione non può essere annullata.",
  "settings.recycleBinKeepBothAndRestore": "Mantieni entrambi e ripristina",
  "settings.recycleBinReplaceExistingAndRestore":
    "Sostituisci l'esistente e ripristina",
  "settings.recycleBinKeepBoth": "Mantieni entrambi",
  "settings.recycleBinKeepBothDescription":
    "Ripristina i file in conflitto con il suffisso -restored.",
  "settings.recycleBinReplaceExisting": "Sostituisci l'esistente",
  "settings.recycleBinReplaceExistingDescription":
    "Sposta ogni file attuale nel cestino, poi ripristina al suo posto il file selezionato.",
  "status.recycleBinSettingsSaved": "Impostazioni del cestino salvate.",
  "settings.recycleBinPathExistingItems":
    "Cambiando la cartella, gli elementi già riciclati vengono spostati nella nuova cartella. Un elemento che non può essere spostato resta nella cartella precedente ed è elencato qui dopo il salvataggio.",
  "settings.recycleBinRetentionDays":
    "Conserva i file nel cestino per (giorni)",
  "settings.recycleBinRetentionDaysHelp":
    "I file nel cestino vengono eliminati definitivamente dopo questo numero di giorni.",
  "settings.recycleBinRetentionDaysInvalid":
    "Inserisci un numero intero di giorni da {{min}} a {{max}}.",
  "settings.recycleBinEffectivePaths":
    "I file eliminati attualmente finiscono in:",
  "settings.recycleBinNoEffectivePaths":
    "Nessuna radice della libreria ancora configurata.",
  "settings.recycleBinValidationError":
    "La pulizia automatica è in pausa finché questo non viene risolto: {{error}}",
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
  "settings.lifecycleActionSequence": "Sequenza di azioni",
  "settings.lifecycleSequenceObserveOnly": "Solo simulazione",
  "settings.lifecycleSequenceHistoryWaiting":
    "in attesa di un passaggio precedente",
  "settings.lifecycleSequenceHistorySearchRequested": "ricerca richiesta",
  "settings.lifecycleSequenceHistorySearchAccepted": "accettata",
  "settings.lifecycleSequenceHistoryJob": "job {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Rimuovi dal monitoraggio",
  "settings.lifecycleSequenceStepDeleteFiles": "Elimina i file",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Cambia profilo qualità",
  "settings.lifecycleSequenceStepSearch": "Cerca",
  "settings.lifecycleSequenceStepAddTags": "Aggiungi tag",
  "settings.lifecycleSequenceStepRemoveTags": "Rimuovi tag",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles": "Elimina titolo e file",
  "settings.lifecycleRuleView": "Visualizza",
  "settings.lifecycleRuleViewTitle": "Visualizza regola integrata",
  "settings.lifecycleRuleSystemOwnedNote":
    "Questa regola è fornita con Scryer e non può essere modificata. Cambia il suo stato dall'elenco delle regole.",
  "settings.lifecycleSwitchEnabled": "Ciclo di vita",
  "settings.lifecycleSwitchEnabledHelp":
    "Valuta le regole e mostra i loro candidati su questa istanza.",
  "settings.lifecycleSwitchActionsPaused": "Metti in pausa tutte le azioni",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Durante la pausa, le regole attive continuano a registrare candidati ma nulla viene rimosso dal monitoraggio, modificato o eliminato.",
  "settings.lifecycleSwitchesLocked":
    "La lettura degli interruttori del ciclo di vita richiede il permesso sulle impostazioni di sistema. Chiedi a un amministratore se le regole del ciclo di vita sono attive e se le azioni sono in pausa.",
  "settings.lifecycleSwitchesUpdated":
    "Impostazioni del ciclo di vita aggiornate.",
  "settings.lifecycleUnpauseConfirmTitle":
    "Riprendere le azioni del ciclo di vita?",
  "settings.lifecycleUnpauseConfirmBody":
    "Le regole attive agiranno sui loro candidati allo scadere di ogni periodo di tolleranza, comprese le regole che eliminano file.",
  "settings.lifecycleUnpauseConfirmAction": "Riprendi le azioni",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Le regole del ciclo di vita non sono attive su questa istanza, quindi non viene mostrato alcun candidato.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Tutte le regole sono disattivate, quindi nulla viene valutato. Imposta prima una regola su Simulazione.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} elimina file. Una volta attivata, agisce sui candidati qui sotto allo scadere di ogni periodo di tolleranza, a meno che le azioni non siano in pausa.",
  "settings.lifecycleArmDestructiveTitle":
    "Attivare una regola che elimina file?",
  "settings.lifecycleRuleGraceDays": "Giorni di tolleranza",
  "settings.lifecycleRuleGraceDaysHelp":
    "Giorni dalla prima corrispondenza della regola prima che l'azione venga eseguita (nessuna azione viene ancora eseguita).",
  "settings.lifecycleRuleScheduleHelp":
    "Ogni regola segue la propria pianificazione. Un'esecuzione valuta la regola, poi applica i candidati il cui periodo di tolleranza è terminato. Cambiare la pianificazione mantiene lo stato della regola. Gli orari giornalieri, settimanali e cron usano l'ora locale del server.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Questa regola non viene mai eseguita da sola. Avviala da Esecuzioni e cronologia.",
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
  "settings.lifecycleRuleState": "Stato",
  "settings.lifecycleRuleStateHelp":
    "Le regole disattivate non vengono mai valutate. La simulazione registra i candidati senza agire su di essi. Le regole attive agiscono sui candidati allo scadere di ogni periodo di tolleranza.",
  "settings.lifecycleRuleStateUpdated": "{{name}} aggiornata.",
  "settings.lifecycleRuleStateDisabled": "Disattivata",
  "settings.lifecycleRuleStateDisabledHelp": "Mai valutata.",
  "settings.lifecycleRuleStateDryRun": "Simulazione",
  "settings.lifecycleRuleStateDryRunHelp":
    "Registra i candidati; non esegue alcuna azione.",
  "settings.lifecycleRuleStateEnabled": "Attiva",
  "settings.lifecycleRuleStateEnabledHelp":
    "Agisce sui candidati allo scadere del loro periodo di tolleranza.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Modificata dopo l'attivazione. Esamina i candidati e attivala di nuovo.",
  "settings.lifecycleRuleSystemOwned": "Integrata",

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
  "settings.lifecycleArmDestructiveConfirm": "Attiva",
  "settings.lifecycleCandidatesTitle": "In uscita a breve",
  "settings.lifecycleCandidatesSubtitle":
    "Titoli corrispondenti a una regola, dal più imminente. Su nessuno di questi è stata ancora eseguita alcuna azione.",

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
  "settings.lifecycleRunActionsNeedsRule":
    "Scegli una regola qui sopra per agire subito.",
  "settings.lifecycleRunActionsHeldHelp":
    "Agire subito valuta prima la regola, come fa ogni esecuzione pianificata, quindi riesamina i titoli in attesa. Un titolo aggiunto dalla valutazione che è già in scadenza, per esempio con una regola senza periodo di tolleranza, viene trattato nella stessa esecuzione, eliminazioni comprese.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Scegli la regola su cui agire. Le regole agiscono solo per sé stesse, quindi agire subito richiede una regola.",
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
  "settings.refLifecycleTitle": "Riferimento dell'input del ciclo di vita",
  "settings.refLifecycleIntro":
    "Ogni regola del ciclo di vita riceve un oggetto input per soggetto: input.subject identifica ciò che viene valutato, input.library indica dove si trova, input.facts contiene l'istantanea dei dati e l'involucro della valutazione si trova sull'input stesso. Un dato è un valore semplice e la chiave manca del tutto quando non c'è nulla da riportare: quindi scrivi input.facts.monitored, non un controllo di stato. Se una regola legge un dato che Scryer non è riuscito a osservare per quel soggetto, Scryer mette in attesa il soggetto al posto tuo; non devi mai scrivere tu quel controllo.",
  "settings.refLifecycleOutputTitle": "Output della regola",
  "settings.refLifecycleOutputIntro":
    "Una regola indica cosa fare definendo actions, più gli opzionali unknown e reasons. Un soggetto corrisponde quando almeno un'azione vale per esso. Una decisione che non ha esattamente questa forma viene rifiutata anziché convertita.",
  "settings.refLifecycleOutputUnknown":
    "unknown — booleano. Impostalo quando la regola stessa non vede abbastanza per decidere; unknown prevale sempre su una corrispondenza. I dati che Scryer non è riuscito a osservare sono già gestiti per te, quindi serve solo per le tue valutazioni.",
  "settings.refLifecycleOutputReasons":
    "reasons — una lista o un insieme di al massimo 32 brevi codici macchina, ciascuno di al massimo 120 caratteri, che spiegano la decisione. Vengono salvati sul candidato e mostrati nell'anteprima.",
  "settings.refLifecycleOutputNoPackage":
    "Non scrivere una riga package o import. Scryer le aggiunge entrambe quando salva la regola e le rimuove per l'editor.",
  "settings.refLifecycleSectionInput": "— L'involucro della valutazione",
  "settings.refLifecycleInputSchemaVersion":
    "Versione del documento di input del ciclo di vita per cui è scritta questa regola",
  "settings.refLifecycleInputEvaluationTime":
    "Istante RFC3339 registrato una volta per esecuzione, così ogni soggetto si confronta con lo stesso orologio. Usalo per i calcoli sulle date: time.now_ns() esiste, ma farebbe decidere diversamente lo stesso soggetto in un nuovo tentativo.",
  "settings.refLifecycleSectionSubject":
    "— Il titolo, la stagione o l'episodio in valutazione",
  "settings.lifecycleFileSummary": "{{count}} file · {{size}}",
  "settings.lifecycleTestTitle": "Scegli un titolo da testare",
  "settings.lifecyclePreviewExcluded": "Escluso dalle azioni",
  "settings.lifecyclePreviewEstimatedDue": "Se corrispondesse ora: {{time}}",
  "settings.lifecyclePreviewDue": "Scadenza della tolleranza: {{time}}",
  "settings.lifecyclePreviewSubject": "Soggetto di test",
  "settings.lifecyclePreviewSample": "Campione della libreria",
  "settings.lifecycleRuleTemplate": "Modello",
  "settings.lifecycleRuleTemplatePlaceholder": "Parti da un modello",
  "settings.lifecycleFileDeleted": "Eliminato",
  "settings.lifecycleFilePending": "In sospeso",
  "settings.lifecycleFileColPath": "File",
  "settings.lifecycleFileResults": "Risultati dei file",
  "settings.lifecycleFileProgress":
    "{{completed}} eliminati · {{remaining}} rimanenti",
  "settings.refLifecycleSubjectId":
    "ID Scryer del titolo, della collezione o dell'episodio per l'ambito selezionato",
  "settings.refLifecycleCollectionId":
    "ID della collezione di stagione di appartenenza per i soggetti stagione ed episodio, se noto",
  "settings.refLifecycleSubjectKind":
    "Granularità in valutazione: title, season o episode",
  "settings.refLifecycleSubjectTitleId":
    "Identificatore Scryer del titolo a cui appartiene il soggetto",
  "settings.refLifecycleSubjectSeasonNumber":
    "Numero di stagione per i soggetti stagione ed episodio, se noto",
  "settings.refLifecycleSubjectEpisodeId":
    "Identificatore dell'episodio; presente solo per i soggetti episodio",
  "settings.refLifecycleSubjectFacet":
    "Tipo di media del titolo (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Etichetta visualizzata del titolo, della stagione o dell'episodio",
  "settings.refLifecycleSubjectYear": "Anno di uscita del titolo, se noto",
  "settings.refLifecycleSectionLibrary":
    "— La libreria in cui si trova il soggetto",
  "settings.refLifecycleLibraryId":
    "Identificatore della libreria che contiene il soggetto",
  "settings.refLifecycleLibraryName": "Nome visualizzato di quella libreria",
  "settings.refLifecycleSectionQualityProfile":
    "— Il profilo di qualità a cui si riferisce questa valutazione",
  "settings.refLifecycleQualityProfileId": "ID del profilo di qualità, se noto",
  "settings.refLifecycleQualityProfileName":
    "Nome del profilo di qualità, se noto",
  "settings.refLifecycleQualityProfileMain":
    "Se è il profilo di qualità principale del titolo",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" decide le azioni sull\'intero titolo su tutti i file; "quality_profile" decide le azioni su file, ricerca, profilo di qualità e sottotitoli solo per i file di questo profilo',
  "settings.refLifecycleSectionSeason": "Stagione (solo head di stagione)",
  "settings.refLifecycleSeasonId": "ID della stagione in fase di decisione.",
  "settings.refLifecycleSeasonFacts":
    "I dati propri della stagione, letti dagli head di stagione come delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Involucri di osservazione per i dati della stagione.",
  "settings.refLifecycleSectionEpisode": "Episodio (solo head di episodio)",
  "settings.refLifecycleEpisodeId": "ID dell'episodio in fase di decisione.",
  "settings.refLifecycleEpisodeNumber":
    "Numero dell'episodio all'interno della stagione, se noto.",
  "settings.refLifecycleEpisodeFacts":
    "I dati propri dell'episodio, letti dagli head di episodio come delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Involucri di osservazione per i dati dell'episodio.",
  "settings.refLifecycleFactsStorageRoots":
    "Una voce per ogni radice configurata su cui si trovano i file del soggetto, con lo spazio libero di quella radice. Sconosciuto quando una di quelle radici non può essere letta.",
  "settings.refLifecycleSectionStorageRoots": "Radice di archiviazione",
  "settings.refLifecycleStorageRootId": "ID della radice configurata.",
  "settings.refLifecycleStorageRootPath": "Percorso della radice configurata.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Byte liberi sul volume della radice.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Byte totali sul volume della radice.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Spazio libero sul volume della radice, come percentuale del totale.",
  "settings.refLifecycleFactsStorageRootsValue":
    "Le radici su cui si trovano i file del soggetto, se note.",
  "settings.refLifecycleSectionFacts":
    "— L'istantanea dei dati; ogni dato è un valore semplice e la chiave manca quando il dato è assente o non è stato possibile osservarlo",
  "settings.refLifecycleFactsMonitored": "Se il soggetto è monitorato",
  "settings.refLifecycleFactsTags":
    "Tag definiti dall'utente ereditati dal titolo di appartenenza, in minuscolo, dal registro dei tag che un amministratore gestisce nelle Impostazioni; le voci riservate scryer: delle impostazioni sono escluse",
  "settings.refLifecycleFactsQualityProfileId":
    "Profilo qualità ereditato dal titolo di appartenenza",
  "settings.refLifecycleFactsAddedAt":
    "Quando il soggetto è stato aggiunto alla libreria",
  "settings.refLifecycleFactsAddedByUserId":
    "Quale utente ha aggiunto il soggetto; assente quando lo ha creato una scansione o Scopri",
  "settings.refLifecycleFactsAddedByUsername":
    "Nome dell'utente che ha aggiunto il soggetto",
  "settings.refLifecycleFactsRequested":
    "Se il soggetto è stato creato da una richiesta di media",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Utenti che hanno richiesto il soggetto: chi l'ha inviata più eventuali altri richiedenti",
  "settings.refLifecycleFactsRequestedByUsernames": "Nomi di quei richiedenti",
  "settings.refLifecycleFactsRequestedAt":
    "Quando il titolo è stato richiesto per la prima volta",
  "settings.refLifecycleFactsFirstImportedAt":
    "Quando un file è stato importato per la prima volta per il soggetto",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Quando il soggetto ha ricevuto l'ultimo aggiornamento. Non ancora raccolto, quindi è sempre sconosciuto.",
  "settings.refLifecycleFactsHasFile":
    "Se il soggetto ha almeno un file su disco",
  "settings.refLifecycleFactsFileCount": "Quanti file ha il soggetto su disco",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Dimensione complessiva su disco dei file del soggetto",
  "settings.refLifecycleFactsFiles":
    "I file del soggetto, con i dettagli multimediali per file",
  "settings.refLifecycleFactsEpisodeCount": "Quanti episodi copre il soggetto",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Quanti di quegli episodi hanno un file",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Quanti di quegli episodi sono monitorati",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Quanti di quegli episodi non sono monitorati perché la regola su filler o riepiloghi li salta",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Posizione dell'episodio per data di messa in onda all'interno della serie",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Posizione della stagione in base all'episodio scaricato idoneo più recente",
  "settings.refLifecycleFactsActiveDownloads":
    "Se il soggetto ha un download in corso. Non ancora raccolto, quindi è sempre sconosciuto.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Utenti che hanno guardato il soggetto. Per una stagione o un'intera serie, solo gli utenti che hanno guardato ogni episodio andato in onda, compresi gli episodi con file mancanti. Gli episodi futuri sono esclusi; date di messa in onda non risolte o segnali incompleti sono sconosciuti. Una stagione o una serie senza episodi andati in onda non è mai completata.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Quando il soggetto è stato riprodotto l'ultima volta da qualcuno",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Nomi degli utenti che hanno guardato il soggetto",
  "settings.refLifecycleFactsWatchedByUsers":
    "Ogni utente che ha guardato il soggetto, con la sua ultima riproduzione e quante volte lo ha riprodotto",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Se almeno uno dei richiedenti del soggetto lo ha riprodotto",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Se tutti i richiedenti del soggetto lo hanno riprodotto",
  "settings.refLifecycleFactsRequestLeaseState":
    "Stato aggregato delle concessioni di richiesta del soggetto: none, dormant, active o expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Quando scade l'ultima concessione attiva sul soggetto",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Quante concessioni di richiesta trattengono ancora il soggetto",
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
  "move.destinationNoSelection": "Nessun titolo selezionato.",
  "move.destinationMixedSourceLibraries":
    "La selezione copre più librerie; sposta una libreria alla volta.",
  "move.destinationCrossLibraryNotice":
    "Questi titoli lasciano la libreria attuale ed entrano a far parte di {{library}}.",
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
  "move.gatheringInfo": "Raccolta di tutte le informazioni...",
  "move.methodManaged": "Scryer sposta i file",
  "move.methodManual": "Sposto io i file",
  "move.manualLoading": "Caricamento delle istruzioni sulle cartelle...",
  "move.manualInstructions":
    "Sposta i file, poi torna qui e fai clic su Avanti.",
  "move.changeDestination": "Cambia destinazione",
  "move.manualMappingChanged":
    "Le posizioni del catalogo sono cambiate. Controlla le cartelle aggiornate prima di fare di nuovo clic su Avanti.",
  "move.manualStructure":
    "Usa le cartelle di destinazione qui sotto, mantenendo i nomi dei file e le directory relative. Avanti aggiorna il catalogo e presume che tu abbia spostato i file; Scryer non li controllerà né li modificherà.",
  "move.manualSource": "Cartella attuale",
  "move.manualDestination": "Sposta nella cartella",
  "move.retryInstructions": "Ricarica le istruzioni",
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
  "move.transferShowMore": "Mostra altro",
  "move.groupShowing": "Mostrati {{shown}} di {{total}}",
  "move.groupShowMore": "Mostra altri {{count}}",
  "move.transferFilesForTitle": "Mostra i file di {{title}}",
  "move.transferFilePath": "File",
  "move.transferCopyProgress": "Collocazione",
  "move.transferPlacementAwaitingComparison": "In attesa del confronto",
  "move.transferVerifyProgress": "Verifica",
  "move.transferNoFiles": "Nessun trasferimento di file per questo titolo.",
  "move.transferFileState.QUEUED": "In coda",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "In attesa dell'archiviazione · controllo ogni 2 min",
  "move.transferFileState.DUPLICATE": "Duplicato (nessuna copia)",
  "move.transferFileState.MOVING": "Spostamento",
  "move.transferFileState.VERIFYING": "Verifica",
  "move.transferFileState.COMPARING": "Confronto dei file",
  "move.transferFileState.RECORDING": "Registrazione del risultato",
  "move.transferFileState.DONE": "Fatto",
  "move.transferFileState.FAILED": "Errore",
  "move.transferFileState.BLOCKED": "Bloccato",
  "move.transferFileState.CANCELED": "Annullato",
  "move.transferFileState.NOT_PROCESSED": "Non elaborato",
  "move.transferShowLess": "Mostra meno",
  "move.transferOverallProgress": "Avanzamento complessivo",
  "move.transferEstimating": "Stima in corso…",
  "move.transferDisconnected": "Riconnessione…",
  "move.transferEta": "Circa {{minutes}} min rimanenti",
  "move.transferColumnTitle": "Titolo",
  "move.transferColumnStatus": "Stato",
  "move.transferColumnFiles": "File completati/totali",
  "move.transferColumnCurrentFile": "File corrente",
  "move.transferColumnProgress": "Avanzamento",
  "move.transferRange": "{{from}}–{{to}} di {{total}}",
  "move.transferPrevious": "Precedente",
  "move.transferNext": "Successivo",
  "move.transferActive":
    "{{copying}} in spostamento · {{verifying}} in verifica",
  "move.transferActiveRecording":
    "{{copying}} in spostamento · {{verifying}} in verifica · {{recording}} in registrazione",
  "move.transferTitleRecording": "Registrazione dei risultati",
  "move.transferDetailPending": "Nessun altro dettaglio disponibile.",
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
  "move.retryAction": "Riprova",
  "move.retryRequested":
    "Nuovo tentativo dall'ultimo punto di controllo verificato.",
  "move.retryNotPossible": "Questa operazione non può essere ritentata.",
  "move.retryFailed": "Impossibile ritentare l'operazione.",
  "move.abandonAction": "Abbandona",
  "move.abandonRequested":
    "Abbandonata. I suoi titoli e le sue radici sono stati rilasciati; i titoli completati restano invariati, e Riprova sposta il resto quando l'archiviazione torna disponibile.",
  "move.abandonNotPossible": "Questa operazione si è già fermata.",
  "move.abandonFailed": "Impossibile abbandonare l'operazione.",
  "move.stalledNoRunner": "Nessun esecutore",
  "move.stalledGuidance":
    "Nessun esecutore sta lavorando a questa operazione. Se l'archiviazione è tornata disponibile, premi Riprendi. Se non tornerà, premi Abbandona per rilasciare i suoi titoli e le sue radici; dopo sarà disponibile Riprova.",
  "move.planAgainAction": "Pianifica di nuovo",
  "move.planAgainTitleAction": "Pianifica di nuovo questo titolo",
  "move.planAgainFailed": "Impossibile aprire la finestra di spostamento.",
  "move.planAgainCatalogBlocked":
    "{{count}} titoli sono esclusi da Pianifica di nuovo perché l'aggiornamento del catalogo non è terminato dopo la verifica dei file; Riprova li completa.",
  "move.reason.ownership_conflict":
    "Un'altra operazione possiede ancora alcuni di questi titoli o radici. Attendi che termini (o annullala), poi riprova.",
  "move.reason.storage_error":
    "Non è stato possibile leggere o scrivere un file. Nulla è stato rimosso dall'origine. Risolvi il problema di archiviazione (spazio libero, permessi, montaggio), poi riprova; i file già verificati non vengono copiati di nuovo.",
  "move.reason.verification_mismatch":
    "Un file copiato non corrispondeva alla sua origine. L'origine è intatta e la copia non è considerata affidabile. Riprova; se lo stesso file fallisce di nuovo, controlla il disco di destinazione.",
  "move.reason.stale_plan":
    "Qualcosa è cambiato rispetto al piano dopo che è stata presa l'anteprima. I titoli completati sono coerenti. Pianifica di nuovo lo spostamento per continuare con una nuova anteprima.",
  "move.reason.merge_unavailable":
    "Questo titolo non può più essere unito alla sua destinazione. Correggi il titolo di destinazione (o deselezionalo), poi pianifica di nuovo lo spostamento.",
  "move.reason.catalog_write_failed":
    "I file sono stati copiati e verificati, ma l'aggiornamento del catalogo non è riuscito. Nulla è stato rimosso dall'origine. Riprova per completare l'aggiornamento del catalogo; non pianificare un nuovo spostamento per questo titolo finché non riesce.",
  "move.reason.source_cleanup_failed":
    "Lo spostamento è terminato ma la vecchia copia non è stata rimossa. Riprova per rimuoverla, oppure verifica che il titolo si riproduca dalla nuova posizione ed elimina tu la vecchia cartella.",
  "move.reason.stranded":
    "Questa operazione è stata accettata ma non è mai stata eseguita. Riprovala o pianifica di nuovo lo spostamento.",
  "move.reason.canceled":
    "Annullata al confine tra due titoli. I titoli completati restano invariati; riprova per spostare il resto.",
  "move.reason.abandoned":
    "Abbandonata. I titoli completati restano invariati. Riprova quando l'archiviazione torna disponibile.",
  "move.reason.root_unavailable":
    "Una radice necessaria a questa operazione non è disponibile. Riprendi quando sarà di nuovo montata, oppure abbandona l'operazione per rilasciare i suoi titoli.",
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
  "move.transferDismiss": "Chiudi",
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
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Recupero della cartella del titolo (originali conservati)",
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
  "move.toastFailedSubtitle": "Spostamento non riuscito",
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
  "indexerSearch.page.next": "Pagina successiva",
  "indexerSearch.page.localSort":
    "Ordinamento e filtri si applicano a questa pagina. Ogni nuova pagina segue l'ordine del server, dal più recente.",
  "indexerSearch.page.pending":
    "Alcuni indexer stanno ancora cercando. Continua per verificare se ci sono altri risultati.",
  "indexerSearch.error.capacity":
    "La cache di ricerca è piena. Avvia una nuova ricerca quando le altre saranno terminate.",
  "indexerSearch.error.cursor":
    "Un indexer ha ripetuto il cursore di pagina e non può continuare questa ricerca.",
  "indexerSearch.error.offset":
    "Questa continuazione della ricerca non è valida. Avvia di nuovo la ricerca.",
  "indexerSearch.error.cancelled": "Questa ricerca è stata annullata.",
  "indexerSearch.error.expired":
    "Questa pagina è scaduta. Avvia di nuovo la ricerca.",
  "indexerSearch.error.limited":
    "Tutti gli indexer selezionati sono in pausa di raffreddamento. Riprova più tardi.",
  "indexerSearch.error.unavailable":
    "Nessun indexer selezionato ha potuto rispondere a questa ricerca.",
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
  "indexerSearch.health.partial": "{{count}} · parziale",
  "indexerSearch.health.skipped": "saltato",
  "indexerSearch.skipReason.indexerDisabled": "L'indexer è disattivato",
  "indexerSearch.skipReason.temporarilyDisabled": "Disattivato temporaneamente",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Disattivato temporaneamente fino a {{time}}",
  "indexerSearch.skipReason.backedOff": "In pausa dopo errori recenti",
  "indexerSearch.skipReason.backedOffUntil": "In pausa fino a {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Non supporta la ricerca testuale",
  "indexerSearch.skipReason.queryBudget": "Oltre il suo budget di query",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Oltre il suo budget di query fino alle {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Oltre il suo budget di query, può essere interrogato di nuovo tra {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Ricerca parziale: il budget di query ha fermato le richieste rimanenti. I risultati delle richieste inviate vengono mantenuti.",
  "indexerSearch.caps.fresh": "Capacità dall'istantanea in cache",
  "indexerSearch.caps.managed": "Capacità dall'indexer gestito",
  "indexerSearch.caps.refreshed": "Capacità aggiornate",
  "indexerSearch.caps.stale": "Uso delle capacità precedenti",
  "indexerSearch.caps.permissive":
    "Capacità sconosciute; tentativo della ricerca richiesta",
  "indexerSearch.caps.provider": "Capacità dichiarate dal provider",
  "indexerSearch.caps.unknown": "Fonte delle capacità non disponibile",
  "indexerSearch.caps.refreshFailed":
    "Aggiornamento delle capacità non riuscito",
  "indexerSearch.caps.refreshDeferred":
    "Aggiornamento delle capacità rimandato",
  "indexerSearch.caps.refreshUnavailable":
    "Aggiornamento delle capacità non disponibile",
  "indexerSearch.caps.retryAfter":
    "Attesa richiesta dal provider: {{seconds}} secondi",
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
  "indexerSearch.facet.uploadFactor": "upload {{factor}}×",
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
  "indexerSearch.row.swarm":
    "{{seeders}} seeder · {{leechers}} leecher · {{peers}} peer",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Dettagli della release",
  "indexerSearch.detail.publishDate": "Pubblicata",
  "indexerSearch.detail.releaseGroup": "Gruppo di release",
  "indexerSearch.detail.openOnIndexer": "Apri sull'indexer",
  "indexerSearch.detail.notAvailable": "Non riportato",
  "indexerSearch.detail.leechers": "Leecher",
  "indexerSearch.detail.volumeFactors": "Fattore di download / upload",
  "indexerSearch.detail.minimumSeedRatio": "Ratio minimo di seeding",
  "indexerSearch.detail.minimumSeedTime": "Tempo minimo di seeding",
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
  "grabDialog.title.one": "Acquisisci release",
  "grabDialog.title.many": "Acquisisci {{count}} release",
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
  "grabDialog.assign.suggested": "Titoli suggeriti",
  "grabDialog.routing.loading": "Individuazione dei client di download…",
  "grabDialog.routing.single": "1 release",
  "grabDialog.routing.group": "{{count}} release",
  "grabDialog.category": "Categoria",
  "grabDialog.category.default": "Predefinito del client",
  "grabDialog.footer.partial": "{{count}} inviate",
  "grabDialog.cta.grab": "Acquisisci",
  "grabDialog.client": "Client di download",
  "grabDialog.client.placeholder": "Scegli un client di download",
  "grabDialog.client.none": "Nessun client di download è abilitato.",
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
  "settings.requestRulesDefault":
    "Senza regole attive, le richieste dei membri con Approvazione automatica vengono approvate e tutte le altre attendono la revisione.",
  "settings.requestRuleEnabledUpdated": "{{name}} aggiornata.",
  "settings.requestRuleRequesterFieldsHint":
    "Questa regola legge campi del richiedente e richiede il permesso Gestisci permessi per essere salvata.",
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
  "settings.requestPreviewUndefinedTags":
    "Definiscili in Impostazioni › Tag prima che possano essere applicati.",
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
  "settings.requestDecisionOtherRules": "Altre regole valutate: {{count}}",
  "settings.requestDecisionHeld": "trattenuta",
  "settings.requestTemplateGallery": "Regole iniziali",
  "settings.requestTemplateGalleryTagNote":
    "Un modello che emette un tag richiede che quel tag sia definito in Impostazioni › Tag; quelli non definiti vengono scartati quando si decide una richiesta.",
  "settings.requestTemplateApply": "Carica nell'editor",
  "settings.requestTemplatePersonTargetedBadge": "Indica persone",
  "settings.requestTemplateNamedRequestersTitle":
    "Richiedenti indicati, media per famiglie",
  "settings.requestTemplateNamedRequestersDescription":
    "Approva le richieste di tre persone indicate quando la certificazione è adatta alle famiglie, e aggiunge un tag ai media più adatti alle famiglie tra questi. I nomi sono segnaposto: usa il selettore di account per sostituirli prima di salvare.",
  "settings.requestTemplateShortLeaseTitle": "Concessioni brevi da una persona",
  "settings.requestTemplateShortLeaseDescription":
    "Approva le richieste di una persona indicata quando chiede di conservare i media per due settimane o meno. Una richiesta di conservarli per sempre non ha un numero di giorni, quindi qui non viene approvata.",
  "settings.requestTemplateLowResolutionTitle": "Richieste a bassa risoluzione",
  "settings.requestTemplateLowResolutionDescription":
    "Approva le richieste di una persona indicata quando il profilo qualità scelto arriva al massimo a 720p.",
  "settings.requestTemplateDenyAdultTitle": "Rifiuta i contenuti per adulti",
  "settings.requestTemplateDenyAdultDescription":
    "Rifiuta qualsiasi richiesta di media che i metadati indicano come per adulti, e ne registra il motivo. Non indica nessuno, quindi vale per ogni richiedente.",
  "settings.requestTemplateMonthlyQuotaTitle": "Quota mensile di approvazioni",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Manda una richiesta in revisione quando il richiedente ne ha avute cinque approvate negli ultimi trenta giorni. Non rifiuta mai; chiede a una persona di controllare.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Metti in attesa le richieste da liste dei membri con criterio Approvazione",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Manda in revisione una richiesta da lista quando il proprietario della lista ha il criterio liste Approvazione. Le richieste manuali non vengono toccate.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Rifiuta le richieste da liste personali sopra 1080p",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Rifiuta una richiesta dalla lista personale di un membro quando il suo profilo qualità va oltre 1080p. Le liste pubbliche e le richieste manuali non vengono toccate.",
  "settings.refReqTitle": "Riferimento dell'input delle richieste",
  "settings.refReqIntro":
    "Una regola di richiesta legge un documento che descrive la richiesta, la persona che l'ha fatta, la libreria a cui è destinata e ciò che Scryer sa del media. I dati sono valori semplici. Un dato che Scryer non è riuscito a osservare manca semplicemente, e una regola che legge un dato mancante mette in attesa la richiesta per una persona anziché tirare a indovinare: non devi mai scrivere tu quel controllo.",
  "settings.refReqOutputTitle": "Cosa definisce una regola di richiesta",
  "settings.refReqOutputIntro":
    "Una regola deve definire un voto, un valore che modifica l'approvazione o add_tags; una che non ne definisce nessuno viene rifiutata al salvataggio. Gli head con valore accettano letterali semplici con :=.",
  "settings.refReqOutputApprove":
    "approve — la richiesta può essere concessa senza che una persona la veda.",
  "settings.refReqOutputDeny":
    "deny — la richiesta viene rifiutata. Tra regole diverse, un rifiuto prevale su ogni altro voto; all'interno di una regola, manual prevale su deny.",
  "settings.refReqOutputManual":
    "manual — la richiesta va a una persona a meno che un'altra regola non la rifiuti. Una regola che va in errore o viene messa in attesa conta come manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — tag per il titolo, applicati solo in caso di approvazione.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Nome profilo" — approva con questo profilo qualità invece di quello richiesto.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — approva con questa concessione. 0 conserva il titolo per sempre; altrimenti da 1 a 3650 giorni.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — approva con questo monitoraggio: MONITORED o UNMONITORED per i film; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS o NONE per serie e anime.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — approva monitorando solo queste stagioni, per serie e anime. Sostituisce il monitoraggio richiesto e non può essere combinato con set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] e set_preferred_audio_languages := ["jpn", "eng"] — sostituiscono le liste di lingue audio richieste.',
  "settings.refReqOutputNotify": 'notify := "…" — invia questa notifica.',
  "settings.refReqOutputShapingOutcome":
    "Una richiesta approvata automaticamente riceve questi valori. Una richiesta messa in attesa di revisione li mostra all'approvatore come suggerimenti, e una rifiutata li elenca solo nella sua traccia. Quando due regole impostano valori diversi per la stessa cosa, la richiesta viene messa in attesa di revisione.",
  "settings.refReqOutputNoSchedule":
    "Le regole di richiesta non hanno una pianificazione: vengono eseguite a ogni richiesta e al controllo preliminare del richiedente.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — codici stabili mostrati al richiedente.',
  "settings.refReqOutputNoPackage":
    "Non scrivere una riga package o import. Scryer le genera entrambe e le rimuove quando passa il criterio a questo editor.",
  "search.keepFor": "Conserva per",
  "search.keepForForever": "Per sempre",
  "search.keepForDays": "{{count}} giorni",
  "search.keepForCustom": "Un numero di giorni…",
  "search.keepForCustomLabel": "Giorni di conservazione",
  "search.keepForHelp":
    "Per quanto tempo Scryer conserva questo media per te. Allo scadere una regola del ciclo di vita può rimuoverlo; «per sempre» non scade mai.",
  "requests.preflightAutoApprove": "Verrà approvata automaticamente",
  "requests.preflightManualReview": "Richiede approvazione",
  "requests.preflightDeny": "Verrebbe rifiutata: {{reasons}}",
  "requests.preflightTags": "Riceverà i tag {{tags}}.",
  "requests.shapingTitle": "Un'approvazione verrebbe modificata in",
  "requests.shapingSetBy": "impostato da {{rule}}",
  "requests.shapingConflict":
    "{{head}}: le regole impostano valori diversi, quindi decide una persona",
  "requests.shapingSuggested": "Suggerito dalla regola {{rule}}",
  "requests.shapingLeaseDays": "{{count}} giorni",
  "requests.shapingSeasons": "Stagioni {{seasons}}",
  "requests.fallbackShapingConflict":
    "Le regole impostano valori diversi per la stessa cosa, quindi decide una persona.",
  "requests.fallbackShapingInvalid":
    "Le regole approverebbero, ma un valore che impostano non può applicarsi a questa richiesta, quindi decide una persona.",
  "requests.fallbackReportConflict":
    "Le regole di segnalazione non concordano su questa segnalazione, quindi decide una persona.",
  "settings.refReqSectionReport":
    "— La segnalazione di file difettoso decisa da una regola di segnalazione; assente per una richiesta di media",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality o other",
  "settings.refReqReportRemediation":
    "Cosa ha chiesto chi ha segnalato: mark_bad o recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed quando il file proviene da un'acquisizione nota, altrimenti unknown",
  "settings.refReqReportHasDetails":
    "Se chi ha segnalato ha descritto il problema",
  "settings.refReqReportTitleId": "Il titolo del file segnalato",
  "settings.refReqReportMediaFileId":
    "Il file segnalato; i percorsi non vengono esposti",
  "settings.refReqReportAffectedEpisodeIds":
    "Episodi contenuti nel file segnalato",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Collegamenti serie-film serviti dal file segnalato",
  "settings.refReqSectionReportFacts":
    "— Ciò che Scryer sa di chi ha segnalato e del media",
  "settings.refReqSectionReportObservations":
    "— Se ogni dato della segnalazione è noto",
  "settings.refReqReportFactsReporterRequestedMedia":
    "Vero quando una richiesta approvata di chi ha segnalato ha creato il titolo e copriva il media segnalato",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "Il valore del dato quando è noto",
  "settings.requestPreviewReportReview":
    "Inviare questa segnalazione di esempio la lascerebbe in attesa di revisione.",
  "settings.requestPreviewReportReject":
    "Inviare questa segnalazione di esempio la rifiuterebbe.",
  "settings.requestPreviewReportMarkBad":
    "Inviare questa segnalazione di esempio segnerebbe il file come difettoso. Un'eliminazione e una ricerca richieste attenderebbero comunque un operatore.",
  "requests.preflightReason": "Motivo: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer non è riuscito a leggere tutto su questo titolo, quindi deciderà una persona.",
  "requests.leaseForever": "Conservato per sempre",
  "requests.leaseRequested": "Chiesti {{count}} giorni",
  "requests.leaseDormant": "{{count}} giorni dalla prima importazione",
  "requests.leaseActive": "Conservato fino al {{date}}",
  "requests.leaseExpired": "Concessione scaduta",
  "requests.leaseReleased": "Concessione rilasciata",
  "requests.decisionTitle": "Come è stata decisa",
  "requests.decisionPolicySaid":
    "Le regole indicavano {{outcome}}; la richiesta è stata decisa da altro.",
  "requests.decisionVotes": "Voti delle regole",
  "requests.decisionNothingToShow":
    "Nessuna regola aveva qualcosa da dire su questa richiesta.",
  "requests.decisionOutcomeAutoApprove": "Approvata da una regola",
  "requests.decisionOutcomeManualReview": "Inviata in revisione",
  "requests.decisionOutcomeDeny": "Rifiutata da una regola",
  "requests.denyReason": "Rifiutata perché: {{reasons}}",
  "requests.policyTagsLabel": "Riceverebbe i tag",
  "requests.voteApprove": "approva",
  "requests.voteDeny": "rifiuta",
  "requests.voteManual": "revisione",
  "requests.voteAbstain": "nessuna opinione",
  "requests.voteNone": "nessun voto",
  "requests.voteFailed": "esecuzione non riuscita",
  "requests.fallbackRuleManual":
    "Una regola ha chiesto che una persona controllasse.",
  "requests.fallbackHeld":
    "Una regola non ha potuto decidere perché qualcosa che legge era sconosciuto.",
  "requests.fallbackError":
    "L'esecuzione di una regola non è riuscita, quindi la richiesta è passata a una persona.",
  "requests.fallbackErrorRules":
    "L'esecuzione di {{rules}} non è riuscita, quindi la richiesta è passata a una persona.",
  "requests.fallbackNoRuleMatched":
    "Nessuna regola corrispondeva a questa richiesta.",
  "requests.fallbackLibraryPermission":
    "Approvata grazie al permesso Approva automaticamente le richieste del richiedente.",
  "requests.approvedLease": "Conserva per",
  "requests.approvedLeaseKeepForever": "Per sempre, come richiesto",
  "requests.approvedLeaseKeepRequested": "{{count}} giorni, come richiesto",
  "requests.approvedAudioLanguages": "Lingue audio",
  "requests.approvedTags": "Tag",
  "requests.approvedTagsHelp":
    "Applicati al titolo quando approvi. Precompilati con ciò che hanno emesso le regole; aggiungi o rimuovi qualsiasi tag che un amministratore ha definito in Impostazioni > Tag.",
  "requests.approvedTagsNone": "Non verrà applicato alcun tag.",
  "requests.claimsShow": "Conservazione",
  "requests.claimsHide": "Nascondi conservazione",
  "requests.claimsEmpty": "Nulla trattiene questo titolo.",
  "requests.claimExpiresAt": "Trattenuto fino al {{date}}",
  "requests.claimDurationDays":
    "{{count}} giorni, a partire dalla prima importazione",
  "requests.claimReleasedReason": "Rilasciata: {{reason}}",
  "requests.claimStateDormant": "In attesa dell'importazione",
  "requests.claimStateActive": "In corso",
  "requests.claimStateExpired": "Scaduta",
  "requests.claimStateReleased": "Rilasciata",
  "requests.claimStateConverted": "Sostituita",
  "requests.claimExtend": "Estendi",
  "requests.claimExtendTitle": "Estendi questa riserva",
  "requests.claimExtendUntil": "Trattieni fino al",
  "requests.claimMakePermanent": "Conserva in modo permanente",
  "requests.claimRelease": "Rilascia",
  "requests.claimReleaseTitle": "Rilascia questa riserva",
  "requests.claimReleaseReason": "Motivo",
  "requests.claimReleaseReasonPlaceholder":
    "Perché questa riserva viene revocata",
  "requests.claimReleaseReasonHelp":
    "Il motivo è obbligatorio; viene registrato sulla riserva.",
  "status.requestApprovedClaimFailed":
    "{{name}} approvato, ma nulla lo trattiene: {{error}}",
  "status.claimExtended": "Riserva estesa.",
  "status.claimMadePermanent": "Il titolo ora è trattenuto in modo permanente.",
  "status.claimReleased": "Riserva rilasciata.",
  "settings.refReqSectionInput": "— La richiesta da decidere",
  "settings.refReqInputSchemaVersion":
    "Versione della forma di questo documento; cambia solo quando vengono aggiunti campi",
  "settings.refReqInputEvaluationTime":
    "Marca temporale RFC3339 della valutazione della richiesta",
  "settings.refReqSectionNow":
    "— L'orologio al momento della valutazione, per le regole che dipendono da quando arriva una richiesta",
  "settings.refReqNowWeekday":
    "Giorno della settimana in UTC, in minuscolo e in inglese (monday … sunday)",
  "settings.refReqNowHourUtc": "Ora del giorno in UTC, da 0 a 23",
  "settings.refReqSectionRequester":
    "— La persona che ha fatto la richiesta. Un criterio che legge uno qualsiasi di questi campi richiede l'autorità di gestione dei permessi per essere salvato",
  "settings.refReqRequesterUserId": "Identificatore dell'account richiedente",
  "settings.refReqRequesterUsername": "Nome utente dell'account richiedente",
  "settings.refReqRequesterAccountKind":
    "Come è stato creato l'account: local, o external_auto_provisioned per un account creato al primo accesso tramite un provider di identità",
  "settings.refReqRequesterAppPermissions":
    "Permessi a livello di applicazione dell'account",
  "settings.refReqRequesterLibraryPermissions":
    "Permessi dell'account sulla libreria da cui si richiede",
  "settings.refReqRequesterLinkedProviders":
    "Provider di media server e di identità collegati all'account",
  "settings.refReqRequesterCreatedAt":
    "Quando è stato creato l'account; assente per un account creato prima che Scryer lo registrasse",
  "settings.refReqRequesterLastLoginAt":
    "Quando l'account ha effettuato l'ultimo accesso; assente quando Scryer non ha traccia di un accesso",
  "settings.refReqRequesterAccountAgeDays":
    "Giorni interi dalla creazione dell'account; assente quando lo è l'orario di creazione",
  "settings.refReqSectionLibrary":
    "— La libreria a cui è destinata la richiesta",
  "settings.refReqLibraryId": "Identificatore della libreria",
  "settings.refReqLibraryName": "Nome della libreria",
  "settings.refReqLibraryFacet":
    "Tipo di media contenuto nella libreria (movie, series o anime)",
  "settings.refReqLibraryIsDefault":
    "Vero quando questa è la libreria predefinita per il suo tipo",
  "settings.refReqSectionRequest": "— Cosa è stato richiesto",
  "settings.refReqRequestOrigin":
    "Da dove proviene la richiesta: manual, public_list o personal_list",
  "settings.refReqRequestTitle": "Titolo com'era al momento della richiesta",
  "settings.refReqRequestYear": "Anno di uscita, se il provider lo conosceva",
  "settings.refReqRequestExternalIds":
    "Identificatori dei provider; vedi input.request.external_ids qui sotto",
  "settings.refReqRequestQualityProfileId":
    "Identificatore del profilo qualità scelto dal richiedente",
  "settings.refReqRequestQualityProfileName": "Nome di quel profilo",
  "settings.refReqRequestMonitorType":
    "Monitoraggio richiesto dal richiedente, in minuscolo senza spazi, trattini e trattini bassi (per esempio allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Quante stagioni indicava una selezione di monitoraggio avanzata",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Numeri delle stagioni indicate da una selezione di monitoraggio avanzata, dal più basso; null quando non c'è selezione",
  "settings.refReqRequestLeaseForever":
    "Vero quando il richiedente ha chiesto di conservare i media per sempre",
  "settings.refReqRequestLeaseDays":
    "Per quanti giorni il richiedente ha chiesto di conservarli; null quando ha chiesto per sempre",
  "settings.refReqRequestRequiredAudioLanguages":
    "Lingue audio che secondo il richiedente il titolo deve avere. null lascia la scelta alla libreria; una lista vuota non chiede alcun requisito",
  "settings.refReqRequestPreferredAudioLanguages":
    "Lingue audio preferite dal richiedente, in ordine. null lascia la scelta alla libreria",
  "settings.refReqRequestList":
    "La lista che ha inviato la richiesta; vedi input.request.list qui sotto. Assente per una richiesta manuale",
  "settings.refReqSectionExternalIds":
    "— Identificatori dei provider in input.request.external_ids",
  "settings.refReqSectionRequestList":
    "— La lista dietro una richiesta da lista, in input.request.list. Assente per una richiesta manuale e quando la lista non può essere letta",
  "settings.refReqRequestListSubscriptionId": "Identificatore della lista",
  "settings.refReqRequestListName":
    "Nome della lista; assente per una lista personale, che non viene mai nominata",
  "settings.refReqRequestListScope": "public o personal",
  "settings.refReqRequestListMode":
    "Cosa fa la lista con i suoi elementi: add, hold, request o discover",
  "settings.refReqRequestListProvider": "Il provider della lista",
  "settings.refReqRequestListOwnerIsRequester":
    "Vero quando il proprietario della lista è il richiedente",
  "settings.refReqRequestListOwnerListPolicy":
    "Il criterio liste del proprietario: auto, approval o none; approval quando non ne è salvato nessuno",
  "settings.refReqRequestListRank":
    "La posizione dell'elemento nella lista; assente quando la lista non lo classifica",
  "settings.refReqRequestListIsWatchlist":
    "Vero quando la lista è la lista da guardare del proprietario stesso su un account collegato",
  "settings.refReqRequestListSourceType":
    "Il tipo di lista presso il provider, in minuscolo (per esempio watchlist, plantowatch o list)",
  "settings.refReqExternalIdsTmdb":
    "Identificatore TMDB, se il provider ne aveva uno",
  "settings.refReqExternalIdsImdb":
    "Identificatore IMDb, se il provider ne aveva uno",
  "settings.refReqExternalIdsTvdb":
    "Identificatore TVDB, se il provider ne aveva uno",
  "settings.refReqSectionFacts":
    "— Ciò che Scryer sa del media e della cronologia di questo richiedente. Un dato che Scryer non è riuscito a osservare manca, e leggere un dato mancante mette in attesa la richiesta per una persona",
  "settings.refReqFactsAgeRating": "Età minima implicata dalla certificazione",
  "settings.refReqFactsCertifications":
    "Ogni certificazione presente nei metadati; vedi input.facts.certifications[] qui sotto",
  "settings.refReqFactsCertificationLabel":
    "Etichetta della certificazione statunitense (per esempio G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Quell'etichetta come numero, dalla più bassa, così le regole possono confrontare invece di elencare etichette",
  "settings.refReqFactsCommonsenseRecommended":
    "Se Common Sense Media consiglia il titolo per la sua fascia d'età",
  "settings.refReqFactsGenres": "Nomi dei generi del titolo",
  "settings.refReqFactsCanonicalTagKeys":
    "Chiavi dei tag canonici di Scryer per il titolo",
  "settings.refReqFactsThemes": "Nomi dei temi del titolo",
  "settings.refReqFactsIsAdult":
    "Se i metadati indicano il titolo come per adulti",
  "settings.refReqFactsRating": "Valutazione combinata dei metadati",
  "settings.refReqFactsRatingsBySource":
    "Le stesse valutazioni indicizzate per la fonte che le ha fornite",
  "settings.refReqFactsTmdbVoteAverage": "Media dei voti di TMDB",
  "settings.refReqFactsTmdbVoteCount": "Da quanti voti è composta quella media",
  "settings.refReqFactsPopularity": "Punteggio di popolarità del provider",
  "settings.refReqFactsRuntimeMinutes": "Durata in minuti",
  "settings.refReqFactsOriginalLanguage": "Codice della lingua originale",
  "settings.refReqFactsCountry": "Paese d'origine",
  "settings.refReqFactsNetwork": "Rete che l'ha trasmesso",
  "settings.refReqFactsStudio": "Studio che l'ha prodotto",
  "settings.refReqFactsContentStatus":
    "Stato del contenuto presso il provider (per esempio Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Data di uscita, per i film",
  "settings.refReqFactsFirstAired":
    "Data della prima messa in onda, per le serie",
  "settings.refReqFactsReleaseAgeDays":
    "Quanti giorni fa è uscito o è andato in onda per la prima volta",
  "settings.refReqFactsAwardCount": "Quanti premi registrano i metadati",
  "settings.refReqFactsQualityProfileTiers":
    "Nomi dei livelli nel profilo qualità scelto dal richiedente",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Risoluzione verticale massima consentita da quel profilo, in pixel",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Se quel profilo continua ad aggiornare dopo una prima acquisizione",
  "settings.refReqFactsExistsInLibraryIds":
    "Librerie che contengono già questo titolo",
  "settings.refReqFactsPreviousRequestCount":
    "Quante volte qualcuno ha già chiesto questo titolo",
  "settings.refReqFactsPreviouslyDenied":
    "Se una di quelle richieste precedenti è stata rifiutata",
  "settings.refReqFactsPreviouslyApproved":
    "Se una di quelle richieste precedenti è stata approvata",
  "settings.refReqFactsPendingRequestCount":
    "Quante richieste di questo richiedente sono ancora in attesa",
  "settings.refReqFactsApprovedLast30d":
    "Quante richieste di questo richiedente sono state approvate negli ultimi trenta giorni",
  "settings.refReqFactsDeniedLast30d":
    "Quante sono state rifiutate negli ultimi trenta giorni",
  "settings.refReqFactsTotalApproved":
    "Quante richieste di questo richiedente sono state approvate in totale",
  "settings.refReqFactsActiveLeaseCount":
    "Su quanti titoli questo richiedente ha attualmente una concessione",
  "settings.refReqFactsDaysSinceLastRequest":
    "Giorni dall'ultima volta che questo richiedente ha chiesto qualcosa",
  "settings.refReqFactsLibraryTitleCount":
    "Quanti titoli contiene la libreria di destinazione",
  "settings.refReqFactsSeasonCount":
    "Quante stagioni ha la serie, per le serie",
  "settings.refReqFactsEpisodeCount":
    "Quanti episodi regolari ha la serie, per le serie",
  "settings.refReqFactsAiredEpisodeCount":
    "Quanti di quegli episodi sono andati in onda entro il giorno della valutazione",
  "settings.refReqFactsUnairedEpisodeCount":
    "Quanti di quegli episodi non sono ancora andati in onda",
  "settings.refReqFactsNextEpisodeAirDate":
    "Quando va in onda il prossimo episodio",
  "settings.refReqFactsTheatricalReleaseDate":
    "Data di uscita al cinema, per i film",
  "settings.refReqFactsDigitalReleaseDate":
    "Data di uscita digitale, per i film",
  "settings.refReqFactsPhysicalReleaseDate":
    "Data di uscita fisica (disco), per i film",
  "settings.refReqFactsHomeReleaseAvailable":
    "Se il film è uscito in digitale o su disco",
  "settings.refReqFactsDaysUntilRelease":
    "Giorni mancanti alla prima uscita del film",
  "settings.refReqFactsOtherRequesterCount":
    "Quanti altri membri hanno chiesto questo titolo",
  "settings.refReqFactsPendingByOtherRequester":
    "Se una richiesta di un altro membro per questo titolo è in attesa",
  "settings.refReqFactsOnRequesterWatchlist":
    "Se il titolo è nella lista da guardare del richiedente stesso",
  "settings.refReqFactsRequesterWatchlistDays":
    "Da quanto tempo il titolo è nella lista da guardare del richiedente",
  "settings.refReqFactsListExcluded":
    "Se un'esclusione di lista copre questo titolo",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Quanti titoli le richieste di questo richiedente hanno aggiunto alla libreria di destinazione",
  "settings.refReqFactsStorageRootId":
    "La cartella radice in cui verrebbe archiviato il titolo",
  "settings.refReqFactsStorageAvailableBytes":
    "Spazio libero su quella radice, in byte",
  "settings.refReqFactsStorageTotalBytes":
    "Dimensione totale del filesystem di quella radice, in byte",
  "settings.refReqFactsStorageAvailablePercent":
    "Spazio libero su quella radice, in percentuale",
  "settings.refReqSectionCertifications":
    "— Una voce per certificazione in input.facts.certifications",
  "settings.refReqCertCountry":
    "Paese in cui è stata rilasciata la certificazione",
  "settings.refReqCertValue": "La certificazione stessa (per esempio PG-13)",
  "settings.refReqCertSource": "Da dove proviene la certificazione",
  "settings.refReqSectionObservations":
    "— Gli stessi dati come involucri completi, per le regole che devono distinguere absent da unknown o leggere il motivo. Leggere un dato qui lo esclude dalla messa in attesa automatica: ti assumi la responsabilità della risposta a tre valori.",
  "settings.refReqObsStatus":
    "known, absent o unknown. absent significa che la fonte ha risposto e non c'è alcun valore; unknown significa che Scryer non è riuscito a saperlo. Verificalo prima di leggere value: un dato sconosciuto non viene mai convertito in false, 0 o stringa vuota.",
  "settings.refReqObsObservedAt":
    "Quando il valore è stato osservato, se la fonte ha registrato un orario",
  "settings.refReqObsReason":
    "Codice macchina stabile che spiega perché il dato è sconosciuto, o perché un dato assente non ha valore",
  "settings.refReqSectionObsCertifications":
    "— Una voce per certificazione in input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Età minima implicata dalla certificazione; absent con motivo no_age_rating quando i metadati non ne indicano",
  "settings.refReqFactsCertificationsValue":
    "Una voce per certificazione; vedi input.observations.certifications.value[] qui sotto",
  "settings.refReqFactsCertificationLabelValue":
    "L'etichetta della certificazione statunitense; absent quando i metadati non contengono una certificazione statunitense",
  "settings.refReqFactsCertificationRankValue":
    "Quell'etichetta come numero, dalla più bassa; absent quando l'etichetta è una che Scryer non classifica",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "Vero quando Common Sense Media consiglia il titolo per la sua fascia d'età",
  "settings.refReqFactsGenresValue":
    "Nomi dei generi, senza duplicati; una lista vuota quando i metadati non ne indicano",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Chiavi dei tag canonici, senza duplicati",
  "settings.refReqFactsThemesValue": "Nomi dei temi, senza duplicati",
  "settings.refReqFactsIsAdultValue":
    "Vero quando i metadati indicano il titolo come per adulti",
  "settings.refReqFactsRatingValue": "La valutazione combinata come numero",
  "settings.refReqFactsRatingsBySourceValue":
    "Un oggetto indicizzato per nome della fonte, ogni valore è la valutazione di quella fonte",
  "settings.refReqFactsTmdbVoteAverageValue":
    "La media dei voti di TMDB come numero",
  "settings.refReqFactsTmdbVoteCountValue":
    "Da quanti voti è composta quella media",
  "settings.refReqFactsPopularityValue":
    "Il punteggio di popolarità come numero",
  "settings.refReqFactsRuntimeMinutesValue": "Durata in minuti interi",
  "settings.refReqFactsOriginalLanguageValue": "Lingua originale come codice",
  "settings.refReqFactsCountryValue": "Paese d'origine",
  "settings.refReqFactsNetworkValue": "Nome della rete",
  "settings.refReqFactsStudioValue": "Nome dello studio",
  "settings.refReqFactsContentStatusValue":
    "La stringa dello stato del contenuto del provider",
  "settings.refReqFactsReleaseDateValue":
    "Data di uscita come riportata dalla fonte, RFC3339 o YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "Data della prima messa in onda come riportata dalla fonte, RFC3339 o YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Giorni interi dall'uscita o dalla prima messa in onda",
  "settings.refReqFactsAwardCountValue":
    "Numero di premi registrati; uno zero confermato quando non ce ne sono",
  "settings.refReqFactsAwards":
    "Ogni premio vinto dal titolo; vedi input.facts.awards[] qui sotto",
  "settings.refReqFactsAwardsValue":
    "Una voce per premio vinto; una lista vuota nota quando non ne ha vinto nessuno. Vedi input.observations.awards.value[] qui sotto",
  "settings.refReqSectionAwards":
    "— Una voce per premio vinto in input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— Una voce per premio vinto in input.observations.awards.value",
  "settings.refReqAwardName": "Nome del premio",
  "settings.refReqAwardId": "ID Wikidata del premio (per esempio Q102427)",
  "settings.refReqAwardYear": "Anno in cui è stato vinto il premio, se noto",
  "settings.refReqAwardRecipient":
    "Chi l'ha vinto: il titolo stesso o la persona che l'ha vinto per il titolo",
  "settings.refReqAwardRecipientId": "ID Wikidata del vincitore",
  "settings.refReqAwardGivenTo":
    "work quando l'ha vinto il titolo, person quando l'ha vinto una persona per il titolo",
  "settings.refReqFactsQualityProfileTiersValue":
    "Nomi dei livelli nel profilo scelto, nell'ordine del profilo",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Risoluzione verticale massima consentita dal profilo, in pixel",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "Vero quando il profilo continua ad aggiornare dopo una prima acquisizione",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Identificatori delle librerie che contengono già il titolo; una lista vuota quando nessuna lo contiene",
  "settings.refReqFactsPreviousRequestCountValue":
    "Numero di richieste precedenti per questo titolo da parte di qualsiasi richiedente",
  "settings.refReqFactsPreviouslyDeniedValue":
    "Vero quando una di quelle richieste precedenti è stata rifiutata",
  "settings.refReqFactsPreviouslyApprovedValue":
    "Vero quando una di quelle richieste precedenti è stata approvata",
  "settings.refReqFactsPendingRequestCountValue":
    "Numero di richieste di questo richiedente ancora in attesa di decisione",
  "settings.refReqFactsApprovedLast30dValue":
    "Numero di approvate negli ultimi trenta giorni, misurato rispetto all'orario di valutazione",
  "settings.refReqFactsDeniedLast30dValue":
    "Numero di rifiutate negli ultimi trenta giorni, misurato rispetto all'orario di valutazione",
  "settings.refReqFactsTotalApprovedValue":
    "Numero di richieste di questo richiedente approvate in totale",
  "settings.refReqFactsActiveLeaseCountValue":
    "Numero di titoli su cui questo richiedente ha attualmente una concessione, comprese quelle dormienti",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Giorni interi dalla richiesta precedente del richiedente; absent con motivo no_previous_request quando questa è la sua prima",
  "settings.refReqFactsLibraryTitleCountValue":
    "Numero di titoli nella libreria di destinazione",
  "settings.refReqFactsSeasonCountValue":
    "Numero di stagioni; absent con motivo not_a_series per un film, unknown con motivo metadata_unavailable quando la richiesta non ha una struttura di serie",
  "settings.refReqFactsEpisodeCountValue":
    "Numero di episodi regolari; absent e unknown come per season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Episodi andati in onda al momento della richiesta, più quelli programmati entro il giorno della valutazione",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count meno aired_episode_count, mai sotto zero",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "YYYY-MM-DD del primo episodio dopo il giorno della valutazione; absent con motivo no_scheduled_episode quando nessuno è programmato",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD; absent con motivo no_theatrical_release_date quando non c'è, con motivo not_a_movie per una serie; unknown con motivo not_yet_collected o metadata_unavailable quando le date non sono state raccolte",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD; absent con motivo no_digital_release_date quando non c'è; per il resto come theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD; absent con motivo no_physical_release_date quando non c'è; per il resto come theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "Vero quando una data digitale o fisica è pari o precedente al giorno della valutazione",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Giorni interi alla prima data nota; absent con motivo already_released una volta uscito, o no_release_date quando non è nota alcuna data",
  "settings.refReqFactsOtherRequesterCountValue":
    "Numero di altri richiedenti distinti; unknown con motivo catalog_unavailable quando Scryer non è riuscito a leggere le sue richieste",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "Vero quando la richiesta di un altro membro è ancora in attesa di decisione; unknown come per other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "Vero quando una lista da guardare sincronizzata collegata dal richiedente contiene il titolo; absent con motivo no_watchlist_linked quando non ne ha collegata nessuna; unknown con motivo watchlist_not_synced, watchlist_stale o list_store_unreadable quando le liste non sono affidabili",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Giorni interi da quando vi è comparso per la prima volta; absent con motivo not_on_a_watchlist quando non è in una lista; per il resto come on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "Vero quando un'esclusione per tutte le liste, o per la lista dietro questa richiesta, indica il titolo; unknown con motivo list_exclusions_unavailable quando non è stato possibile leggerle",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Numero di titoli nella libreria di destinazione creati dalle richieste di questo richiedente; unknown con motivo requester_titles_unavailable quando non è stato possibile contarli",
  "settings.refReqFactsStorageRootIdValue":
    "Identificatore della radice predefinita della libreria, o della sua prima radice; unknown con motivo storage_root_unavailable quando la libreria non ne ha",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Byte liberi all'ultimo campionamento della radice da parte di Scryer, al massimo dieci minuti prima; observed_at indica quando. Unknown, mai zero, con motivo storage_not_sampled, storage_sample_stale o storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Byte totali dallo stesso campionamento; unknown come per storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Byte disponibili per 100 diviso i byte totali, dallo stesso campionamento; unknown come per storage_available_bytes",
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
    "Nessun tag è ancora definito. Un amministratore li definisce in Impostazioni > Tag.",
  "title.bulkAddTags": "Aggiungi tag",
  "title.bulkAddedQualityProfiles":
    "Profili qualità aggiunti",
  "title.bulkQualityProfileSkipped":
    "{{count}} titoli invariati: {{reason}}",
  "title.bulkQualityProfileSkippedOther":
    "La modifica non si applica a loro.",
  "title.bulkRemoveTags": "Rimuovi tag",
  "title.catalogFilters.themes": "Temi",
  "title.catalogFilters.selectThemes": "Seleziona temi...",
  "title.catalogFilters.userTags": "Tag",
  "title.catalogFilters.selectUserTags": "Seleziona tag...",
  "title.catalogFilters.incompleteFiles": "Mancanti o parziali",
  "title.catalogFilters.onDiskFiles": "Completi o da controllare",
  "title.catalogFilters.presenceMissing": "Mancante",
  "title.catalogFilters.presenceMissingHint": "Niente su disco.",
  "title.catalogFilters.presencePartial": "Parziale",
  "title.catalogFilters.presencePartialHint":
    "Alcuni file su disco e alcuni episodi monitorati andati in onda senza file. I film contengono un solo file, quindi non sono mai parziali.",
  "title.catalogFilters.presenceComplete": "Completo",
  "title.catalogFilters.presenceCompleteHint":
    "Tutto ciò che è monitorato è su disco: ogni episodio monitorato andato in onda ha un file, oppure il file del film è presente.",
  "title.catalogFilters.needsAttention": "Da controllare",
  "title.catalogFilters.needsAttentionHint":
    "Contiene un file la cui scansione non è riuscita o che richiede revisione, quindi qualcosa va controllato prima che sia utilizzabile.",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "Film della serie",
  "settings.lifecycleActionAddTags": "Aggiungi tag",
  "settings.lifecycleActionRemoveTags": "Rimuovi tag",
  "settings.lifecycleTemplateTaggedForRemovalTitle":
    "Contrassegnato per la rimozione",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Attenzione: questo modello elimina il titolo e i suoi file. Corrisponde a tutto ciò che porta il tag "remove", dopo una settimana di tolleranza, quindi aggiungere il tag a mano a un titolo è l\'unico innesco e rimuoverlo entro la settimana annulla l\'eliminazione. Definisci prima "remove" in Impostazioni > Tag.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Contrassegna per revisione",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Aggiunge il tag needs-review a tutto ciò che è stato importato più di un anno fa, così una persona può decidere cosa farne. Non viene eliminato nulla.",

  "mediaFile.allInfo": "Informazioni",
  "mediaFile.noAnalysis":
    "Nessuna analisi nativa ancora registrata per questo file.",
  "mediaInfo.sectionFile": "File",
  "mediaInfo.sectionVideo": "Video",
  "mediaInfo.sectionAudio": "Tracce audio",
  "mediaInfo.sectionSubtitles": "Tracce dei sottotitoli",
  "mediaInfo.sectionCaptions": "Servizi di sottotitoli CC",
  "mediaInfo.sectionRelease": "Release",
  "mediaInfo.sectionChapters": "Capitoli",
  "mediaInfo.sectionAttachments": "Allegati",
  "mediaInfo.path": "Percorso",
  "mediaInfo.size": "Dimensione",
  "mediaInfo.container": "Contenitore",
  "mediaInfo.duration": "Durata",
  "mediaInfo.chapterCount": "Capitoli",
  "mediaInfo.scanStatus": "Stato della scansione",
  "mediaInfo.role": "Ruolo",
  "mediaInfo.added": "Aggiunto",
  "mediaInfo.originalPath": "Percorso originale",
  "mediaInfo.releaseHash": "Hash della release",
  "mediaInfo.resolution": "Risoluzione",
  "mediaInfo.videoCodec": "Codec",
  "mediaInfo.profile": "Profilo",
  "mediaInfo.bitDepth": "Profondità di bit",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Frequenza dei fotogrammi",
  "mediaInfo.videoBitrate": "Bitrate video",
  "mediaInfo.pixelFormat": "Formato dei pixel",
  "mediaInfo.fieldOrder": "Ordine dei campi",
  "mediaInfo.aspectRatio": "Rapporto d'aspetto",
  "mediaInfo.rotation": "Rotazione",
  "mediaInfo.color": "Primari colore / trasferimento / matrice",
  "mediaInfo.contentLight": "Luminosità del contenuto MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Luminanza del display di mastering",
  "mediaInfo.dolbyVision": "Profilo Dolby Vision",
  "mediaInfo.sceneName": "Nome scene",
  "mediaInfo.releaseGroup": "Gruppo di release",
  "mediaInfo.sourceType": "Sorgente",
  "mediaInfo.parsedResolution": "Risoluzione rilevata",
  "mediaInfo.parsedVideoCodec": "Codec video rilevato",
  "mediaInfo.parsedAudioCodec": "Codec audio rilevato",
  "mediaInfo.edition": "Edizione",
  "mediaInfo.indexer": "Indexer",
  "mediaInfo.grabbedTitle": "Release acquisita",
  "mediaInfo.grabbedAt": "Acquisita il",
  "mediaInfo.acquisitionScore": "Punteggio di acquisizione",
  "mediaInfo.sectionReleaseListing": "Annuncio della release",
  "mediaInfo.listingPublishedAt": "Pubblicata",
  "mediaInfo.listingAgeAtGrab": "Età all'acquisizione",
  "mediaInfo.listingAgeDay": "{{count}} giorno",
  "mediaInfo.listingAgeDays": "{{count}} giorni",
  "mediaInfo.listingThumbsUp": "Voti positivi",
  "mediaInfo.listingThumbsDown": "Voti negativi",
  "mediaInfo.listingPasswordProtected": "Protetta da password",
  "mediaInfo.listingIndexerLanguages": "Lingue dell'indexer",
  "mediaInfo.listingCapturedAt": "Rilevato il",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Lingua",
  "mediaInfo.colCodec": "Codec",
  "mediaInfo.colProfile": "Profilo",
  "mediaInfo.colChannels": "Canali",
  "mediaInfo.colBitrate": "Bitrate",
  "mediaInfo.colSampleRate": "Frequenza di campionamento",
  "mediaInfo.colSampleDepth": "Profondità di campionamento",
  "mediaInfo.colRoles": "Ruoli",
  "mediaInfo.colName": "Nome",
  "mediaInfo.inferredLanguageFootnote":
    "Dedotto dal nome della traccia perché la traccia non ha un campo lingua.",
  "mediaInfo.colForced": "Forzato",
  "mediaInfo.colDefault": "Predefinito",
  "mediaInfo.colStart": "Inizio",
  "mediaInfo.colEnd": "Fine",
  "mediaInfo.colTitle": "Titolo",
  "mediaInfo.colType": "Tipo",
  "mediaInfo.colSize": "Dimensione",
  "mediaInfo.roleDefault": "Predefinita",
  "mediaInfo.roleForced": "Forzata",
  "mediaInfo.roleOriginal": "Originale",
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
  "lists.catalog.followed": "Seguite",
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
  "lists.syncState.waiting": "In attesa di sincronizzazione",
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
  "lists.reason.mediaTypeNotIncluded":
    "Questa lista non è impostata per conservare questo tipo di titolo.",
  "lists.reason.noRoute": "Nessuna libreria scelta per questo tipo di titolo.",
  "lists.reason.duplicateTarget":
    "Un'altra voce di questa lista è lo stesso titolo.",
  "lists.reason.specials":
    "Gli speciali non vengono conservati da questa lista.",
  "lists.reason.filler": "Escluso dall'impostazione sui filler.",
  "lists.reason.recap": "Escluso dall'impostazione sui riepiloghi.",
  "lists.reason.rating": "La sua valutazione è sotto il minimo.",
  "lists.reason.missingRating":
    "Non ha una valutazione da confrontare con il minimo.",
  "lists.reason.genre": "Ha un genere o un tema che questa lista esclude.",
  "lists.reason.missingGenre":
    "I suoi generi non sono ancora noti, quindi non può superare il filtro dei generi.",
  "lists.reason.adult": "È un titolo per adulti, che questa lista esclude.",
  "lists.reason.missingAdult":
    "Non è ancora noto se sia un titolo per adulti, quindi non può superare il filtro per adulti.",
  "lists.reason.releaseYear": "Il suo anno di uscita è fuori dall'intervallo.",
  "lists.reason.missingReleaseYear": "Il suo anno di uscita non è noto.",
  "lists.reason.format":
    "Il suo formato non è tra quelli che questa lista conserva.",
  "lists.reason.language":
    "La sua lingua originale non è tra quelle che questa lista conserva.",
  "lists.reason.missingLanguage": "La sua lingua originale non è nota.",
  "lists.reason.streamingService": "È su uno dei tuoi servizi di streaming.",
  "lists.reason.unreleased": "Non è ancora uscito.",
  "lists.reason.missingReleaseDate": "La sua data di uscita non è nota.",
  "lists.reason.directorCredit": "Non è un credito di regia.",
  "lists.reason.sequelWithoutBase":
    "È il seguito di un titolo che non è nella libreria.",
  "lists.reason.ambiguousSeriesMovie":
    "Potrebbe essere più di un film di una serie, quindi non è stato abbinato.",
  "lists.reason.notPermitted":
    "Il proprietario della lista non è autorizzato ad aggiungerlo o richiederlo.",
  "lists.reason.refused": "L'aggiunta è stata rifiutata.",
  "lists.reason.notFound": "Non è stato trovato quando è stato aggiunto.",
  "lists.reason.actionFailed":
    "L'aggiunta non è riuscita. La prossima sincronizzazione riproverà.",
  "lists.reason.requestRejected": "La richiesta è stata rifiutata.",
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
  "lists.filter.ratings": "Valutazioni",
  "lists.filter.all": "Tutte",
  "lists.filter.any": "Almeno una",
  "lists.filter.match": "Rispetta i minimi di valutazione",
  "lists.filter.canonical": "Generi/temi esclusi",
  "lists.filter.searchCanonical": "Cerca generi e temi…",
  "lists.filter.vocabularyError": "Generi e temi canonici non disponibili.",
  "lists.filter.retry": "Riprova",
  "lists.filter.unavailable": "Non disponibile: {{label}}",
  "lists.filter.unresolved": "Da correggere: {{label}}",
  "lists.filter.excludeAdult": "Escludi i titoli per adulti",
  "lists.filter.excludeAdultHelp":
    "Esclude i titoli contrassegnati come per adulti. Un titolo i cui dettagli non sono ancora noti resta escluso finché non lo diventano.",
  "title.tagsCreateSelect": "Crea “{{label}}” e seleziona",
  "title.tagsSearch": "Cerca o crea un tag…",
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
  "lists.detail.olderRuns": "Mostra sincronizzazioni precedenti",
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
  "lists.refusal.alreadyFollowed": "Questa lista è già seguita.",
  "lists.refusal.sourceRequired":
    "Scegli un provider e una lista, oppure incolla un link.",
  "lists.refusal.linkNotRecognized":
    "Quel link non è una lista che Scryer può seguire.",
  "lists.refusal.providerNotInstalled":
    "Quel provider di liste non è installato.",
  "lists.refusal.providerUnavailable":
    "Quel provider di liste non è disponibile al momento.",
  "lists.refusal.sourceNotOffered": "Quel provider non offre questa lista.",
  "lists.refusal.chartUnavailable": "Quella classifica non è più disponibile.",
  "lists.refusal.memberAccountOnly":
    "Quella lista richiede l'account personale di un membro e non può essere seguita per tutti.",
  "lists.refusal.modeNotAllowed":
    "Quell'azione non è disponibile per questo tipo di lista.",
  "lists.refusal.kindsRequired": "Scegli almeno un tipo di titolo.",
  "lists.refusal.routeLibraryRequired":
    "Scegli una libreria per ogni tipo di titolo.",
  "lists.refusal.routeLibraryNotFound": "Una libreria scelta non esiste più.",
  "lists.exclusions.addHeading": "Escludi un titolo",
  "lists.exclusions.titleLabel": "Titolo",
  "lists.exclusions.titlePlaceholder": "Cerca un titolo",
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
  "lists.exclusions.bulkDeleteNoIds":
    "{{count}} dei titoli rimossi non hanno ID esterni da escludere dalle liste.",
  "lists.exclusions.bulkDeleteFailed":
    "L'esclusione dalle liste di {{count}} dei titoli rimossi non è riuscita. Aggiungi queste esclusioni nella pagina Liste.",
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
  "settings.refLifecycleFactsListsEnabledIds":
    "Identificatori delle liste attive, pubbliche o personali, che contengono ancora il soggetto",
  "settings.refLifecycleFactsListsPublicCount":
    "Quante liste pubbliche contengono ancora il soggetto",
  "settings.refLifecycleFactsListsPersonalCount":
    "Quante liste personali contengono ancora il soggetto",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Quando una lista che contiene ancora il soggetto lo ha incluso per la prima volta",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Quando una lista che contiene ancora il soggetto lo ha incluso l'ultima volta",
  "settings.refLifecycleFactsListsDaysOnList":
    "Giorni interi da quando una lista che contiene ancora il soggetto lo ha incluso per la prima volta",
  "settings.refLifecycleFactsListsBestRank":
    "La posizione migliore (più bassa) che gli assegna una lista che contiene ancora il soggetto",
  "settings.refLifecycleFactsListsOnLeave":
    "Cosa fanno le liste attive che contengono il soggetto quando lo rimuovono",
  "settings.refLifecycleFactsListsLeftHandled":
    "Se per ogni uscita da una lista è stata applicata l'azione di uscita",
  "settings.refLifecycleFactsListsMembershipStates":
    "Stati del soggetto nelle liste che lo contengono ancora",
  "settings.refLifecycleFactsRequestOrigin":
    "Da dove proviene la richiesta che ha creato il titolo",
  "settings.refLifecycleFactsRequestListName":
    "La lista pubblica che ha richiesto il titolo",
  "settings.refLifecycleObsStatus":
    "known, absent o unknown. absent significa che la fonte ha risposto e non c'è alcun valore; unknown significa che Scryer non è riuscito a saperlo. Verificalo prima di leggere value: un dato sconosciuto non viene mai convertito in false, 0 o stringa vuota.",
  "settings.refLifecycleSectionObservations":
    "— Gli stessi dati come involucri completi, per le regole che devono distinguere absent da unknown o leggere il motivo. Leggere un dato qui lo esclude dalla messa in attesa automatica: ti assumi la responsabilità della risposta a tre valori.",
  "settings.refLifecycleSectionObsFiles":
    "— Una voce per file in input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Quando il valore è stato osservato, se la fonte ha registrato un orario",
  "settings.refLifecycleObsReason":
    "Codice macchina stabile che spiega perché il dato è sconosciuto, o perché un dato assente non ha valore",
  "settings.refLifecycleFactsMonitoredValue":
    "Vero quando il soggetto è monitorato",
  "settings.refLifecycleFactsTagsValue":
    "Nomi dei tag definiti dall'utente in minuscolo, dal registro dei tag dell'amministratore; mai le voci riservate scryer: delle impostazioni",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Identificatore del profilo qualità assegnato",
  "settings.refLifecycleFactsAddedAtValue":
    "Marca temporale RFC3339 dell'aggiunta del soggetto",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Identificatore dell'utente che ha aggiunto il soggetto; il motivo è title_added_by_system quando non è stato nessuno",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Nome utente di quell'utente; unknown con motivo user_not_found quando l'account non esiste più",
  "settings.refLifecycleFactsRequestedValue":
    "Vero quando almeno una richiesta di media ha creato il soggetto; altrimenti falso confermato",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Identificatori dei richiedenti, senza duplicati; una lista vuota quando il soggetto non è stato richiesto",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Nomi utente dei richiedenti; unknown con motivo user_not_found quando uno di quegli account non esiste più",
  "settings.refLifecycleFactsRequestedAtValue":
    "Orario RFC 3339 della richiesta più vecchia che ha creato il titolo; absent con motivo title_not_requested quando nessuna richiesta lo ha creato",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "Marca temporale RFC3339 della prima importazione",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Sempre unknown con motivo not_yet_collected: Scryer non registra ancora gli aggiornamenti, quindi una regola che lo legge viene messa in attesa",
  "settings.refLifecycleFactsHasFileValue":
    "Vero quando almeno un file è su disco",
  "settings.refLifecycleFactsFileCountValue": "Numero di file su disco",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Dimensione complessiva di quei file in byte",
  "settings.refLifecycleFactsFilesValue":
    "Una voce per file; vedi input.observations.files.value[] qui sotto",
  "settings.refLifecycleFactsEpisodeCountValue":
    "Numero di episodi nell'ambito",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Numero di quegli episodi che hanno un file",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Numero di quegli episodi che sono monitorati",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Numero di quegli episodi lasciati non monitorati dalla regola su filler o riepiloghi; sempre 0 per un titolo che non è anime",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "La posizione 1 è l'episodio non speciale, andato in onda, scaricato e idoneo più recente. A parità di data di messa in onda si usano i numeri di stagione ed episodio, poi gli ID stabili.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "La posizione 1 è la stagione con l'episodio non speciale, andato in onda, scaricato e idoneo più recente. I file protetti occupano comunque una posizione.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Sempre unknown con motivo not_yet_collected: lo stato dei download non viene ancora letto, quindi una regola che lo legge viene messa in attesa",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Identificatori di tutti quelli che lo hanno riprodotto, ordinati e senza duplicati; una lista vuota significa che nessuno lo ha fatto. Per una stagione o una serie, una persona conta solo dopo aver guardato ogni episodio andato in onda, compresi i file mancanti. Gli episodi futuri sono esclusi; una cronologia degli episodi mancante o date di messa in onda non risolte sono sconosciute. I dati di visione sono sconosciuti quando non è collegato alcun media server (no_media_server_connection), quando una connessione non si è mai sincronizzata correttamente (signal_sync_never_succeeded), quando l'ultima sincronizzazione riuscita è più vecchia di 48 ore (signals_stale), quando nessuno ha un account media server collegato e verificato (no_linked_participants), quando esistono account collegati ma nessuna sincronizzazione li ha ancora letti (participants_not_yet_swept) e quando una riproduzione non può essere attribuita a un utente Scryer (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Nomi utente di watched_by_user_ids, nello stesso ordine; unknown ogni volta che lo sono quegli id, e unknown con motivo user_not_found quando uno di quegli account non esiste più",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Una voce per utente in watched_by_user_ids, nello stesso ordine, aggregata su ogni media server osservato; unknown ogni volta che lo è watched_by_usernames",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "Marca temporale RFC3339 della riproduzione più recente; absent con motivo never_watched quando nessuno lo ha riprodotto, e unknown con motivo play_time_missing quando una riproduzione non ha un orario registrato",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "Vero quando almeno un richiedente lo ha riprodotto; falso noto per una stagione o serie senza episodi andati in onda; absent con motivo title_not_requested quando nessuno ha richiesto il soggetto, e unknown con motivo requester_not_linked quando un richiedente non ha un account media server collegato, o requester_not_yet_swept quando l'account collegato di un richiedente non è ancora stato letto da una sincronizzazione",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "Vero quando tutti i richiedenti lo hanno riprodotto; falso noto per una stagione o serie senza episodi andati in onda; absent con motivo title_not_requested quando nessuno ha richiesto il soggetto, e unknown con motivo requester_not_linked quando un richiedente non ha un account media server collegato, o requester_not_yet_swept quando l'account collegato di un richiedente non è ancora stato letto da una sincronizzazione",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none quando per il soggetto non è mai stata scritta una concessione di richiesta, dormant quando una concessione attende la prima importazione, active mentre una concessione è in corso ed expired quando tutte le concessioni sono scadute. Una concessione rilasciata o convertita viene ritirata anziché consumata, quindi non rende lo stato expired. La scadenza è misurata rispetto all'orario di valutazione, quindi una concessione risulta scaduta nel momento in cui la sua finestra si chiude.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "Marca temporale RFC3339 della scadenza più lontana tra le concessioni attive; absent con motivo no_live_lease quando nulla trattiene il soggetto",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Numero di concessioni che trattengono ancora il soggetto, comprese quelle dormienti",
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
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Identificatori delle liste, ordinati; mai il nome di una lista",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Numero di liste pubbliche, attive o in pausa",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Numero di liste personali, attive o in pausa",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "Marca temporale RFC3339; absent con motivo not_on_a_list quando nessuna lista contiene il soggetto",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "Marca temporale RFC3339; absent con motivo not_on_a_list quando nessuna lista contiene il soggetto",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Giorni interi fino all'orario di valutazione; absent con motivo not_on_a_list quando nessuna lista contiene il soggetto",
  "settings.refLifecycleFactsListsBestRankValue":
    "Numero di posizione; absent con motivo no_list_rank quando nessuna lista che contiene il soggetto gli assegna una posizione",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Valori ordinati tra keep, log, unmonitor e tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "Vero quando ogni uscita è stata gestita; absent con motivo no_list_left quando nessuna lista ha rimosso il soggetto",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Stati ordinati come in_library, added, requested o held",
  "settings.refLifecycleFactsRequestOriginValue":
    "Uno tra manual, public_list o personal_list; absent con motivo title_not_requested quando nessuna richiesta ha creato il titolo",
  "settings.refLifecycleFactsRequestListNameValue":
    "Nome di quella lista pubblica; absent con motivo no_public_request_list per le richieste manuali e da liste personali, perché una lista personale non viene mai nominata",
  "settings.refLifecycleSectionFiles":
    "— Una voce per file in input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Dimensione del file in byte",
  "settings.refLifecycleFileQuality":
    "Qualità rilevata del file (per esempio 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Codec video del file (per esempio H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "Vero quando i metadati multimediali dichiarano video 3D. Falso significa non rilevato, compresi i file non ancora analizzati.",
  "settings.refLifecycleFileVideoWidth": "Larghezza video in pixel",
  "settings.refLifecycleFileVideoHeight": "Altezza video in pixel",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Durata in minuti, come fornita dal provider di metadati",
  "settings.refLifecycleFactsOriginalLanguage": "Lingua originale del titolo",
  "settings.refLifecycleFactsSeriesStatus":
    "Stato di una serie come fornito dal provider di metadati, ad esempio continuing o ended",
  "settings.refLifecycleFactsFirstAired":
    "Data della prima messa in onda della serie (YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Rete che trasmette la serie",
  "settings.refLifecycleFactsStudio": "Studio che ha prodotto il titolo",
  "settings.refLifecycleFactsCountry": "Paese d'origine",
  "settings.refLifecycleFactsPopularity":
    "Punteggio di popolarità del provider di metadati",
  "settings.refLifecycleFactsReleaseDate":
    "Data di uscita di un film (YYYY-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Giorni interi dall'aggiunta del soggetto",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Flusso video più alto tra i file del soggetto, in pixel",
  "settings.refLifecycleFactsSeasonCount":
    "Numero di stagioni della serie, speciali esclusi",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Numero di episodi regolari della serie andati in onda",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Numero di episodi regolari della serie non ancora andati in onda",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Numero di episodi della serie andati in onda e monitorati senza file",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Episodi andati in onda con un file, come percentuale degli episodi andati in onda",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Numero dell'ultima stagione della serie",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Data di messa in onda dell'episodio della serie andato in onda più di recente (YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Data di messa in onda del prossimo episodio programmato della serie (YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres":
    "Nomi dei generi dai metadati salvati del titolo",
  "settings.refLifecycleFactsRating":
    "Il riepilogo della valutazione salvato del titolo",
  "settings.refLifecycleFactsRatings":
    "Ogni valutazione esterna alla base del riepilogo della valutazione",
  "settings.refLifecycleFactsPlayCountTotal":
    "Riproduzioni del soggetto da parte di ogni account su ogni media server attivo, sommate; non indica nessuno",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Utenti le cui liste da guardare contengono il titolo",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Nomi utente degli utenti le cui liste da guardare contengono il titolo",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Se la lista da guardare di qualche utente contiene il titolo",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Se la lista da guardare di uno dei richiedenti del titolo lo contiene",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Quando Scryer ha visto per la prima volta il titolo in una lista da guardare",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Provider le cui liste da guardare contengono ora il titolo",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Utenti che hanno contrassegnato il soggetto come preferito su Jellyfin o Emby",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Nomi utente degli utenti che hanno contrassegnato il soggetto come preferito su Jellyfin o Emby",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Se qualche utente ha contrassegnato il soggetto come preferito su Jellyfin o Emby",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Se uno dei richiedenti del titolo ha contrassegnato il soggetto come preferito su Jellyfin o Emby",
  "settings.refLifecycleFactsSeasonProgress":
    "Una voce per stagione nell'ambito con l'avanzamento dei suoi spettatori, speciali esclusi",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Stagione dell'episodio più avanzato che uno dei richiedenti del titolo ha riprodotto o sta riproducendo",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Numero dell'episodio più avanzato che uno dei richiedenti del titolo ha riprodotto o sta riproducendo, all'interno della sua stagione",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Quota degli episodi andati in onda di quella stagione più avanzata che il richiedente ha riprodotto, da 0 a 100; sconosciuta quando la stagione ha un episodio di cui non si può stabilire la messa in onda",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Stagione dell'episodio che un richiedente ha riprodotto o sta riproducendo più di recente",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Numero dell'episodio che un richiedente ha riprodotto o sta riproducendo più di recente, all'interno della sua stagione",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Una voce per ogni utente collegato che ha riprodotto un episodio nell'ambito, con il suo avanzamento",
  "settings.refLifecycleFileAudioCodec":
    "Codec audio del flusso audio principale del file",
  "settings.refLifecycleFileAudioChannels": "Numero di canali audio",
  "settings.refLifecycleFileAudioBitrateKbps": "Bitrate audio in kbps",
  "settings.refLifecycleFileVideoBitrateKbps": "Bitrate video in kbps",
  "settings.refLifecycleFileVideoBitDepth": "Profondità di bit video",
  "settings.refLifecycleFileVideoHdrFormat":
    "Formato HDR del video, come HDR10 o Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— Una voce per valutazione esterna in input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— Una voce per valutazione esterna in input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— Una voce per spettatore in input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— Una voce per spettatore in input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID dell'utente Scryer.",
  "settings.refLifecycleWatcherUsername": "Nome utente dell'utente Scryer",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Quando ha riprodotto il soggetto l'ultima volta; null quando una delle sue riproduzioni non ha un orario",
  "settings.refLifecycleWatcherPlayCount":
    "Quante volte ha riprodotto il soggetto, sommate su tutti i media server",
  "settings.refLifecycleSectionSeasonProgress":
    "— Una voce per stagione in input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— Una voce per stagione in input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— Una voce per spettatore in input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— Una voce per spettatore in input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "Il numero della stagione",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Episodi della stagione andati in onda; null quando uno dei suoi episodi ha una messa in onda non determinabile",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "Il massimo di episodi andati in onda della stagione riprodotti da un singolo richiedente; null quando nessuno ha richiesto il titolo o il conteggio degli episodi andati in onda è null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "L'episodio più alto della stagione che un richiedente ha riprodotto o sta riproducendo, qualunque sia la sua data di messa in onda; null quando nessuno lo ha fatto",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Episodi andati in onda della stagione riprodotti da un qualsiasi utente collegato; null quando il conteggio degli episodi andati in onda è null",
  "settings.refLifecycleWatchProgressUserId": "ID dell'utente Scryer.",
  "settings.refLifecycleWatchProgressUsername":
    "Nome utente dell'utente Scryer",
  "settings.refLifecycleWatchProgressIsRequester":
    "Se l'utente ha richiesto il titolo",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Episodi nell'ambito riprodotti dall'utente, andati in onda o no",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Stagione dell'episodio più avanzato che l'utente ha riprodotto o sta riproducendo",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Numero dell'episodio più avanzato che l'utente ha riprodotto o sta riproducendo, all'interno della sua stagione",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Stagione della riproduzione più recente dell'utente, compreso un episodio in riproduzione; null quando una delle sue riproduzioni non ha un orario",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Numero di episodio della riproduzione più recente dell'utente, compreso un episodio in riproduzione; null quando una delle sue riproduzioni non ha un orario",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Quando l'utente ha riprodotto l'ultima volta un episodio nell'ambito, o è stato visto riprodurne uno; null quando una delle sue riproduzioni non ha un orario",
  "settings.refLifecycleRatingSource": "Fonte della valutazione",
  "settings.refLifecycleRatingValue":
    "La valutazione sulla scala propria della fonte, quando la fonte ne fornisce una",
  "settings.refLifecycleRatingNormalized":
    "La valutazione sulla scala comune di Scryer, confrontabile tra le fonti",
  "settings.refLifecycleRatingVotes":
    "Numero di voti alla base della valutazione, quando la fonte lo fornisce",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Durata in minuti; absent quando il provider di metadati non ha fornito un valore",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Lingua originale; absent quando il provider di metadati non ha fornito un valore",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Stato della serie come fornito dal provider; absent per un film o quando il provider non ha fornito un valore",
  "settings.refLifecycleFactsFirstAiredValue":
    "Data della prima messa in onda (YYYY-MM-DD), una data e non una marca temporale; absent per un film o quando il provider non ha fornito un valore",
  "settings.refLifecycleFactsNetworkValue":
    "Nome della rete; absent quando il provider non ha fornito un valore",
  "settings.refLifecycleFactsStudioValue":
    "Nome dello studio; absent quando il provider non ha fornito un valore",
  "settings.refLifecycleFactsCountryValue":
    "Paese d'origine; absent quando il provider non ha fornito un valore",
  "settings.refLifecycleFactsPopularityValue":
    "Punteggio di popolarità; absent quando il provider non ha fornito un valore",
  "settings.refLifecycleFactsReleaseDateValue":
    "Data di uscita (YYYY-MM-DD): la prima data di uscita che Scryer conosce per il film, di qualsiasi tipo e mercato. Absent per una serie o quando le date di uscita recuperate non ne contengono; unknown con motivo not_yet_collected finché il film non ha una data e le sue date di uscita non sono state recuperate",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Giorni interi dall'aggiunta del soggetto, contati rispetto all'orologio della valutazione",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Altezza in pixel del flusso video più alto tra i file; absent quando nessun file la riporta. Unknown con motivo not_yet_collected finché ogni file del titolo non ha una scansione completata, compreso un file la cui scansione non è riuscita o richiede revisione",
  "settings.refLifecycleFactsSeasonCountValue":
    "Stagioni nell'elenco completo degli episodi della serie, speciali esclusi, qualunque sia il soggetto; absent per i film, unknown con motivo episode_store_unreadable quando l'archivio degli episodi non può essere letto, e con motivo episode_list_empty quando la serie non ha ancora episodi regolari salvati",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Episodi regolari con data di messa in onda pari o precedente al giorno della valutazione; un episodio senza data di messa in onda conta come non andato in onda. Absent per i film, unknown con motivo episode_store_unreadable quando l'archivio degli episodi non può essere letto, e con motivo episode_list_empty quando la serie non ha ancora episodi regolari salvati",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Episodi regolari senza data di messa in onda o con una data successiva al giorno della valutazione; absent per i film, unknown con motivo episode_store_unreadable quando l'archivio degli episodi non può essere letto, e con motivo episode_list_empty quando la serie non ha ancora episodi regolari salvati",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Episodi regolari andati in onda, monitorati e senza file; absent per i film, unknown con motivo episode_store_unreadable quando l'archivio degli episodi non può essere letto, e con motivo episode_list_empty quando la serie non ha ancora episodi regolari salvati",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Percentuale degli episodi andati in onda che hanno un file; absent con motivo no_aired_episode quando nulla è andato in onda, unknown con motivo episode_store_unreadable quando l'archivio degli episodi non può essere letto, e con motivo episode_list_empty quando la serie non ha ancora episodi regolari salvati",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Numero di stagione regolare più alto; absent per i film o per una serie senza stagioni, unknown con motivo episode_store_unreadable quando l'archivio degli episodi non può essere letto, e con motivo episode_list_empty quando la serie non ha ancora episodi regolari salvati",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Data di messa in onda (YYYY-MM-DD) dell'episodio regolare andato in onda più di recente; absent con motivo no_aired_episode quando nulla è andato in onda, unknown con motivo episode_store_unreadable quando l'archivio degli episodi non può essere letto, e con motivo episode_list_empty quando la serie non ha ancora episodi regolari salvati",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Prima data di messa in onda (YYYY-MM-DD) dopo il giorno della valutazione; absent con motivo no_scheduled_episode quando nessun episodio è programmato, unknown con motivo episode_store_unreadable quando l'archivio degli episodi non può essere letto, e con motivo episode_list_empty quando la serie non ha ancora episodi regolari salvati",
  "settings.refLifecycleFactsGenresValue":
    "Nomi dei generi; unknown con motivo metadata_unreadable quando i metadati salvati non possono essere letti",
  "settings.refLifecycleFactsRatingValue":
    "Riepilogo della valutazione; absent quando nessuna fonte ha valutato il titolo, unknown con motivo metadata_unreadable quando l'archivio delle valutazioni non può essere letto",
  "settings.refLifecycleFactsRatingsValue":
    "Una voce per valutazione esterna; unknown con motivo metadata_unreadable quando l'archivio delle valutazioni non può essere letto",
  "settings.refLifecycleFactsAgeRating":
    "Età minima dalle classificazioni dei contenuti salvate del titolo",
  "settings.refLifecycleFactsCertifications":
    "Ogni certificazione nelle classificazioni dei contenuti salvate del titolo; vedi input.facts.certifications[] qui sotto",
  "settings.refLifecycleFactsCertificationLabel":
    "Etichetta della certificazione statunitense (per esempio G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Quell'etichetta come numero, dalla più bassa, così le regole possono confrontare invece di elencare etichette",
  "settings.refLifecycleFactsAwardCount":
    "Quanti premi ha vinto il titolo, dai suoi metadati salvati",
  "settings.refLifecycleFactsAwards":
    "Ogni premio vinto dal titolo; vedi input.facts.awards[] qui sotto",
  "settings.refLifecycleFactsAgeRatingValue":
    "Età minima indicata dalle classificazioni dei contenuti salvate, prima quella statunitense; absent con motivo no_age_rating quando nessuna la indica, unknown con motivo metadata_not_stored finché i metadati del titolo non sono stati salvati da quando Scryer ha iniziato a conservarli, o di nuovo dopo un nuovo abbinamento, e con motivo metadata_unreadable quando l'archivio non può essere letto",
  "settings.refLifecycleFactsCertificationsValue":
    "Una voce per certificazione; absent con motivo no_certifications quando non ce ne sono, unknown con motivo metadata_not_stored finché i metadati del titolo non sono stati salvati da quando Scryer ha iniziato a conservarli, o di nuovo dopo un nuovo abbinamento, e con motivo metadata_unreadable quando l'archivio non può essere letto",
  "settings.refLifecycleFactsCertificationLabelValue":
    "L'etichetta della certificazione statunitense; absent con motivo no_us_certification quando non c'è, unknown con motivo metadata_not_stored finché i metadati del titolo non sono stati salvati da quando Scryer ha iniziato a conservarli, o di nuovo dopo un nuovo abbinamento, e con motivo metadata_unreadable quando l'archivio non può essere letto",
  "settings.refLifecycleFactsCertificationRankValue":
    "Quell'etichetta come numero, dalla più bassa; absent con motivo no_us_certification quando non c'è un'etichetta statunitense e unrankable_certification quando Scryer non la classifica, unknown con motivo metadata_not_stored finché i metadati del titolo non sono stati salvati da quando Scryer ha iniziato a conservarli, o di nuovo dopo un nuovo abbinamento, e con motivo metadata_unreadable quando l'archivio non può essere letto",
  "settings.refLifecycleFactsAwardCountValue":
    "Numero di premi vinti; uno zero noto quando non ne ha vinto nessuno, unknown con motivo metadata_not_stored finché i metadati del titolo non sono stati salvati da quando Scryer ha iniziato a conservarli, o di nuovo dopo un nuovo abbinamento, e con motivo metadata_unreadable quando l'archivio non può essere letto",
  "settings.refLifecycleFactsAwardsValue":
    "Una voce per premio vinto; una lista vuota nota quando non ne ha vinto nessuno, unknown con motivo metadata_not_stored finché i metadati del titolo non sono stati salvati da quando Scryer ha iniziato a conservarli, o di nuovo dopo un nuovo abbinamento, e con motivo metadata_unreadable quando l'archivio non può essere letto",
  "settings.refLifecycleSectionCertifications":
    "— Una voce per certificazione in input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— Una voce per certificazione in input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— Una voce per premio vinto in input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— Una voce per premio vinto in input.observations.awards.value",
  "settings.refLifecycleCertCountry":
    "Paese in cui è stata rilasciata la certificazione",
  "settings.refLifecycleCertValue":
    "La certificazione stessa (per esempio PG-13)",
  "settings.refLifecycleCertSource": "Da dove proviene la certificazione",
  "settings.refLifecycleAwardName": "Nome del premio",
  "settings.refLifecycleAwardId":
    "ID Wikidata del premio (per esempio Q102427)",
  "settings.refLifecycleAwardYear":
    "Anno in cui è stato vinto il premio, se noto",
  "settings.refLifecycleAwardRecipient":
    "Chi l'ha vinto: il titolo stesso o la persona che l'ha vinto per il titolo",
  "settings.refLifecycleAwardRecipientId": "ID Wikidata del vincitore",
  "settings.refLifecycleAwardGivenTo":
    "work quando l'ha vinto il titolo, person quando l'ha vinto una persona per il titolo",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Riproduzioni da parte di ogni account su ogni media server attivo, collegato o no a un utente Scryer, sommate. Unknown con motivo audience_not_read finché ogni account non è stato letto di recente, e con i consueti motivi dei dati di visione ogni volta che i dati di visione sono sconosciuti.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "ID degli utenti le cui liste da guardare contengono il titolo. Una lista da guardare è la watchlist Plex, Trakt, TMDb o MDBList dell'utente stesso, attiva e con accesso effettuato, la lista plan-to-watch di Simkl o MyAnimeList, o la lista planning di AniList. Unknown con motivo watchlist_not_synced finché una qualsiasi lista da guardare non si è mai sincronizzata, ha fallito l'ultima volta, è disattivata, è impostata per non sincronizzarsi o ha perso il suo account, e con motivo watchlist_stale finché una qualsiasi non si è sincronizzata di recente.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Nomi utente degli utenti le cui liste da guardare contengono il titolo; unknown con motivo user_not_found quando uno di loro non esiste più, e con motivo watchlist_not_synced o watchlist_stale finché una qualsiasi lista da guardare non si è sincronizzata di recente",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "Vero quando la lista da guardare di un qualsiasi utente contiene il titolo; unknown con motivo watchlist_not_synced o watchlist_stale finché una qualsiasi lista da guardare non si è sincronizzata di recente",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "Vero quando la lista da guardare di un richiedente contiene il titolo; absent con motivo title_not_requested quando nessuno lo ha richiesto, unknown con motivo watchlist_not_synced o watchlist_stale finché una qualsiasi lista da guardare non si è sincronizzata di recente",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Marca temporale RFC3339 di quando Scryer ha visto per la prima volta il titolo in una lista da guardare; absent con motivo not_on_a_watchlist quando nessuna lista da guardare lo contiene, unknown con motivo watchlist_not_synced o watchlist_stale finché una qualsiasi lista da guardare non si è sincronizzata di recente",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Provider le cui liste da guardare contengono ora il titolo; unknown con motivo watchlist_not_synced o watchlist_stale finché una qualsiasi lista da guardare non si è sincronizzata di recente",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "ID degli utenti che hanno contrassegnato il soggetto come preferito su un server Jellyfin o Emby attivo. Un titolo conta ogni suo preferito; un preferito di serie o stagione conta per ogni stagione ed episodio della serie; un preferito di episodio conta per quell'episodio, la sua stagione e la serie. Scryer non può leggere i preferiti di Plex: unknown con motivo favorites_unsupported quando ogni server attivo è Plex, e con motivo favorite_member_unobservable finché un utente collegato è visibile solo tramite Plex. Unknown con motivo favorites_member_not_read finché i preferiti di un utente collegato non hanno una lettura completa recente, e con motivo favorites_unreadable quando i preferiti salvati non possono essere letti. Dopo un aggiornamento i dati sui preferiti restano sconosciuti finché il primo passaggio non ha letto i preferiti.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Nomi utente degli utenti che hanno contrassegnato il soggetto come preferito, contati come per favorited_by_user_ids; unknown con motivo user_not_found quando uno di loro non esiste più, e per gli stessi motivi di favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "Vero quando un preferito letto da Jellyfin o Emby copre il soggetto, contato come per favorited_by_user_ids, che l'account sia o no collegato a un utente Scryer. Falso quando ogni account su ogni server Jellyfin ed Emby attivo ha avuto di recente una lettura completa dei preferiti e nessuno copre il soggetto. Unknown con motivo audience_favorites_not_read finché qualche account su un tale server non ha una lettura completa recente, con motivo audience_favorites_unsupported finché è attivo un server Plex, poiché gli account Plex potrebbero avere preferiti che Scryer non può leggere, e con motivo favorites_unsupported, favorite_member_unobservable o favorites_unreadable come per favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "Vero quando un richiedente ha contrassegnato il soggetto come preferito, contato come per favorited_by_user_ids; absent con motivo title_not_requested quando nessuno lo ha richiesto, unknown con motivo requester_not_linked quando un richiedente non ha un account media server collegato, con motivo favorites_member_not_read quando i preferiti di un richiedente non hanno una lettura completa recente, e con motivo favorites_unsupported, favorite_member_unobservable o favorites_unreadable come per favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Una voce per stagione nell'ambito, per numero di stagione. Un episodio riprodotto conta per l'avanzamento di uno spettatore qualunque sia la sua data di messa in onda; una stagione con un episodio la cui messa in onda non è determinabile ha conteggi di episodi andati in onda e guardati null. I dati dei richiedenti sono quelli del miglior singolo richiedente, e null quando nessuno ha richiesto il titolo. Unknown con motivo requester_not_linked o requester_not_yet_swept quando un richiedente non può essere osservato. Unknown finché i segnali di visione sono incompleti o non aggiornati, o finché un elemento riprodotto non ha un utente collegato; absent con motivo not_a_series per un film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "La stagione e l'episodio più alti che un qualsiasi richiedente ha riprodotto o sta riproducendo; rivedere un episodio precedente non li abbassa mai. Absent con motivo title_not_requested quando nessuno ha richiesto il titolo, e con motivo never_watched quando nessun richiedente ha riprodotto o sta riproducendo un episodio nell'ambito; unknown con motivo requester_not_linked o requester_not_yet_swept quando un richiedente non può essere osservato. Unknown finché i segnali di visione sono incompleti o non aggiornati, o finché un elemento riprodotto non ha un utente collegato; absent con motivo not_a_series per un film.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "Il numero dell'episodio più avanzato di requester_furthest_season_number, all'interno della sua stagione. Absent con motivo title_not_requested quando nessuno ha richiesto il titolo, e con motivo never_watched quando nessun richiedente ha riprodotto o sta riproducendo un episodio nell'ambito; unknown con motivo requester_not_linked o requester_not_yet_swept quando un richiedente non può essere osservato. Unknown finché i segnali di visione sono incompleti o non aggiornati, o finché un elemento riprodotto non ha un utente collegato; absent con motivo not_a_series per un film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "Gli episodi andati in onda della stagione più avanzata che il richiedente lì ha riprodotto, come percentuale degli episodi andati in onda della stagione. Un episodio in riproduzione sposta la stagione più avanzata ma conta come riprodotto solo dopo che un passaggio ha registrato la riproduzione. Unknown con motivo episode_air_date_unresolved quando quella stagione ha un episodio la cui messa in onda non è determinabile. Absent con motivo title_not_requested quando nessuno ha richiesto il titolo, e con motivo never_watched quando nessun richiedente ha riprodotto o sta riproducendo un episodio nell'ambito; unknown con motivo requester_not_linked o requester_not_yet_swept quando un richiedente non può essere osservato. Unknown finché i segnali di visione sono incompleti o non aggiornati, o finché un elemento riprodotto non ha un utente collegato; absent con motivo not_a_series per un film.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "La stagione della riproduzione più recente di un richiedente, compreso un episodio in riproduzione. Unknown con motivo episode_play_time_missing quando una delle sue riproduzioni non ha un orario. Absent con motivo title_not_requested quando nessuno ha richiesto il titolo, e con motivo never_watched quando nessun richiedente ha riprodotto o sta riproducendo un episodio nell'ambito; unknown con motivo requester_not_linked o requester_not_yet_swept quando un richiedente non può essere osservato. Unknown finché i segnali di visione sono incompleti o non aggiornati, o finché un elemento riprodotto non ha un utente collegato; absent con motivo not_a_series per un film.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "Il numero di episodio della riproduzione più recente di un richiedente, compreso un episodio in riproduzione, all'interno della sua stagione. Unknown con motivo episode_play_time_missing quando una delle sue riproduzioni non ha un orario. Absent con motivo title_not_requested quando nessuno ha richiesto il titolo, e con motivo never_watched quando nessun richiedente ha riprodotto o sta riproducendo un episodio nell'ambito; unknown con motivo requester_not_linked o requester_not_yet_swept quando un richiedente non può essere osservato. Unknown finché i segnali di visione sono incompleti o non aggiornati, o finché un elemento riprodotto non ha un utente collegato; absent con motivo not_a_series per un film.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Una voce per ogni utente collegato che ha riprodotto un episodio nell'ambito, per id utente. Unknown con motivo user_not_found quando uno di loro non esiste più. Unknown finché i segnali di visione sono incompleti o non aggiornati, o finché un elemento riprodotto non ha un utente collegato; absent con motivo not_a_series per un film.",
  "settings.refLifecycleFileAudioLanguages": "Lingue audio presenti nel file",
  "settings.refLifecycleFileSubtitleLanguages":
    "Lingue dei sottotitoli presenti nel file",
  "settings.refLifecycleFileAddedAt":
    "Marca temporale RFC3339 dell'aggiunta del file",
  "settings.refLifecycleFactsSeriesMovies":
    "Film collegati alla cronologia di questa serie, ciascuno con i propri tag. Presente solo per le serie: la chiave manca del tutto per un soggetto film, ed è vuota nota per una serie senza film collegati. add_tags e remove_tags non li scrivono mai; agiscono sul titolo del soggetto.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Una voce per film collegato; vedi input.observations.series_movies.value[] qui sotto",
  "settings.refLifecycleSectionSeriesMovies":
    "— Una voce per film collegato in input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— Una voce per film collegato in input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId":
    "Identificatore del collegamento serie-film",
  "settings.refLifecycleSeriesMovieName": "Titolo del film collegato",
  "settings.refLifecycleSeriesMovieYear":
    "Anno di uscita del film collegato, se noto",
  "settings.refLifecycleSeriesMovieMonitored":
    "Se l'acquisizione è attiva per questo film collegato",
  "settings.refLifecycleSeriesMovieHasFile":
    "Se questo film collegato ha un file su disco",
  "settings.refLifecycleSeriesMovieTags":
    "Tag definiti dall'utente su questo film collegato, dallo stesso registro dei tag dei titoli. Un film di una serie ha i propri tag; non eredita quelli della serie.",
  "settings.ruleBuilderModeLabel": "Editor",
  "settings.ruleBuilderModeSimple": "Semplice",
  "settings.ruleBuilderUnavailable":
    "Il sorgente di questa regola è stato modificato a mano o non proviene dal costruttore semplice, quindi può essere modificato solo come Rego.",
  "settings.ruleBuilderEditAsRego": "Modifica come Rego",
  "settings.ruleBuilderEditAsRegoTitle": "Modificare questa regola come Rego?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Una volta modificato il codice, la regola deve restare Avanzata e non può più essere aperta in Semplice, nemmeno dopo averla salvata.",
  "settings.ruleBuilderIncomplete":
    "Alcune scelte non sono complete. Correggi gli elementi segnalati nel costruttore, poi salva.",
  "settings.ruleBuilderConditions": "Condizioni",
  "settings.ruleBuilderJoinAll": "Tutte le condizioni corrispondono",
  "settings.ruleBuilderJoinAny": "Una qualsiasi condizione corrisponde",
  "settings.ruleBuilderAddCondition": "Aggiungi condizione",
  "settings.ruleBuilderActionSubject": "Agisce su",
  "settings.ruleBuilderAction": "Azione",
  "settings.ruleBuilderActionPlaceholder": "Scegli un'azione",
  "settings.ruleBuilderActionConditions": "Solo quando",
  "settings.ruleBuilderActionConditionsHelp":
    "Questa azione viene eseguita solo quando corrispondono anche queste, oltre alle condizioni della regola. Le altre azioni non sono interessate.",
  "settings.ruleBuilderAddActionCondition":
    "Aggiungi una condizione solo per questa azione",
  "settings.ruleBuilderAddAction": "Aggiungi azione",
  "settings.ruleBuilderProblemActionRequired": "Scegli un'azione.",
  "settings.ruleBuilderFact": "Dato",
  "settings.ruleBuilderFactPlaceholder": "Scegli un dato",
  "settings.ruleBuilderOperator": "Confronto",
  "settings.ruleBuilderValue": "Valore",
  "settings.ruleBuilderDays": "Giorni",
  "settings.lifecycleBuilderActionsHelp":
    "Le azioni vengono eseguite nell'ordine elencato. Le azioni che non possono essere combinate vengono disattivate quando ne viene scelta una in conflitto.",
  "settings.ruleBuilderOutputConflict":
    "Non può essere combinato con {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Scegli un profilo qualità",
  "settings.ruleBuilderUserPlaceholder": "Scegli un utente",
  "settings.ruleBuilderListPlaceholder": "Scegli una lista",
  "settings.lifecycleBuilderLibraryPlaceholder": "Scegli una libreria",
  "settings.lifecycleBuilderRootPlaceholder": "Scegli una cartella radice",
  "settings.ruleBuilderTagsPlaceholder": "Scegli i tag",
  "settings.ruleBuilderNoTags": "Nessun tag ancora creato.",
  "settings.ruleBuilderOpIsTrue": "è vero",
  "settings.ruleBuilderOpIsFalse": "è falso",
  "settings.ruleBuilderOpEquals": "è uguale a",
  "settings.ruleBuilderOpNotEquals": "è diverso da",
  "settings.ruleBuilderOpGreaterThan": "è maggiore di",
  "settings.ruleBuilderOpGreaterOrEqual": "è almeno",
  "settings.ruleBuilderOpLessThan": "è minore di",
  "settings.ruleBuilderOpLessOrEqual": "è al massimo",
  "settings.ruleBuilderOpContains": "contiene",
  "settings.ruleBuilderOpNotContains": "non contiene",
  "settings.ruleBuilderOpIsEmpty": "è vuoto",
  "settings.ruleBuilderOpIsNotEmpty": "non è vuoto",
  "settings.ruleBuilderOpMoreThanDaysAgo": "è di più di N giorni fa",
  "settings.ruleBuilderOpLessThanDaysAgo": "è di meno di N giorni fa",
  "settings.ruleBuilderOpHasValue": "ha un valore",
  "settings.ruleBuilderOpHasNoValue": "non ha un valore",
  "settings.ruleBuilderProblemNoConditions": "Aggiungi almeno una condizione.",
  "settings.ruleBuilderOpIsOneOf": "è uno tra",
  "settings.ruleBuilderOpIsNotOneOf": "non è uno tra",
  "settings.ruleBuilderOpContainsAny": "contiene uno qualsiasi tra",
  "settings.ruleBuilderOpContainsNone": "non contiene nessuno tra",
  "settings.ruleBuilderValues": "Valori",
  "settings.ruleBuilderValuesPerLine": "Un valore per riga",
  "settings.ruleBuilderProblemNoOutputs": "Scegli almeno un risultato.",
  "settings.ruleBuilderProblemFactRequired": "Scegli un dato.",
  "settings.ruleBuilderProblemFactUnknown":
    "Questo dato non è disponibile per questa regola.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Scegli un confronto per questo dato.",
  "settings.ruleBuilderProblemValueRequired": "Inserisci un valore.",
  "settings.ruleBuilderProblemValueNotNumber": "Inserisci un numero.",
  "settings.ruleBuilderProblemValueNotDays":
    "Inserisci un numero intero di giorni, fino a 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Questo valore contiene caratteri che una regola non può contenere.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Ogni voce può essere elencata una sola volta.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Questa opzione non è disponibile per questa regola.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Questa opzione non può essere combinata con un'altra opzione scelta.",
  "settings.ruleBuilderProblemOutputRequired": "Scegli uno tra: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Inserisci un numero intero.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Questo numero è fuori dall'intervallo consentito.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Scegli uno dei valori proposti.",
  "settings.ruleBuilderProblemValueInvalid":
    "Questo valore contiene caratteri non consentiti qui.",
  "settings.ruleBuilderProblemValueTooLong": "Questo valore è troppo lungo.",
  "settings.ruleBuilderProblemValueTooMany": "Questa lista ha troppe voci.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Questa regola indica un'opzione che questa versione non conosce.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Questa opzione richiede anche {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Non più proposto: {{values}}. La regola lo mantiene finché non ne scegli un altro.",
  "settings.ruleBuilderSchemaLoading":
    "Caricamento dell'editor semplice. Nel frattempo l'editor Rego funziona.",
  "settings.ruleBuilderSchemaFailed":
    "Impossibile caricare l'editor semplice. Modifica la regola come Rego o riapri la pagina per riprovare.",
  "settings.scoringBuilderOutputs": "Punteggio",
  "settings.scoringBuilderOutputsHelp":
    "Scegline uno: aggiungi punti al punteggio della release o blocca la release. Il codice dà il nome alla voce di punteggio nelle tracce delle decisioni.",
  "settings.scoringBuilderAdjustScore": "Modifica punteggio",
  "settings.scoringBuilderBlock": "Blocca release",
  "settings.scoringBuilderCode": "Codice",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Punti",
  "settings.requestBuilderOutputs": "Decisione e modifiche",
  "settings.requestBuilderOutputsHelp":
    "Scegli al massimo un voto: approva, rifiuta o metti in attesa di revisione. Una regola può anche cambiare ciò che un'approvazione scrive, aggiungere tag o inviare una notifica, con o senza voto. I codici motivo possono accompagnare uno qualsiasi di questi.",
  "settings.requestBuilderMonitorPlaceholder": "Scegli il monitoraggio",
  "settings.requestBuilderLanguagesPlaceholder": "Scegli le lingue",
  "settings.requestDeclaredActionsTitle": "Cosa può fare questa regola",
  "settings.requestDeclaredActionsNone": "Nulla di dichiarato",
  "settings.requestRuleWarningsTitle": "Avvisi",
  "settings.requestRuleWarningLocation": "Riga {{line}}, colonna {{column}}:",
  "settings.requestBuilderOriginManual": "Richiesto a mano",
  "settings.requestBuilderOriginPublicList": "Da una lista pubblica",
  "settings.requestBuilderOriginPersonalList": "Da una lista personale",
  "settings.lifecycleDeclaredActionsNone": "Nessuna azione",
  "settings.lifecycleDecidedActionsNone": "Nessuna azione",
  "settings.lifecycleRuleWarningsTitle": "Avvisi",
  "settings.lifecycleRuleWarningLocation": "Riga {{line}}, colonna {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Le azioni senza valore sono booleane: definiscile con if, e l'azione si applica quando il corpo è vero. Per il titolo: unmonitor, monitor, search, fetch_subtitles, delete_files e delete_title. Per una stagione di una serie: monitor_season, unmonitor_season, delete_season_files e fetch_season_subtitles. Per un episodio: monitor_episode, unmonitor_episode, delete_episode_files e fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Le azioni con un valore assegnano un letterale con :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season e notify_episode accettano una stringa; add_tags e remove_tags accettano una lista di stringhe. Una catena else può scegliere tra letterali; un valore calcolato viene rifiutato.",
  "settings.refLifecycleOutputHelpers":
    "Qualsiasi altro nome di regola è un tuo helper. Ha effetto solo quando lo usa un'azione, unknown o reasons.",
  "settings.refLifecycleActionsTitle": "Azioni",
  "settings.refLifecycleActionsOrder":
    "Scryer applica le azioni di un soggetto in questo ordine, qualunque sia l'ordine in cui il sorgente le elenca: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) restituisce i giorni interi tra una marca temporale RFC3339 e l'orario di valutazione, quindi days_since(input.facts.added_at) > 180 significa aggiunto più di 180 giorni fa.",
  "settings.refLifecycleActionsNotify":
    "notify invia il suo messaggio una sola volta, dopo che le altre azioni della regola hanno effettivamente cambiato qualcosa, o subito quando notify è l'unica azione della regola. Non viene inviato nulla se ogni azione era già applicata. Le anteprime e le simulazioni non lo inviano mai.",
  "settings.refLifecycleActionsConflicts":
    "Le azioni in conflitto vengono messe in attesa con un motivo invece di applicarne una. Questo vale per un singolo soggetto, come monitor con unmonitor o lo stesso tag sia aggiunto sia rimosso, e anche per un titolo rispetto alle sue stagioni o episodi e per una stagione rispetto ai suoi episodi, come monitorare una serie mentre si eliminano i file di una delle sue stagioni.",
  "settings.refLifecycleTagActionsTitle": "Azioni sui tag",
  "settings.refLifecycleTagActionsNote":
    "add_tags e remove_tags scrivono tag utente sul titolo corrispondente. Ogni etichetta deve esistere nel registro dei tag che un amministratore gestisce nelle Impostazioni, e le etichette vengono salvate in minuscolo: una regola che indica un tag eliminato in seguito viene messa in attesa con tag_not_defined invece di scriverlo.",
  "settings.refLifecycleTagOscillationNote":
    "Due regole che scrivono la modifica opposta per la stessa etichetta sullo stesso titolo mettono in attesa entrambi i candidati con tag_patch_conflict invece di lasciar vincere l'ultima eseguita. Una regola che aggiunge un'etichetta e un'altra che la rimuove in un'esecuzione successiva non vengono rilevate così: è un errore di scrittura che fa alternare il tag all'infinito, quindi limita l'ambito delle due in modo che non possano corrispondere entrambe.",
  "settings.lifecycleTemplateGallery": "Modelli iniziali",
  "settings.lifecycleTemplateApply": "Usa modello",
  "settings.lifecycleTemplateFacetMovie": "Film",
  "settings.lifecycleTemplateFacetShow": "Serie",
  "settings.lifecycleTemplateGraceBadge": "Tolleranza di {{count}} giorni",
  "settings.lifecycleTemplateNoGraceBadge": "Nessun periodo di tolleranza",
  "settings.lifecycleTemplateNeedsProfileBadge":
    "Indica un profilo di destinazione",
  "settings.lifecycleTemplateDeadWantedTitle": "Ricercati senza esito",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Titoli che monitori ancora e per cui non è mai arrivato alcun file. I dati sono valori semplici, quindi un titolo di cui Scryer non vede lo stato di monitoraggio o dei file viene messo in attesa invece di corrispondere. Dopo un periodo di tolleranza di 30 giorni l'ambito viene rimosso dal monitoraggio e ciò che è già su disco resta intatto.",
  "settings.lifecycleTemplateLibraryAgingTitle":
    "Invecchiamento della libreria",
  "settings.lifecycleTemplateLibraryAgingDescription":
    "Attenzione: questo modello elimina il titolo e i suoi file. Tutto ciò che ha un file scade a meno che non abbia il tag \"keep\". Prima viene applicato un periodo di tolleranza di 180 giorni, e sia gli interruttori dell'istanza sia l'attivazione di questa regola devono essere d'accordo prima che qualcosa venga rimosso.",
  "settings.lifecycleTemplateAddedLongAgoTitle":
    "Aggiunti più di 180 giorni fa",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Corrisponde ai titoli aggiunti più di 180 giorni fa. L'ambito viene rimosso dal monitoraggio e i file restano. Un titolo senza data di aggiunta registrata non corrisponde.",
  "settings.lifecycleTemplateOversizedTitle": "Release troppo grandi",
  "settings.lifecycleTemplateOversizedDescription":
    'Titoli i cui file superano in totale 40 GB. Sposta il titolo su un profilo qualità indicato e cerca di nuovo. Sostituisci il segnaposto "Compact 1080p" con uno dei tuoi profili prima di salvare.',
  "settings.lifecycleTemplateFourKPurgeTitle": "Rimozione del 4K",
  "settings.lifecycleTemplateFourKPurgeDescription":
    'Qualsiasi titolo con un file 2160p. Dopo un periodo di tolleranza di 7 giorni passa a un profilo qualità indicato e cerca di nuovo. Sostituisci il segnaposto "Compact 1080p" nel sorgente con uno dei tuoi profili prima di salvare.',
  "settings.lifecycleTemplateRequestedExpiryTitle":
    "Scadenza dei media richiesti",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    'Attenzione: questo modello elimina il titolo e i suoi file. I titoli arrivati da una richiesta scadono dopo 120 giorni a meno che non abbiano il tag "keep".',
  "settings.lifecycleTemplateDepartedRequesterTitle": "Richiedente andato via",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    'Attenzione: questo modello elimina il titolo e i suoi file. Corrisponde ai titoli richiesti da un utente specifico: sostituisci il segnaposto "departed-user" con il nome utente desiderato prima di salvare, altrimenti non corrisponderà a nulla.',
  "settings.lifecycleTemplateSystemAddedTitle":
    "Pulizia dei titoli aggiunti dal sistema",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Titoli scoperti da una scansione anziché aggiunti da una persona, e che hanno un file. Dopo 60 giorni l'ambito viene rimosso dal monitoraggio e i file restano dove sono.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Guardati da tutti quelli che li hanno chiesti",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Attenzione: questo modello elimina il titolo e i suoi file. Corrisponde ai film richiesti che tutti i loro richiedenti hanno ormai riprodotto, dopo un periodo di tolleranza di 30 giorni. Solo film: Scryer registra le riproduzioni per film e per episodio, mai per serie, quindi una serie viene messa in attesa invece di corrispondere. Viene messo in attesa anche quando un richiedente non ha un account media server collegato o l'ultima sincronizzazione dei segnali è più vecchia di 48 ore: un quadro di visione parziale non è una prova su cui basare un'eliminazione.",
  "settings.lifecycleTemplateExpiredLeasesTitle":
    "Concessioni di richiesta scadute",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Attenzione: questo modello elimina il titolo e i suoi file. Corrisponde ai titoli le cui concessioni di richiesta sono tutte scadute, dopo un periodo di tolleranza di 7 giorni. Una concessione non ancora iniziata, perché il titolo non è stato importato, non viene toccata, e lo stesso vale per un titolo che non ha mai avuto una concessione.",
  "settings.lifecycleTemplateNoProfileTitle": "Nessun profilo qualità",
  "settings.lifecycleTemplateNoProfileDescription":
    "Titoli senza profilo qualità assegnato. Aggiunge il tag needs-review così che una persona possa scegliere un profilo; nient'altro cambia.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Mantieni i 3 episodi scaricati più recenti",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Attenzione: questo modello a livello di episodio rimuove dal monitoraggio ed elimina gli episodi scaricati più vecchi dei tre più recenti per data di messa in onda. Speciali, episodi futuri, file mancanti e date non risolte non ricevono una posizione, quindi non corrispondono. Gli episodi protetti occupano comunque i posti dei tre più recenti.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Mantieni le 2 stagioni scaricate più recenti",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Attenzione: questo modello a livello di stagione rimuove dal monitoraggio ed elimina i file delle stagioni più vecchie delle due più recenti, in base all'episodio scaricato idoneo più recente di ogni stagione. Speciali, episodi futuri, file mancanti e date non risolte non ricevono una posizione; le stagioni protette occupano comunque i posti.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Uscito da tutte le liste",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Titoli rimossi da tutte le liste, pubbliche o personali, una volta gestita ogni uscita e quando l'ultima risale a più di 30 giorni fa. L'ambito viene rimosso dal monitoraggio e i file restano dove sono.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Aggiunti da una lista e mai guardati",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Aggiunge il tag needs-review ai titoli aggiunti da una lista più di 90 giorni fa che nessuno ha riprodotto. Viene messo in attesa ogni volta che il quadro di visione è incompleto. Non viene eliminato nulla.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Stagione successiva quando un richiedente è all'80%",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Monitora una stagione quando un richiedente ha raggiunto l'80% degli episodi andati in onda della stagione precedente, per esempio l'episodio 8 di 10, e ne avvia anche la ricerca. Ciò avviene entro circa 15 minuti da quando il richiedente inizia quell'episodio. Richiedi solo la prima stagione e ogni stagione successiva seguirà man mano che viene guardata. Una stagione che il richiedente ha già finito non viene toccata. Viene messo in attesa ogni volta che il quadro di visione è incompleto. Non viene eliminato nulla.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Per le serie aggiunte con il tipo di monitoraggio Episodio pilota. Quando uno spettatore inizia il pilota, il resto della stagione 1 viene monitorato, e ogni stagione successiva viene monitorata quando uno spettatore è a due episodi dalla fine della stagione precedente. Monitorare una stagione ne avvia anche la ricerca. Ciò avviene entro circa 15 minuti dall'inizio di quell'episodio. Una stagione che qualcuno ha già finito non viene toccata. Viene messo in attesa ogni volta che il quadro di visione è incompleto. Non viene eliminato nulla.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "Per le serie aggiunte con il tipo di monitoraggio Prima stagione. Ogni stagione successiva viene monitorata quando uno spettatore è a due episodi dalla fine della stagione precedente, e ne viene avviata anche la ricerca. Ciò avviene entro circa 15 minuti dall'inizio di quell'episodio. Una stagione già interamente monitorata, o che qualcuno ha già finito, non viene toccata. Viene messo in attesa ogni volta che il quadro di visione è incompleto. Non viene eliminato nulla.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Per le serie aggiunte con il tipo di monitoraggio Primo episodio di ogni stagione. Quando uno spettatore inizia il primo episodio di una stagione, il resto di quella stagione viene monitorato e ne viene avviata anche la ricerca. Ciò avviene entro circa 15 minuti dall'inizio di quell'episodio. Una stagione che qualcuno ha già finito non viene toccata. Viene messo in attesa ogni volta che il quadro di visione è incompleto. Non viene eliminato nulla.",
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
  "script.editor.jobNamePlaceholder": "es. Pulizia notturna",
  "script.editor.inline": "In linea",
  "script.editor.interpreter": "Interprete",
  "script.editor.interpreterHelp":
    "L'interprete che esegue lo script. Imposta i percorsi degli interpreti in Impostazioni > Script.",
  "script.editor.format": "Formatta l'indentazione",
  "script.editor.formatHelp":
    "Reindenta lo script secondo il linguaggio selezionato (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Spazio: suggerimenti · Tab: indenta · Shift+Alt+F: formatta l'indentazione",
  "script.editor.injectedVariable": "Variabile d'ambiente di Scryer",
  "script.editor.snippet": "Snippet del linguaggio",
  "script.editor.env.SCRYER_METADATA":
    "Metadati JSON che descrivono questa importazione o questo job pianificato. Leggili dall'ambiente e interpretali come JSON.",
  "script.editor.env.SCRYER_EVENT":
    "L'evento che ha avviato lo script: post_import o scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Percorso completo del file multimediale importato.",
  "script.editor.env.SCRYER_FACET":
    "La categoria di media del titolo importato: movie, series o anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Nome del titolo importato.",
  "script.editor.env.SCRYER_TITLE_ID":
    "Identificatore Scryer del titolo importato.",
  "script.editor.env.SCRYER_JOB_ID":
    "Identificatore Scryer del job pianificato.",
  "script.editor.env.SCRYER_JOB_NAME": "Nome del job pianificato.",
  "script.editor.env.SCRYER_RUN_ID":
    "Identificatore di questa esecuzione del job pianificato.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Come è stata avviata questa esecuzione del job, ad esempio manual, startup o schedule.",
  "script.editor.inlineHelp":
    "Lo script viene eseguito con il linguaggio selezionato sopra.",
  "script.editor.filePathHelp":
    "Percorso assoluto di uno script sull'host di Scryer.",
  "script.editor.selectFile": "Seleziona il file dello script",
  "script.editor.fileRequired": "Seleziona un file di script prima di salvare.",
  "script.editor.required": "Sono obbligatori un nome e uno script.",
  "script.editor.schedule": "Pianificazione",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Flusso di output",
  "script.output.filter.combined": "Combinato",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Esecuzione",
  "script.schedule.kind.manual": "Manuale",
  "script.schedule.kind.interval": "Intervallo",
  "script.schedule.kind.daily": "Giornaliera",
  "script.schedule.kind.weekly": "Settimanale",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Esegui anche all'avvio di Scryer",
  "script.schedule.manualHelp":
    "Il job viene eseguito solo quando scegli Esegui ora.",
  "script.schedule.every": "Ogni",
  "script.schedule.unit": "Unità",
  "script.schedule.unit.minutes": "Minuti",
  "script.schedule.unit.hours": "Ore",
  "script.schedule.unit.days": "Giorni",
  "script.schedule.minimumInterval": "L'intervallo minimo è di un minuto.",
  "script.schedule.time": "Ora",
  "script.schedule.days": "Giorni",
  "script.schedule.day.monday": "Lun",
  "script.schedule.day.tuesday": "Mar",
  "script.schedule.day.wednesday": "Mer",
  "script.schedule.day.thursday": "Gio",
  "script.schedule.day.friday": "Ven",
  "script.schedule.day.saturday": "Sab",
  "script.schedule.day.sunday": "Dom",
  "script.schedule.cronExpression": "Espressione cron",
  "script.schedule.cronHelp":
    "Cinque campi: minuto, ora, giorno del mese, mese, giorno della settimana.",
  "script.schedule.cronUnreadable":
    "Questa espressione non può essere descritta.",
  "script.schedule.invalid": "Pianificazione non valida",
  "script.schedule.nextRuns": "Prossime esecuzioni",
  "script.schedule.describe.everySeconds": "Ogni {{count}} secondi",
  "script.schedule.describe.everyMinute": "Ogni minuto",
  "script.schedule.describe.everyMinutes": "Ogni {{count}} minuti",
  "script.schedule.describe.everyHour": "Ogni ora",
  "script.schedule.describe.everyHours": "Ogni {{count}} ore",
  "script.schedule.describe.everyDay": "Ogni giorno",
  "script.schedule.describe.everyDays": "Ogni {{count}} giorni",
  "script.schedule.describe.daily": "Ogni giorno alle {{time}}",
  "script.schedule.describe.weekly": "{{days}} alle {{time}}",
  "settings.scriptInterpreters.title": "Interpreti degli script",
  "settings.scriptInterpreters.description":
    "Programmi che Scryer usa per eseguire gli script scritti in ogni linguaggio. Lascia un campo vuoto per usare il programma trovato nel PATH.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "L'immagine container di Scryer non include interpreti. Installa quelli che ti servono e indica qui i loro percorsi.",
  "settings.scriptInterpreters.powershellHelp":
    "Gli script PowerShell vengono eseguiti con pwsh, cioè PowerShell 7.",
  "settings.scriptInterpreters.saved": "Percorsi degli interpreti salvati",
  "lists.tab.personal": "Personali",
  "lists.accounts.heading": "I tuoi account",
  "lists.accounts.copy":
    "Collega un account per seguire le tue liste private e di titoli da guardare. Solo tu puoi vedere i tuoi account e le liste personali.",
  "lists.accounts.connect": "Collega",
  "lists.accounts.installProviders":
    "Installa e attiva qui sotto un provider di liste personali, poi collega qui il tuo account.",
  "lists.plugins.heading": "Plugin provider di liste",
  "lists.accounts.askForProviders":
    "Chiedi a un amministratore di installare e attivare un plugin provider di liste, così potrai collegare il tuo account e seguire liste private o liste da guardare.",
  "profile.listAccounts": "Account per liste personali",
  "profile.mediaServerAccounts": "Account dei media server",
  "lists.accounts.connected": "Collegato",
  "lists.accounts.reconnect": "Ricollega",
  "lists.accounts.connectAnother": "Collega un altro account",
  "lists.accounts.connectAnotherHint":
    "Il provider collega l'account con cui hai effettuato l'accesso lì. Per aggiungerne uno diverso, accedi con quell'account nella finestra del provider.",
  "lists.accounts.notConnected": "Non collegato",
  "lists.accounts.needsReconnect": "Da ricollegare",
  "lists.accounts.waiting":
    "Completa l’autorizzazione nella finestra del provider. L’approvazione viene verificata automaticamente.",
  "lists.accounts.key.checking": "Verifica della chiave con il provider…",
  "lists.accounts.key.where": "Dove trovarla",
  "lists.accounts.key.private":
    "La tua chiave è conservata cifrata su questo server, usata solo per le tue liste e non viene più mostrata.",
  "lists.accounts.key.replace":
    "Salvare una nuova chiave sostituisce quella conservata per questo account.",
  "lists.accounts.key.approval":
    "Dopo che la chiave è stata accettata, si apre una finestra del provider per approvare il collegamento.",
  "lists.accounts.key.missing": "Inserisci prima la tua chiave.",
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
  "pendingImports.reason.library_layout_choice_required":
    "Questi file potrebbero seguire sia le stagioni ufficiali sia quelle della community",
  "pendingImports.layoutChoice.official": "I file usano le stagioni ufficiali",
  "pendingImports.layoutChoice.community":
    "I file usano le stagioni della community",
  "pendingImports.layoutChoice.failed":
    "Impossibile salvare la numerazione della libreria.",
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
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Questa regola elimina ma non ha un limite di titoli per esecuzione, quindi le sue azioni non vengono eseguite. Continua a valutare e a mostrare anteprime; imposta un limite per farla agire.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Trattenuto: dall'ultima lettura dei preferiti, un account sul media server ha segnato come preferito questo elemento, oppure la serie o una stagione degli episodi controllati.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Trattenuto: prima dell'esecuzione dell'azione, la regola è stata disattivata, impostata in simulazione o disarmata, oppure il suo controllo di sicurezza si è chiuso.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Non eseguito: ricontrollato subito prima di agire, il titolo non corrisponde più alla regola.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Trattenuto: ricontrollata subito prima di agire, la regola non ha potuto decidere. Viene ricontrollato alla prossima esecuzione.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Trattenuto: il titolo ha un'acquisizione, un download o un'importazione in corso.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Trattenuto: Scryer non è riuscito a stabilire se il titolo ha un'acquisizione, un download o un'importazione in corso.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Trattenuto: una pulizia dello spazio di archiviazione sta eliminando file. L'azione attende che termini.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Trattenuto: questa azione non può essere eseguita su questo soggetto, ad esempio un'azione sull'intero titolo applicata a una stagione o a un episodio.",
  "settings.lifecycleExecutionReason.titleMissing":
    "Il titolo non è più nella libreria, quindi non è stato fatto nulla.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Trattenuto: i file del titolo sono in fase di spostamento o rinomina. L'azione viene eseguita al termine.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Trattenuto da un'esecuzione precedente che aveva esaurito i suoi passi di azione. Le esecuzioni non hanno più quel limite; l'azione viene eseguita alla prossima esecuzione.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Trattenuto: le eliminazioni sono fallite ripetutamente in questa esecuzione, quindi quelle rimanenti attendono la prossima.",
  "settings.lifecycleExecutionReason.actionSucceeded":
    "L'azione è stata completata.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Niente da cambiare: il titolo era già come l'azione lo avrebbe lasciato.",
  "settings.lifecycleExecutionReason.retryPending":
    "L'azione non è riuscita per un motivo che potrebbe risolversi. Verrà ritentata.",
  "settings.lifecycleExecutionReason.actionFailed":
    "L'azione non è riuscita e non verrà ritentata. La cronologia delle azioni contiene l'errore.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "L'azione si è interrotta prima di terminare, ad esempio al riavvio di Scryer. È stata rilasciata per essere eseguita di nuovo.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Trattenuto: alcuni file non possono essere assegnati agli episodi di questa stagione o di questo episodio, quindi eliminarli non è sicuro.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Trattenuto: il profilo qualità impostato da questa regola non indica più un unico profilo. È stato rinominato o rimosso, oppure due profili hanno lo stesso nome.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Trattenuto: le azioni decise per questo soggetto non possono essere eseguite insieme, ad esempio aggiungere e rimuovere lo stesso tag.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Trattenuto: ricontrollata subito prima di agire, la regola ora decide azioni diverse. La prossima valutazione sostituisce questo candidato.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Trattenuto: questo candidato contiene un'azione che il sorgente attuale della regola non dichiara più, quindi non viene mai eseguito.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Titoli per esecuzione",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "Il numero massimo di titoli su cui questa regola agisce in un'esecuzione. Una regola che elimina file o titoli richiede questo limite.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Nessun limite",
  "settings.lifecycleRuleLoadRefused":
    "Questa regola non può essere eseguita così come è salvata.",
  "settings.lifecycleSequenceStepMonitor": "Monitora",
  "settings.lifecycleSequenceStepFetchSubtitles": "Scarica sottotitoli",
  "settings.lifecycleSequenceStepMoveToLibrary": "Sposta nella libreria",
  "settings.lifecycleSequenceStepMoveToRoot": "Sposta nella cartella radice",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Notifica da regola del ciclo di vita",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Trattenuto: un tag scritto da questa regola non è più definito in Impostazioni › Tag.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Trattenuto: un'altra regola aggiungerebbe un tag che questa regola rimuove, o ne rimuoverebbe uno che aggiunge.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Trattenuto: un'altra regola ha appena fatto l'opposto sul monitoraggio di questo titolo.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Trattenuto: la regola ha deciso azioni che non possono essere eseguite insieme, quindi non è stato applicato nulla.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Trattenuto: la libreria indicata da questo spostamento non corrisponde più a un'unica libreria.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Trattenuto: la libreria indicata da questo spostamento contiene un altro tipo di titolo.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Trattenuto: la cartella radice indicata da questo spostamento non è una radice della libreria del titolo.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Trattenuto: lo spostamento è stato rifiutato o il suo piano non è più valido. I file restano dove sono e lo spostamento verrà ritentato.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Non eseguito: il profilo di qualità per cui è stato deciso non appartiene più al titolo. È stato rimosso o disattivato.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "I file di una stagione o di un episodio non possono essere eliminati per un profilo di qualità aggiunto. Si possono eliminare solo i file dell'intero titolo in quel profilo.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "Il piano di spostamento è cambiato prima che potesse iniziare. Verrà pianificato di nuovo al prossimo passaggio.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Alcuni file richiedono una decisione prima di poter essere spostati.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "La destinazione non ha spazio per questi file.",
  "error.ruleActionRequired":
    "Definisci almeno un'azione, ad esempio unmonitor, delete_files o add_tags, perché questa regola possa fare qualcosa.",
  "error.ruleActionHeadFunction":
    "Un'azione non può essere scritta come funzione. Scrivila invece come regola.",
  "error.ruleMixesReportAndRequestHeads":
    "Una regola decide richieste di media o segnalazioni di file difettosi, non entrambe. Sposta gli head delle segnalazioni (mark_bad, reject_report) in una regola a sé.",
  "error.ruleForeignDataReference":
    "Questa regola legge dati esterni al proprio pacchetto. Usa invece input.",
  "error.ruleWithTargetNotAllowed":
    'Questa regola non può sostituire {{path}} con "with". La sua decisione deve basarsi su ciò che Scryer ha osservato.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} ha un significato per Scryer e non può essere una funzione. Scrivilo invece come regola.",
  "error.ruleQualityProfileUnknown":
    "Nessun profilo qualità ha questo nome, quindi la regola non può applicarlo.",
  "error.ruleQualityProfileAmbiguous":
    "Più di un profilo qualità ha questo nome. Rinominane uno in modo che la regola indichi un unico profilo.",
  "error.ruleAddedQualityProfileUnknown":
    "Nessuna libreria a cui si applica questa regola aggiunge un profilo qualità con questo nome, quindi la regola non può disattivarlo.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Una libreria a cui si applica questa regola aggiunge più di un profilo qualità con questo nome. Rinominane uno affinché la regola indichi un solo profilo.",
  "error.ruleMonitorUnsupported":
    "Nessuna libreria a cui si applica questa regola accetta questo tipo di monitoraggio.",
  "error.ruleAudioLanguageUnknown": "Scryer non conosce questa lingua audio.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Imposta i titoli per esecuzione. Queste azioni della regola lo richiedono: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "La regola non definisce alcuna azione, quindi non potrebbe mai fare nulla.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "La libreria indicata da questo spostamento contiene un tipo di titolo diverso da quello delle librerie della regola.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "La libreria indicata da questo spostamento non esiste.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "La cartella radice indicata da questo spostamento non è una radice di libreria configurata.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "La regola non ha dato a questo soggetto né una decisione né un errore.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "Il profilo qualità impostato da questa regola non esiste.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "I titoli per esecuzione devono essere almeno 1.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Imposta i titoli per esecuzione: questa regola può eliminare.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Un altro salvataggio ha modificato prima questa regola. Non è stato salvato nulla; ricarica la regola e riprova.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Questa regola è stata salvata prima che le regole dichiarassero le proprie azioni, quindi non viene mai eseguita. Sostituisci il suo sorgente per eseguirla di nuovo.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Se qualcuno con un account su un media server collegato lo ha riprodotto, collegato a Scryer o no; non nomina nessuno",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Quando qualcuno con un account su un media server collegato lo ha riprodotto l'ultima volta",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True quando un qualsiasi account su un media server abilitato lo ha riprodotto, che l'account sia collegato o meno a un utente Scryer; per stagioni e serie conta qualsiasi episodio trasmesso. Sconosciuto con il motivo audience_not_read finché una sincronizzazione nelle ultime 48 ore non ha letto ogni account su ogni connessione abilitata, e con i soliti motivi ogni volta che i dati di visione sono sconosciuti.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Timestamp RFC3339 della riproduzione più recente da parte di qualsiasi account; assente con il motivo never_watched quando nessuno lo ha riprodotto, e sconosciuto con il motivo play_time_missing (episode_play_time_missing per stagioni e serie) quando una riproduzione non ha un orario registrato, o audience_not_read quando non tutti gli account sono stati letti",
  "settings.lifecyclePreviewFacts": "Dati letti dalla regola",
  "uiText.tables": "Tabelle",
  "uiText.table": "Tabella",
  "uiText.rows": "Righe",
  "uiText.restoreWarnings": "Avvisi del ripristino",
  "uiText.libraryTitle": "Titolo della libreria",
  "uiText.sizeGiBOptional": "Dimensione (GiB, facoltativa)",
  "uiText.inputsChangedResultIsStale":
    "Gli input sono cambiati; il risultato non è aggiornato.",
  "uiText.incompleteScoringPreview": "Anteprima del punteggio incompleta",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Questo risultato include errori di valutazione, quindi non può determinare l'ammissione al download.",
  "uiText.profile": "Profilo:",
  "uiText.context": "Contesto:",
  "uiText.tags": "Tag:",
  "uiText.evaluationErrors": "Errori di valutazione",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Crea una chiave API di integrazione in Weaver:",
  "uiText.openWeaverSecuritySettings":
    "apri le impostazioni di sicurezza di Weaver",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "completa l'URL di Weaver qui sopra per generare il link.",
  "uiText.discoveringProwlarrIndexers":
    "Individuazione degli indexer di Prowlarr…",
  "uiText.sponsor": "Sponsor",
  "uiText.social": "Social",
  "uiText.kbps": "kbps",
  "uiText.forced": "[Forzato]",
  "uiText.default": "[Predefinito]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Abbina i file a episodi o film della serie per",
  "uiText.openDownloadClientsSettings":
    "Apri le impostazioni dei client di download",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Questo download contiene archivi. Estraili prima di abbinare i file multimediali.",
  "uiText.extractArchivesPreview": "Estrai archivi e mostra anteprima",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "I file video di questo download non hanno un'estensione riconosciuta.",
  "uiText.queueing": "Accodamento...",
  "uiText.more": "altro",
  "uiText.noSubs": "Nessun sottotitolo",
  "uiText.mON": "Monitor.",
  "uiText.oAuthApplications": "Applicazioni OAuth",
  "uiText.jellyfinPluginOAuth": "OAuth del plugin Jellyfin",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Crea un client OAuth autonomo per il plugin Jellyfin. Non richiede una connessione a un media server Jellyfin né il collegamento di un account.",
  "uiText.oAuthClient": "Client OAuth:",
  "uiText.automaticAccountLinking": "Collegamento automatico dell'account:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "Il collegamento dell'account non può usare questo URL pubblico:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "Il plugin continua ad accedere; concede l'accesso alla libreria solo finché questo non viene corretto.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Più di un client OAuth è registrato come plugin Jellyfin. Eliminali tutti tranne uno prima che il plugin acceda.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Questo client non ha un URL di callback registrato. Modificalo per aggiungere il callback del plugin.",
  "uiText.publicJellyfinBaseURL": "URL base pubblico di Jellyfin",
  "uiText.createJellyfinPluginClient": "Crea il client del plugin Jellyfin",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Riconciliazione del client OAuth del plugin Jellyfin in sospeso",
  "uiText.retryClientList": "Ricarica l'elenco dei client",
  "uiText.managedApplications": "Applicazioni gestite",
  "uiText.managedByScryer": "Gestita da Scryer",
  "uiText.customApplications": "Applicazioni personalizzate",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Nessuna applicazione OAuth personalizzata registrata.",
  "uiText.displayName": "Nome visualizzato",
  "uiText.hTTPSCallbackURLs": "URL di callback HTTPS",
  "uiText.oneExactHTTPSURLPerLine": "Un URL HTTPS esatto per riga.",
  "uiText.multiFactorAuthentication": "Autenticazione a più fattori",
  "uiText.local": "· locale",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "L'utente Emby Connect selezionato deve essere un amministratore locale per la configurazione.",
  "uiText.embyConnectUsernameOrEmail": "Nome utente o email di Emby Connect",
  "uiText.embyServer": "Server Emby",
  "uiText.remote": "· remoto",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Consenti agli utenti di accedere tramite Emby Connect",
  "uiText.testConnect": "Prova Connect",
  "uiText.defaultPermissions": "Permessi predefiniti",
  "uiText.allowed": "Consentito",
  "uiText.denied": "Negato",
  "uiText.aPIKeys": "Chiavi API",
  "uiText.copyThisKeyNow": "Copia ora questa chiave",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Per la tua sicurezza, Scryer non la mostrerà più.",
  "uiText.copyKey": "Copia chiave",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "La creazione di chiavi API è disattivata dal criterio di sicurezza attuale.",
  "uiText.loadingAPIKeys": "Caricamento delle chiavi API…",
  "uiText.noAPIKeysYet": "Ancora nessuna chiave API.",
  "uiText.expires": "Scade",
  "uiText.sponsorButton": "Pulsante Sponsor",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Mostra il link Sponsor nel piè di pagina della navigazione.",
  "uiText.connectedApps": "App collegate",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "Integrazioni OAuth autorizzate ad accedere a Scryer a tuo nome.",
  "uiText.noConnectedApps": "Nessuna app collegata.",
  "uiText.authorized": "Autorizzata:",
  "uiText.lastUsed": "Ultimo utilizzo:",
  "uiText.revoke": "Revoca",
  "uiText.linkEmbyAccount": "Collega account Emby",
  "uiText.verifyAccountSecurity": "Verifica la sicurezza dell'account",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Verifica un fattore attuale prima di gestire passkey, TOTP o codici di recupero.",
  "uiText.tOTPOrRecoveryCode": "TOTP o codice di recupero",
  "uiText.verifyPassword": "Verifica la password",
  "uiText.verifyWithPasskey": "Verifica con passkey",
  "uiText.verifyCode": "Verifica il codice",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Questo account non ha un fattore di riautenticazione disponibile. Esci e accedi di nuovo, poi ritenta la modifica alla sicurezza dell'account.",
  "uiText.managedByThePackAuthor": "Gestito dall'autore del pacchetto.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Per notificare un media server (ad es. Jellyfin), crea prima una",
  "uiText.mediaServerConnection": "connessione al media server",
  "uiText.enterDetailsManually": "Inserisci i dettagli manualmente",
  "uiText.bundle": "Pacchetto",
  "uiText.filesystem": "File system",
  "uiText.serviceHealth": "Stato del servizio",
  "uiText.datastore": "Archivio dati",
  "uiText.migration": "Migrazione",
  "uiText.indexerStatsLast24h": "Statistiche indexer (ultime 24 ore)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "I conteggi riguardano le richieste inviate da Scryer. I conteggi dei figli di Prowlarr non includono le richieste che Prowlarr fa internamente.",
  "uiText.lastQuery": "Ultima query:",
  "uiText.observedCallsToday": "Chiamate osservate oggi:",
  "uiText.since": "(da",
  "uiText.observedSince": "Osservato da",
  "uiText.searchRuns": "Ricerche eseguite:",
  "uiText.failed": "non riuscite)",
  "uiText.providerAPIUsage": "Uso dell'API del provider:",
  "uiText.providerGrabUsage": "Uso delle acquisizioni del provider:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Nessuna attività degli indexer nelle ultime 24 ore.",
  "uiText.eventsLoaded": "eventi caricati",
  "uiText.movie": "film",
  "uiText.wantedItem": "Elemento ricercato",
  "uiText.confirmItSYou": "Conferma che sei tu",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Completa un fattore di autenticazione registrato per terminare l'accesso.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Usa invece un codice dell'autenticatore o di recupero",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Non puoi usare la tua passkey? Contatta un amministratore per recuperare il tuo account.",
  "uiText.backToSignIn": "Torna all'accesso",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Proteggi il tuo account con una passkey o un'app di autenticazione.",
  "uiText.createAPasskey": "Crea una passkey",
  "uiText.useAnAuthenticatorAppInstead": "Usa invece un'app di autenticazione",
  "uiText.keepMeSignedIn": "Mantieni l'accesso",
  "uiText.signInWithEmby": "Accedi con Emby",
  "uiText.completingAuthorization": "Completamento dell'autorizzazione…",
  "uiText.scopes": "Ambiti",
  "uiText.libraryAccess": "Accesso alla libreria",
  "uiText.jellyfinAccountLinking": "Collegamento dell'account Jellyfin",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Collegamento dell'account non concesso: nessuna connessione Jellyfin idonea.",
  "uiText.retryValidation": "Ritenta la convalida",
  "uiText.deny": "Nega",
  "uiText.isReadyToApply": "è pronto per essere applicato.",
  "uiText.installedRulePacks": "Pacchetti di regole installati",
  "uiText.pack": "Pacchetto",
  "uiText.lastUpdated": "Ultimo aggiornamento",
  "uiText.autoUpdate": "Aggiornamento automatico",
  "uiText.available": "disponibile",
  "uiText.updateFailed": "Aggiornamento non riuscito",
  "uiText.check": "Controlla",
  "uiText.removedUpstream": "Rimosso dalla fonte",
  "uiText.serviceIsRestarting": "Il servizio si sta riavviando…",
  "uiText.noArt": "Nessuna immagine",
  "uiText.loadingView": "Caricamento della vista…",
  "uiText.loadingLibrary": "Caricamento della libreria...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Controllo dei tuoi titoli e della configurazione della libreria.",
  "uiText.currentDownload": "Download corrente:",
  "uiText.state": "Stato:",
  "uiText.pageNotFound": "Pagina non trovata",
  "uiText.thePageYouRequestedDoesNotExist": "La pagina richiesta non esiste.",
  "uiText.goToHome": "Vai alla Home",
  "uiText.liveServiceOutput": "Output del servizio in tempo reale",
  "uiText.buffered": "nel buffer",
  "uiText.line": "Riga",
  "uiText.shown": "mostrate ·",
  "uiText.matching": "corrispondenti",
  "uiText.noLogsAvailableYet": "Ancora nessun log disponibile.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Questa riga di log testuale legacy non ha un contenuto evento JSON.",
  "uiText.aPIExplorerIsUnavailable": "L'esploratore API non è disponibile.",
  "uiText.home": "Home",
  "uiText.managedTRaSHGuides": "TRaSH Guides gestite",
  "uiText.scoreOnlyLocalePackFor": "pacchetto locale solo punteggio per",
  "routeError.notFoundDetail":
    "La pagina che cerchi non esiste o è stata spostata.",
  "routeError.requestFailed": "Richiesta non riuscita",
  "routeError.serverStatus": "Il server ha restituito un errore ({{status}}).",
  "routeError.somethingWrong": "Qualcosa è andato storto",
  "routeError.unexpected": "Errore imprevisto",
  "routeError.unknownDetail":
    "Si è verificato un errore sconosciuto durante il caricamento di questa pagina.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Solo anteprima del punteggio. Non salva questa regola, non ammette un download e non crea cronologia.",
  "rules.previewDraftSafety":
    "Solo anteprima del punteggio. Non salva questa bozza, non ammette un download e non crea cronologia.",
  "uiAttr.18_and_over": "18 anni e oltre",
  "uiAttr.My_Indexer": "Il mio indexer",
  "uiAttr.Select_provider": "Seleziona provider",
  "uiAttr.My_Download_Client": "Il mio client di download",
  "uiAttr.Social_links": "Link social",
  "uiAttr.Cancel_import": "Annulla importazione",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Interrompe l'importazione in coda o attiva. I file di origine vengono conservati e viene rimosso solo l'output temporaneo dell'importazione.",
  "uiAttr.Calendar_monitoring_filter": "Filtro di monitoraggio del calendario",
  "uiAttr.Calendar_media_types": "Tipi di media del calendario",
  "uiAttr.Refresh_requests": "Aggiorna richieste",
  "uiAttr.Request_filters": "Filtri delle richieste",
  "uiAttr.Level": "Livello",
  "uiAttr.Filter_log_text": "Filtra il testo del log...",
  "uiAttr.App": "App",
  "uiAttr.Replace_in_progress_download": "Sostituire il download in corso?",
  "uiAttr.API_explorer": "Esploratore API",
  "uiAttr.Search_movies_shows_and_anime": "Cerca film, serie e anime",
  "uiAttr.Library_title": "Titolo della libreria",
  "uiAttr.Episode": "Episodio",
  "uiAttr.Unknown": "Sconosciuto",
  "uiAttr.New_API_key": "Nuova chiave API",
  "uiAttr.e_g_Home_automation": "es. Domotica",
  "uiAttr.Expires": "Scade",
  "uiAttr.Revoke_API_key": "Revocare la chiave API?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Copia l'URL di callback del plugin Jellyfin",
  "uiAttr.Example_integration": "Integrazione di esempio",
  "uiAttr.Enabled": "Attivata",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "La disattivazione revoca immediatamente tutte le concessioni e i token esistenti per questa applicazione.",
  "uiAttr.Delete_OAuth_application": "Eliminare l'applicazione OAuth?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "L'eliminazione di questa applicazione revoca immediatamente le sue concessioni e i suoi token OAuth esistenti. L'operazione non può essere annullata.",
  "uiAttr.Copy_OAuth_client_ID": "Copia il client ID OAuth",
  "uiAttr.Current_password": "Password attuale",
  "uiAttr.TOTP_or_recovery_code": "TOTP o codice di recupero",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "Limita le chiavi API agli utenti con accesso alle impostazioni di sistema",
  "uiAttr.Require_MFA_for_Emby_login": "Richiedi la MFA per l'accesso con Emby",
  "uiAttr.Show_Sponsor_button": "Mostra il pulsante Sponsor",
  "uiAttr.Permissions": "Permessi",
  "uiAttr.Block_releases_over_100_GiB": "Blocca le release oltre 100 GiB",
  "uiAttr.My_Webhook": "Il mio webhook",
  "uiAttr.Installed_rule_packs": "Pacchetti di regole installati",
  "uiAttr.Apply_rule_pack_update":
    "Applica l'aggiornamento del pacchetto di regole",
  "uiAttr.Uninstall_rule_pack": "Disinstalla il pacchetto di regole",
  "uiAttr.Select_a_server": "Seleziona un server",
  "uiAttr.Preparing_authorization": "Preparazione dell'autorizzazione",
  "uiAttr.Granted_scopes": "Ambiti concessi",
  "uiAttr.Authenticator_or_recovery_code":
    "Codice dell'autenticatore o di recupero",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Inserisci un codice dalla tua app di autenticazione o un codice di recupero.",
  "catalog.summary.movie": "{{formattedCount}} titolo",
  "catalog.summary.movies": "{{formattedCount}} titoli",
  "catalog.summary.series": "{{formattedCount}} serie",
  "catalog.summary.anime": "{{formattedCount}} anime",
  "requests.queueTitle": "Coda delle richieste",
  "requests.myTitle": "Le mie richieste",
  "requests.status.dismissed": "Archiviata",
  "label.movie": "Film",
  "label.all": "Tutti",
  "calendar.locale": "it",
  "calendar.today": "Oggi",
  "calendar.month": "Mese",
  "calendar.week": "Settimana",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Film",
  "calendar.type.series": "Serie",
  "calendar.seasonEpisode": "Stagione {{season}}, episodio {{episode}}",
  "calendar.episode": "Episodio {{episode}}",
  "calendar.library": "Libreria: {{library}}",
  "calendar.typeLabel": "Tipo: {{type}}",
  "calendar.notMonitored": "(Non monitorato)",
  "calendar.dateAtTime": "{{date}} alle {{time}}",
  "oauth.ui.OAuth_application_updated": "Applicazione OAuth aggiornata.",
  "oauth.ui.OAuth_application_created": "Applicazione OAuth creata.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Inserisci un URL base pubblico HTTPS di Jellyfin valido.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Più client OAuth personalizzati usano esattamente questo callback Jellyfin. Rimuovi i duplicati prima di continuare.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Il client OAuth del plugin Jellyfin è già configurato.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "L'esito della creazione è incerto. Ricaricamento delle applicazioni OAuth prima di consentire un'altra creazione.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Client OAuth del plugin Jellyfin creato.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "Applicazione OAuth eliminata e concessioni revocate.",
  "oauth.ui.reconciling_the_created_client":
    "riconciliazione del client creato",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "ambiguo: più client personalizzati usano esattamente questo callback; rimuovi i duplicati prima di continuare",
  "oauth.ui.not_configured_for_this_callback":
    "non configurato per questo callback",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "ambiguo: più di una connessione Jellyfin idonea corrisponde a questo URL pubblico",
  "oauth.ui.connection_status_unavailable":
    "stato della connessione non disponibile",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "inserisci un URL HTTPS pubblico per verificare l'associazione della connessione",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "richiede esattamente una connessione Jellyfin attiva con collegamento, una chiave API ed esattamente questo URL pubblico",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Inserisci un URL HTTPS pubblico per ricavare il callback esatto.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Usa il criterio di callback nativo integrato di Scryer.",
  "oauth.ui.Register_an_application": "Registra un'applicazione",
  "oauth.ui.Save_application": "Salva applicazione",
  "oauth.ui.Create_application": "Crea applicazione",
  "oauth.ui.Delete_application": "Elimina applicazione",
  "rules.template.freeleech-bonus.title": "Favorisci le release freeleech",
  "rules.template.freeleech-bonus.description":
    "Aggiunge 500 punti alle release freeleech degli indexer Torznab",
  "rules.template.halfleech-bonus.title": "Favorisci le release half-leech",
  "rules.template.halfleech-bonus.description":
    "Aggiunge 200 punti alle release half-leech (download al 50%)",
  "rules.template.well-seeded-bonus.title":
    "Preferisci i torrent con molti seeder",
  "rules.template.well-seeded-bonus.description":
    "Favorisce le release con 10 o più seeder e penalizza quelle con meno di 3. I conteggi sono quelli indicati dall'indexer quando la release è stata trovata o acquisita",
  "rules.template.block-exe-torrents.title": "Nessun torrent .exe",
  "rules.template.block-exe-torrents.description":
    "Penalizza fortemente i torrent il cui titolo nomina un'estensione di file eseguibile",
  "rules.template.prefer-web-dl.title": "Preferisci WEB-DL a WEBRip",
  "rules.template.prefer-web-dl.description":
    "Favorisce di 100 punti le release con sorgente WEB-DL",
  "rules.template.prefer-hevc.title": "Preferisci HEVC",
  "rules.template.prefer-hevc.description":
    "Favorisce di 100 punti le release HEVC e penalizza di 200 x264 in 4K",
  "rules.template.size-limits.title":
    "Preferisci release compatte, penalizza quelle sovradimensionate",
  "rules.template.size-limits.description":
    "Favorisce le release sotto i 5 GiB; applica -10000 oltre i 100 GiB",
  "rules.template.prefer-atmos-audio.title": "Preferisci l'audio Atmos",
  "rules.template.prefer-atmos-audio.description":
    "Aggiunge un piccolo bonus alle release Atmos e una lieve penalità quando Atmos manca",
  "rules.template.release-group-scores.title": "Preferisci gruppi di release",
  "rules.template.release-group-scores.description":
    "Favorisce le release dei gruppi che elenchi; usa un punteggio negativo per penalizzarli invece",
  "rules.template.block-old-releases.title":
    "Penalizza le release più vecchie di 1 anno",
  "rules.template.block-old-releases.description":
    "Penalizza fortemente le release che avevano più di 365 giorni quando sono state trovate o acquisite. L'età è fissata al momento dell'acquisizione, quindi un file non diventa vecchio restando nella libreria. Una release di cui non si conosce l'età non viene penalizzata",
  "rules.template.block-obfuscated-retagged.title":
    "Penalizza le release offuscate o rietichettate",
  "rules.template.block-obfuscated-retagged.description":
    "Penalizza fortemente le release con segnali normalizzati di offuscamento o rietichettatura",
  "rules.template.block-hardcoded-subs.title":
    "Penalizza i sottotitoli impressi",
  "rules.template.block-hardcoded-subs.description":
    "Penalizza fortemente le release con sottotitoli impressi (burned-in)",
  "rules.category.All": "Tutte",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Qualità",
  "rules.category.Size": "Dimensione",
  "rules.category.Audio": "Audio",
  "rules.category.Groups": "Gruppi",
  "rules.category.Penalties": "Penalità",
  "jobs.builtin.LibraryScanMovies.name": "Scansione libreria: film",
  "jobs.builtin.LibraryScanMovies.description":
    "Scansiona la libreria dei film e importa i file dei film mancanti.",
  "jobs.builtin.LibraryScanSeries.name": "Scansione libreria: serie",
  "jobs.builtin.LibraryScanSeries.description":
    "Scansiona la libreria delle serie e riconcilia i file degli episodi.",
  "jobs.builtin.LibraryScanAnime.name": "Scansione libreria: anime",
  "jobs.builtin.LibraryScanAnime.description":
    "Scansiona la libreria degli anime e riconcilia i file degli episodi.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Aggiornamento libreria in background: film",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Aggiornamento leggero della libreria dei film per cartelle o file appena scoperti.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Aggiornamento libreria in background: serie",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Aggiornamento leggero delle serie che scopre nuove cartelle e file aggiunti.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Aggiornamento libreria in background: anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Aggiornamento leggero degli anime che scopre nuove cartelle e file aggiunti.",
  "jobs.builtin.ProwlarrSync.name": "Sincronizzazione Prowlarr",
  "jobs.builtin.ProwlarrSync.description":
    "Sincronizza le istanze Prowlarr gestite attive e riconcilia gli indexer figli.",
  "jobs.builtin.RssSync.name": "Sincronizzazione RSS",
  "jobs.builtin.RssSync.description":
    "Scarica i feed RSS dagli indexer attivi e valuta le nuove release.",
  "jobs.builtin.SubtitleSearch.name": "Ricerca sottotitoli",
  "jobs.builtin.SubtitleSearch.description":
    "Cerca i sottotitoli mancanti per i media monitorati.",
  "jobs.builtin.PluginRegistryRefresh.name": "Aggiornamento catalogo plugin",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Aggiorna i metadati del catalogo dei plugin installati.",
  "jobs.builtin.Housekeeping.name": "Manutenzione",
  "jobs.builtin.Housekeeping.description":
    "Pulisce i record obsoleti ed elimina gli artefatti scaduti.",
  "jobs.builtin.HealthChecks.name": "Controlli di stato",
  "jobs.builtin.HealthChecks.description":
    "Esegue i controlli di stato del sistema configurati.",
  "jobs.builtin.AutoBackup.name": "Backup automatico",
  "jobs.builtin.AutoBackup.description":
    "Crea un'istantanea di backup giornaliera e conserva i backup automatici riusciti più recenti.",
  "jobs.builtin.PendingReleaseProcessing.name":
    "Elaborazione release in sospeso",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Job di compatibilità; le release in sospeso vengono rivalutate durante la sincronizzazione RSS.",
  "jobs.builtin.StagedNzbPrune.name": "Pulizia NZB in preparazione",
  "jobs.builtin.StagedNzbPrune.description":
    "Elimina gli artefatti NZB in preparazione scaduti.",
  "jobs.builtin.FullHashBackfill.name": "Calcolo arretrato degli hash completi",
  "jobs.builtin.FullHashBackfill.description":
    "Calcola lentamente gli hash mancanti del contenuto completo dei file, così il rilevamento dei duplicati e la verifica degli spostamenti hanno qualcosa da confrontare.",
  "jobs.builtin.DiscoverySync.name": "Sincronizzazione Scopri",
  "jobs.builtin.DiscoverySync.description":
    "Valuta l'aggiornamento della sezione Scopri locale e aggiorna le istantanee di scoperta da SMG.",
  "jobs.builtin.ArtworkEncoding.name": "Codifica delle immagini",
  "jobs.builtin.ArtworkEncoding.description":
    "Codifica le immagini in sospeso durante la notte; Esegui ora ignora la finestra notturna.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Aggiornamento cache immagini dei titoli",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Aggiorna da SMG gli URL delle immagini remote e ricostruisce le immagini dei titoli elaborate localmente.",
  "jobs.builtin.TitleDeletion.name": "Eliminazione titoli",
  "jobs.builtin.TitleDeletion.description":
    "Elimina i titoli selezionati dal catalogo.",
  "jobs.builtin.LibraryDeletion.name": "Eliminazione libreria",
  "jobs.builtin.LibraryDeletion.description":
    "Elimina una libreria e rimuove i suoi titoli dal catalogo, lasciando i file su disco.",
  "jobs.builtin.TitleRename.name": "Rinomina titoli",
  "jobs.builtin.TitleRename.description":
    "Rinomina i file dei titoli selezionati.",
  "jobs.builtin.MediaFileRescore.name": "Aggiorna punteggi dei file",
  "jobs.builtin.MediaFileRescore.description":
    "Valuta i file selezionati con le regole di punteggio attuali.",
  "jobs.builtin.MediaFileDeletion.name": "Eliminazione file multimediale",
  "jobs.builtin.MediaFileDeletion.description":
    "Elimina un file multimediale dal disco e dal catalogo.",
  "jobs.builtin.RecycleBinRestore.name": "Ripristino dal cestino",
  "jobs.builtin.RecycleBinRestore.description":
    "Ripristina un file del cestino nella sua libreria.",
  "jobs.builtin.RecycleBinPurge.name": "Svuotamento del cestino",
  "jobs.builtin.RecycleBinPurge.description":
    "Elimina definitivamente i file del cestino selezionati.",
  "jobs.builtin.AcquisitionSearch.name": "Ricerca di acquisizione",
  "jobs.builtin.AcquisitionSearch.description":
    "Ricerca di acquisizione interattiva sugli ambiti di ricercati/aggiornamenti selezionati.",
  "jobs.builtin.ReleaseGrab.name": "Acquisizione release",
  "jobs.builtin.ReleaseGrab.description":
    "Invia in background a un client di download una release scelta dall'operatore.",
  "jobs.builtin.ApplicationUpgrade.name": "Aggiornamento dell'applicazione",
  "jobs.builtin.ApplicationUpgrade.description":
    "Scarica, verifica e applica un aggiornamento firmato dell'applicazione.",
  "jobs.builtin.LifecycleRuleEvaluation.name":
    "Valutazione regole del ciclo di vita",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Avvia e fa scadere le concessioni delle richieste secondo la pianificazione. Ogni regola del ciclo di vita viene valutata secondo la propria pianificazione; eseguirlo ora valuta ogni regola attiva e non esegue mai un'azione.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Sincronizzazione segnali dei media server",
  "jobs.builtin.MediaServerSignalSync.description":
    "Legge lo stato di riproduzione degli account collegati verificati sulle connessioni ai media server attive e lo salva come segnali di visione normalizzati.",
  "jobs.builtin.ListSync.name": "Sincronizzazione liste",
  "jobs.builtin.ListSync.description":
    "Legge le sottoscrizioni di liste in scadenza, poi aggiunge, richiede o registra i loro titoli secondo le impostazioni di ogni lista.",
  "jobs.builtin.LocationOperation.name": "Operazione sulla posizione",
  "jobs.builtin.LocationOperation.description":
    "Sposta il contenuto dei titoli e la loro collocazione nel catalogo tra radici o librerie.",
  "jobs.builtin.ExternalRuleImport.name": "Importazione regole esterne",
  "jobs.builtin.ExternalRuleImport.description":
    "Importa formati personalizzati di Sonarr o Radarr, o gruppi di regole di Maintainerr, come regole disattivate.",
  "jobs.builtin.DownloadImport.name": "Importazione download",
  "jobs.builtin.DownloadImport.description":
    "Importa un download completato nella sua libreria.",
  "jobs.builtin.ManualImport.name": "Importazione manuale",
  "jobs.builtin.ManualImport.description":
    "Importa i file scelti nell'importazione manuale.",
  "jobs.builtin.WantedWalk.name": "Scansione dei ricercati",
  "jobs.builtin.WantedWalk.description":
    "Cerca negli indexer gli elementi ricercati in scadenza.",
  "jobs.builtin.PosterOverlayReconcile.name":
    "Passaggio degli overlay dei poster",
  "jobs.builtin.PosterOverlayReconcile.description":
    "Aggiorna ogni overlay dei poster in base al suo titolo e alla sua libreria.",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "Riconciliazione della riproduzione con i media server",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "Abbina titoli ed episodi della libreria ai loro elementi su ogni media server.",
  "jobs.builtin.TitleHydration.name": "Aggiornamento metadati dei titoli",
  "jobs.builtin.TitleHydration.description":
    "Recupera i metadati dei titoli per cui l’aggiornamento è previsto.",
  "jobs.builtin.BackupRestore.name": "Ripristino del backup",
  "jobs.builtin.BackupRestore.description":
    "Controlla un backup caricato oppure lo prepara per sostituire i dati di questa istanza al prossimo riavvio.",
  "jobs.builtin.InteractiveReleaseSearch.name": "Ricerca interattiva",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "Cerca sugli indexer le release di un titolo o di una query digitata.",
  "jobs.builtin.ExternalImportWarmup.name":
    "Lettura della sorgente di importazione",
  "jobs.builtin.ExternalImportWarmup.description":
    "Legge titoli e impostazioni da Sonarr, Radarr o Prowlarr prima di un'importazione.",
  "jobs.builtin.CustomJob.name": "Job personalizzato",
  "jobs.builtin.CustomJob.description":
    "Esegue uno script definito dall'utente secondo la propria pianificazione.",
  "jobs.builtinText.Manual_only": "Solo manuale",
  "jobs.builtinText.Every_2_hours": "Ogni 2 ore",
  "jobs.builtinText.Every_6_hours": "Ogni 6 ore",
  "jobs.builtinText.Every_8_hours": "Ogni 8 ore",
  "jobs.builtinText.Every_12_hours": "Ogni 12 ore",
  "jobs.builtinText.Every_24_hours": "Ogni 24 ore",
  "jobs.builtinText.Every_15_minutes": "Ogni 15 minuti",
  "jobs.builtinText.Every_hour": "Ogni ora",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Ogni giorno all'ora locale configurata",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Valutatore dinamico di Scopri con esecuzione giornaliera di riserva",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Ogni 30 minuti, 02:00–06:00 ora locale dell'host",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Rivalutato durante la sincronizzazione RSS",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Cadenzato dallo scheduler per indexer (obiettivo 15 minuti)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "In base all'intervallo delle impostazioni dei sottotitoli",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Codifica le immagini in sospeso. Esegui ora ignora la finestra notturna. In attesa di immagini in sospeso.",
  "providerConfig.Known_provider": "Provider noto",
  "providerConfig.Base_URL": "URL base",
  "providerConfig.API_Key": "Chiave API",
  "providerConfig.API_key": "Chiave API",
  "providerConfig.API_Path": "Percorso API",
  "providerConfig.API_path": "Percorso API",
  "providerConfig.Host": "Host",
  "providerConfig.Hostname": "Nome host",
  "providerConfig.Port": "Porta",
  "providerConfig.Username": "Nome utente",
  "providerConfig.Password": "Password",
  "providerConfig.Category": "Categoria",
  "providerConfig.Categories": "Categorie",
  "providerConfig.Tags": "Tag",
  "providerConfig.Priority": "Priorità",
  "providerConfig.Default": "Predefinito",
  "providerConfig.Custom": "Personalizzato",
  "providerConfig.None": "Nessuno",
  "providerConfig.Timeout": "Timeout",
  "providerConfig.Request_timeout": "Timeout della richiesta",
  "providerConfig.Use_SSL": "Usa SSL",
  "providerConfig.Verify_SSL": "Verifica SSL",
  "providerConfig.Verify_SSL_certificate": "Verifica il certificato SSL",
  "providerConfig.URL_Base": "URL base",
  "providerConfig.URL_base": "URL base",
  "providerConfig.URL_Path": "Percorso URL",
  "providerConfig.Download_directory": "Cartella di download",
  "providerConfig.Completed_directory": "Cartella dei completati",
  "providerConfig.Polling_interval": "Intervallo di polling",
  "providerConfig.Rate_limit": "Limite di frequenza",
  "providerConfig.Search_limit": "Limite di ricerca",
  "providerConfig.Page_size": "Dimensione pagina",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "Attiva RSS",
  "providerConfig.Enable_search": "Attiva ricerca",
  "providerConfig.Seed_ratio": "Ratio di seeding",
  "providerConfig.Seed_time": "Tempo di seeding",
  "providerConfig.Minimum_seeders": "Seeder minimi",
  "providerConfig.about": "Informazioni su {{label}}",
  "providerConfig.browse": "Sfoglia {{label}}",
  "providerConfig.select": "Seleziona {{label}}",
  "jobs.artworkWindow":
    "Ogni giorno {{start}}–{{end}} ora locale dell'host; ora sull'host {{clock}}",
  "uiAttr.Replace_download": "Sostituisci download",
  "uiAttr.Keep_current": "Mantieni l'attuale",
  "uiAttr.Revoke_key": "Revoca chiave",
  "uiAttr.Cancel": "Annulla",
  "uiAttr.All": "Tutti",
  "uiAttr.Global": "Globale",
  "uiAttr.Apply_update": "Applica aggiornamento",
  "uiAttr.Uninstall": "Disinstalla",
  "uiAttr.Back": "Indietro",
  "permissions.MANAGE_USERS": "Gestire gli utenti",
  "permissions.MANAGE_PERMISSIONS": "Gestire i permessi",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Gestire le impostazioni di sistema",
  "permissions.MANAGE_CATALOG_SETTINGS": "Gestire le impostazioni del catalogo",
  "permissions.MANAGE_LISTS": "Gestire le liste",
  "permissions.VIEW": "Visualizzare",
  "permissions.MANAGE_TITLES": "Gestire i titoli",
  "permissions.RESOLVE_IMPORTS": "Risolvere le importazioni",
  "permissions.MANAGE_LIBRARY": "Gestire la libreria",
  "permissions.REQUEST": "Richiedere",
  "permissions.AUTO_APPROVE_REQUESTS": "Approvare automaticamente le richieste",
  "permissions.MANAGE_SUBTITLES": "Gestire i sottotitoli",
  "permissions.selectAll": "Seleziona tutto",
  "permissions.unselectAll": "Deseleziona tutto",
  "permissions.facet.MOVIE": "Film",
  "permissions.facet.SERIES": "Serie",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "Revocata",
  "apiKeys.ui.Expired": "Scaduta",
  "apiKeys.ui.Policy_disabled": "Disattivata dal criterio",
  "apiKeys.ui.Active": "Attiva",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "Inserisci un nome per questa chiave API.",
  "apiKeys.ui.API_key_copied": "Chiave API copiata",
  "apiKeys.ui.Copy_API_key": "Copia chiave API",
  "apiKeys.ui.30_days": "30 giorni",
  "apiKeys.ui.90_days": "90 giorni",
  "apiKeys.ui.1_year": "1 anno",
  "apiKeys.ui.Never": "Mai",
  "apiKeys.ui.Creating": "Creazione…",
  "apiKeys.ui.Create_API_key": "Crea chiave API",
  "apiKeys.ui.Revoking": "Revoca in corso…",
  "apiKeys.ui.Revoke": "Revoca",
  "jobs.artworkWait.nightly":
    "Codifica le immagini in sospeso. Esegui ora ignora la finestra notturna. In attesa della finestra notturna.",
  "jobs.artworkWait.scan":
    "Codifica le immagini in sospeso. Esegui ora ignora la finestra notturna. In attesa delle scansioni della libreria.",
  "auth.mfaVerify": "Verifica",
  "auth.mfaVerifying": "Verifica in corso",
  "oauth.authorizeClient": "Autorizza {{name}}",
  "oauth.authorizeIntegration": "Autorizza integrazione",
  "oauth.ui.ready": "pronto",
  "oauth.ui.exactCallback": "Callback esatto: {{url}}",
  "oauth.ui.editApplication": "Modifica {{name}}",
  "apiKeys.ui.Action": "Azione",
  "apiKeys.ui.Managed": "Gestita",
  "apiKeys.ui.Actor": "Autore",
  "apiKeys.ui.Created": "Creata",
  "apiKeys.ui.Last_used": "Ultimo utilizzo",
  "apiKeys.ui.revokeDescription":
    "“{{label}}” smetterà di funzionare immediatamente. L'operazione non può essere annullata.",
  "routeError.serverStatusText":
    "Il server ha restituito un errore ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Dettagli tecnici",
  "routeError.retry": "Riprova",
  "mediaFile.bitDepthValue": "{{depth}} bit",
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
  "setup.fetchingMonitoredStatus": "Recupero dello stato di monitoraggio…",
  "setup.fetchingMonitoredStatusDetail":
    "Recupero in background dello stato di monitoraggio di ogni titolo dalle tue istanze.",
  "setup.monitoredStatusSynced": "Stato di monitoraggio sincronizzato",
  "setup.monitoredStatusSyncedDetail":
    "Lo stato di monitoraggio di ogni titolo è stato recuperato dalle tue istanze.",
  "setup.importGateHint":
    "L'importazione non può terminare finché la sincronizzazione dello stato di monitoraggio non è completata.",
  "setup.importGateDoneHint": "Fatto: ora puoi completare l'importazione.",
  "setup.titlesFetched": "{{fetched}} / {{total}} titoli",
  "setup.importWarmupFailedTitle":
    "Sincronizzazione dello stato di monitoraggio non riuscita",
  "setup.importWarmupFailedDetail":
    "Scryer non è riuscito a completare il recupero dello stato di monitoraggio dalle tue istanze. Controlla le connessioni e riprova.",
  "setup.importWarmupRetrying": "Riavvio della sincronizzazione…",
  "setup.importWarmupSessionExpiredTitle":
    "Preparazione dell'importazione scaduta",
  "setup.importWarmupSessionExpired":
    "La preparazione dell'importazione non è più disponibile: Scryer potrebbe essersi riavviato, oppure è rimasta inattiva troppo a lungo. Ricollegati alle tue istanze per avviare una nuova importazione.",
  "setup.importReconnect": "Ricollega",
  "setup.applyingImport": "Applicazione dell'importazione…",
  "setup.applyingImportDetail":
    "Scrittura dello stato di monitoraggio importato nelle tue librerie. L'operazione continua anche se lasci la pagina.",
  "setup.importApplied": "Importazione applicata",
  "setup.importAppliedDetail":
    "Lo stato di monitoraggio di ogni titolo importato è stato scritto nelle tue librerie.",
  "setup.importFinalizeFailedTitle":
    "Completamento dell'importazione non riuscito",
  "setup.importFileEvidence":
    "{{source}} ha fornito i dettagli della release per {{direct}} file direttamente e per altri {{history}} tramite la cronologia dei download.",
  "setup.importFileEvidencePartial":
    "Non è stato possibile leggere alcuni dettagli dei file o la cronologia dei download. La scansione userà i dettagli della release disponibili.",
  "settings.libraryScanArrEvidence":
    "I dettagli della release provengono dai file Arr per {{direct}} file e dalla cronologia collegata per altri {{history}}. Conflitti saltati: {{conflicts}}.",
  "setup.titlesApplied": "{{applied}} / {{total}} titoli",
  "setup.importUnmappedRootsNotice":
    "Alcune cartelle di origine rilevate necessitano ancora di una libreria. Torna al passaggio Librerie per associarle prima di completare.",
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
  "qualityProfile.moveQualityTierUp": "Sposta su {{value}}",
  "qualityProfile.moveQualityTierDown": "Sposta giù {{value}}",
  "qualityProfile.dragQualityTier": "Trascina per riordinare {{value}}",
  "qualityProfile.decidedBy": "Deciso da: {{step}}",
  "qualityProfile.cutoffScore": "Punteggio di cutoff",
  "qualityProfile.cutoffScoreInfo":
    "Quando il file su disco raggiunge questo punteggio, il profilo smette di cercare upgrade. Lascia vuoto per nessun punteggio di cutoff.",
  "qualityProfile.cutoffScorePlaceholder": "Nessun punteggio di cutoff",
  "qualityProfile.decisionStepDrag": "Trascina per riordinare {{value}}",
  "qualityProfile.decisionStepMoveUp": "Sposta {{value}} in alto",
  "qualityProfile.decisionStepMoveDown": "Sposta {{value}} in basso",
  "ruleOutput.lifecycle.add_tags": "Aggiungi tag",
  "ruleOutput.lifecycle.remove_tags": "Rimuovi tag",
  "ruleOutput.lifecycle.set_quality_profile": "Cambia profilo qualità",
  "ruleOutput.lifecycle.monitor": "Monitora",
  "ruleOutput.lifecycle.search": "Cerca",
  "ruleOutput.lifecycle.fetch_subtitles": "Scarica sottotitoli",
  "ruleOutput.lifecycle.move_to_library": "Sposta nella libreria",
  "ruleOutput.lifecycle.move_to_root": "Sposta nella cartella radice",
  "ruleOutput.lifecycle.unmonitor": "Rimuovi dal monitoraggio",
  "ruleOutput.lifecycle.delete_files": "Elimina file",
  "ruleOutput.lifecycle.delete_title": "Elimina titolo e file",
  "ruleOutput.lifecycle.notify": "Notifica",
  "ruleOutput.lifecycle.monitor_season": "Monitora stagione",
  "ruleOutput.lifecycle.fetch_season_subtitles":
    "Scarica sottotitoli della stagione",
  "ruleOutput.lifecycle.unmonitor_season": "Rimuovi stagione dal monitoraggio",
  "ruleOutput.lifecycle.delete_season_files": "Elimina file della stagione",
  "ruleOutput.lifecycle.notify_season": "Notifica sulla stagione",
  "ruleOutput.lifecycle.monitor_episode": "Monitora episodio",
  "ruleOutput.lifecycle.fetch_episode_subtitles":
    "Scarica sottotitoli dell'episodio",
  "ruleOutput.lifecycle.unmonitor_episode": "Rimuovi episodio dal monitoraggio",
  "ruleOutput.lifecycle.delete_episode_files": "Elimina file dell'episodio",
  "ruleOutput.lifecycle.notify_episode": "Notifica sull'episodio",
  "ruleSubject.lifecycle.title": "Titolo",
  "ruleSubject.lifecycle.season": "Stagione",
  "ruleSubject.lifecycle.episode": "Episodio",
  "ruleOutput.lifecycle.notify.placeholder": "Testo della notifica",
  "ruleOutput.request.approve": "Approva",
  "ruleOutput.request.deny": "Rifiuta",
  "ruleOutput.request.manual": "Trattieni per revisione",
  "ruleOutput.request.set_quality_profile": "Profilo qualità",
  "ruleOutput.request.set_lease_days": "Concessione",
  "ruleOutput.request.set_lease_days.placeholder":
    "Giorni, oppure 0 per conservare per sempre",
  "ruleOutput.request.set_monitor": "Monitoraggio",
  "ruleOutput.request.set_monitor_seasons": "Stagioni monitorate",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Numeri delle stagioni, separati da virgole",
  "ruleOutput.request.set_required_audio_languages":
    "Lingue audio obbligatorie",
  "ruleOutput.request.set_preferred_audio_languages": "Lingue audio preferite",
  "ruleOutput.request.disable_quality_profiles": "Disattiva profili qualità",
  "ruleOutput.request.add_tags": "Aggiungi tag",
  "ruleOutput.request.notify": "Notifica",
  "ruleOutput.request.mark_bad": "Segna il file come difettoso",
  "ruleOutput.request.reject_report": "Rifiuta segnalazione",
  "ruleOutput.request.notify.placeholder": "Testo della notifica",
  "ruleOutput.request.reasons": "Codici motivo",
  "ruleOutput.request.reasons.placeholder": "Un codice motivo per riga",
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
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Questa segnalazione non è idonea per l'azione selezionata.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Impossibile eliminare il file.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "I dettagli sono troppo lunghi. Usa al massimo 4096 caratteri.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Descrivi il problema quando il motivo è Altro.",
  "error.reason.MEDIA_REASON_UNKNOWN":
    "Il motivo della segnalazione non è riconosciuto.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Questo file ha altri hard link, quindi eliminarlo non libererebbe spazio. Contrassegnalo invece come difettoso.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Questo file è collegato tramite hard link alla sua copia di download. Elimina entrambi i nomi oppure annulla.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "L'eliminazione di un file segnalato non è supportata su questa piattaforma. Contrassegnalo invece come difettoso.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Questo elemento è un file contrassegnato come difettoso per il suo titolo. Conferma per ripristinarlo e rimuovere il contrassegno.",
  "settings.posterOverlays.pushItemSeasons": "Poster delle stagioni:",
  "settings.posterOverlays.pushItemEpisodes": "Immagini degli episodi:",
  "settings.posterOverlays.pushItemBadged": "{{count}} con conto alla rovescia",
  "settings.posterOverlays.pushItemUnsupported":
    "{{count}} non supportati dal server",
  "settings.posterOverlays.pushItemSkipped": "{{count}} saltati",
  "settings.posterOverlays.showDeletionDates":
    "Mostra le date di eliminazione del ciclo di vita",
  "settings.posterOverlays.showDeletionDatesHelp":
    "Titoli, stagioni ed episodi che una regola del ciclo di vita sta per eliminare mostrano un badge «esce tra N giorni» sui media server con l’invio dei poster attivo e in Scryer. Non serve attivare gli overlay della libreria.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "L’indirizzo dell’API di Silo deve essere un URL HTTP o HTTPS senza credenziali, query o frammento.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "L’indirizzo dell’API di Silo non ha risposto come Silo.",
  "settings.mediaServerSiloApiUrl": "Indirizzo dell’API di Silo",
  "settings.mediaServerSiloApiUrlHelp":
    "Per una connessione Jellyfin servita da Silo: l’indirizzo dell’API propria di Silo, che Scryer usa per ciò che l’API di Jellyfin non consente, come l’invio degli overlay dei poster. Lascia vuoto per Jellyfin.",
  "settings.mediaServerSiloDetected": "Silo rilevato",
  "settings.posterOverlays.title": "Overlay dei poster",
  "settings.posterOverlays.navTemplates": "Modelli delle librerie",
  "settings.posterOverlays.navCollections": "Liste e collezioni",
  "settings.posterOverlays.navSync": "Sincronizzazione",
  "settings.posterOverlays.collectionsDescription":
    "Poster per le liste mostrate in Plex come collezioni. Scegli dalla pagina Liste quali liste diventano collezioni e in che ordine.",
  "settings.posterOverlays.description":
    "Badge di qualità (risoluzione, HDR, audio, edizione) disegnati sui poster a partire dai file multimediali di ciascun titolo. Gli originali vengono conservati e i poster si ricostruiscono automaticamente dopo importazioni e upgrade.",
  "settings.posterOverlays.loadError":
    "Impossibile caricare le impostazioni degli overlay dei poster.",
  "settings.posterOverlays.saveError": "Impossibile salvare la modifica.",
  "settings.posterOverlays.revertError": "Impossibile ripristinare i poster.",
  "settings.posterOverlays.validateError": "Impossibile verificare il modello.",
  "settings.posterOverlays.statusTitle": "Stato",
  "settings.posterOverlays.counts":
    "{{rendered}} poster su {{total}} nelle librerie abilitate hanno gli overlay.",
  "settings.posterOverlays.failedCount": "{{count}} non sono stati disegnati.",
  "settings.posterOverlays.noArtworkCount":
    "{{count}} non hanno ancora un’immagine del poster su cui disegnare; verranno disegnati quando i metadati forniranno un poster.",
  "settings.posterOverlays.rebuild": "Ricostruisci ora",
  "settings.posterOverlays.rebuildQueued":
    "Ricostruzione degli overlay avviata. I poster invariati vengono saltati.",
  "settings.posterOverlays.passRunning":
    "Ricostruzione: {{processed}} titoli controllati su {{total}}, {{rendered}} ridisegnati.",
  "settings.posterOverlays.passQueued": "Ricostruzione in coda.",
  "settings.posterOverlays.pushTitle": "Media server",
  "settings.posterOverlays.pushHelp":
    "Carica ogni poster con overlay sull’elemento a cui il suo titolo è abbinato sul server. I poster di Plex vengono bloccati, e Plex non viene toccato durante le sue ore di manutenzione pianificata. Una connessione Jellyfin rilevata come Silo riceve i poster tramite l’API propria di Silo. Un poster che modifichi in seguito sul server non viene più toccato. Disattivare un server gli restituisce ogni poster senza overlay.",
  "settings.posterOverlays.pushFor": "Invia i poster a {{server}}",
  "settings.posterOverlays.pushOn": "I poster verranno inviati a {{server}}.",
  "settings.posterOverlays.pushOff":
    "I poster senza overlay verranno ripristinati in {{server}}.",
  "settings.posterOverlays.pushCounts": "{{count}} aggiornati",
  "settings.posterOverlays.pushChangedCount":
    "{{count}} modificati lì e lasciati invariati",
  "settings.posterOverlays.pushFailedCount": "{{count}} non riusciti",
  "settings.posterOverlays.pushUnavailable":
    "Non raggiungibile: la connessione è disattivata o non ha credenziali.",
  "settings.posterOverlays.pushSilo": "Silo",
  "settings.posterOverlays.pushNoServers":
    "Ancora nessuna connessione a un media server. Aggiungine una in Media server.",
  "settings.posterOverlays.pushLoadError":
    "Impossibile caricare i media server.",
  "settings.posterOverlays.refusal.unavailable":
    "Gli overlay dei poster non sono disponibili su questo server.",
  "settings.posterOverlays.refusal.reconcileIntervalTooShort":
    "Tra due controlli completi devono passare almeno 15 minuti.",
  "settings.posterOverlays.refusal.templateNameEmpty":
    "Dai un nome al modello.",
  "settings.posterOverlays.refusal.previewFacetUnknown":
    "I poster di anteprima provengono da librerie di film, serie o anime.",
  "settings.posterOverlays.refusal.pushProviderUnsupported":
    "Non è possibile inviare poster a questo tipo di server.",
  "settings.posterOverlays.refusal.pushFormatUnsupported":
    "Il server non accetta poster in questo formato di immagine.",
  "settings.posterOverlays.refusal.pushImageTooLarge":
    "Il poster è rimasto troppo grande da inviare anche dopo il ridimensionamento.",
  "settings.posterOverlays.refusal.plexCollectionsUnavailable":
    "Le collezioni di Plex non sono disponibili su questo server.",
  "settings.posterOverlays.refusal.collectionListNotPublic":
    "Solo le liste pubbliche possono essere mostrate in Plex come collezioni.",
  "settings.posterOverlays.refusal.collectionNotShown":
    "Mostra prima questa lista in Plex come collezione.",
  "settings.posterOverlays.refusal.collectionProviderNotShown":
    "Nessuna lista di questo provider è mostrata in Plex.",
  "settings.posterOverlays.refusal.collectionColourInvalid":
    "Usa un colore scritto come #rrggbb.",
  "settings.posterOverlays.refusal.collectionTextTooLong":
    "L’etichetta può avere al massimo 60 caratteri.",
  "settings.posterOverlays.refusal.collectionLogoTooLarge":
    "Il logo può pesare al massimo 2 MB.",
  "settings.posterOverlays.refusal.collectionLogoUnsupported":
    "I loghi possono essere immagini PNG, JPEG o WebP.",
  "settings.posterOverlays.refusal.collectionLogoSourceUnknown":
    "Il logo deve provenire dal provider o da un caricamento, oppure essere omesso.",
  "settings.posterOverlays.revertAll": "Ripristina tutti gli originali",
  "settings.posterOverlays.revertConfirmTitle": "Ripristinare tutti i poster?",
  "settings.posterOverlays.revertConfirm":
    "Gli overlay vengono disattivati in tutte le librerie e ogni poster torna a essere servito dal suo originale. Gli overlay disegnati vengono rimossi; gli originali vengono conservati.",
  "settings.posterOverlays.reverted":
    "{{count}} poster ripristinati agli originali.",
  "settings.posterOverlays.librariesTitle": "Librerie",
  "settings.posterOverlays.library": "Libreria",
  "settings.posterOverlays.template": "Modello",
  "settings.posterOverlays.enabled": "Abilitato",
  "settings.posterOverlays.enableFor": "Overlay dei poster per {{library}}",
  "settings.posterOverlays.builtinTemplate": "Integrato",
  "settings.posterOverlays.countdownTitle": "Conto alla rovescia di eliminazione",
  "settings.posterOverlays.countdownTemplate": "Modello del conto alla rovescia",
  "settings.posterOverlays.countdownTemplateHelp": "Disegna il badge che indica quando un titolo uscirà, sulle locandine in Scryer e sui media server. Le schede degli episodi mantengono il badge integrato su una riga.",
  "settings.posterOverlays.countdownStyle.cornerRibbon": "Nastro d’angolo, in alto a destra",
  "settings.posterOverlays.countdownStyle.cornerRibbonLeft": "Nastro d’angolo, in alto a sinistra",
  "settings.posterOverlays.countdownStyle.flag": "Bandierina",
  "settings.posterOverlays.countdownStyle.bookmark": "Segnalibro",
  "settings.posterOverlays.countdownStyle.badge": "Etichetta",
  "settings.posterOverlays.newCountdownTemplate": "Nuovo modello di conto alla rovescia",
  "settings.posterOverlays.refusal.countdownTemplateUnknown": "Quel modello di conto alla rovescia non esiste più. Scegline un altro.",
  "settings.posterOverlays.renderingTitle": "Disegno",
  "settings.posterOverlays.reconcileHours": "Controllo di sicurezza (ore)",
  "settings.posterOverlays.reconcileHelp":
    "Ogni quanto ogni poster viene ricontrollato per modifiche perse e nuove immagini. I controlli avvengono solo di notte, tra le 3 e le 9.",
  "settings.posterOverlays.settingsSaved":
    "Impostazioni degli overlay salvate.",
  "settings.posterOverlays.settingsInvalid":
    "Inserisci un numero per entrambe le impostazioni.",
  "settings.posterOverlays.templatesTitle": "Modelli",
  "settings.posterOverlays.newTemplate": "Nuovo modello",
  "settings.posterOverlays.noTemplates":
    "Nessun modello personalizzato. Le librerie usano il modello integrato.",
  "settings.posterOverlays.templateName": "Nome",
  "settings.posterOverlays.templateNameRequired": "Dai un nome al modello.",
  "settings.posterOverlays.templateSvg": "SVG",
  "settings.posterOverlays.templateHelp":
    "Formato del modello versione {{version}}. Campi: {{fields}}.",
  "settings.posterOverlays.validate": "Verifica modello",
  "settings.posterOverlays.addBadge": "Aggiungi badge",
  "settings.posterOverlays.badges": "Badge",
  "settings.posterOverlays.noBadges":
    "Ancora nessun badge. Aggiungine uno qui sopra.",
  "settings.posterOverlays.removeBadge": "Rimuovi badge",
  "settings.posterOverlays.badgeKindResolution": "Risoluzione",
  "settings.posterOverlays.badgeKindHdr": "HDR",
  "settings.posterOverlays.badgeKindAudio": "Suono",
  "settings.posterOverlays.badgeKindEdition": "Edizione",
  "settings.posterOverlays.badgeKindStatus": "Stato della serie",
  "settings.posterOverlays.badgeKindRatings": "Valutazioni",
  "settings.posterOverlays.ratingSources": "Fonti",
  "settings.posterOverlays.ratingSourcesNone": "Scegli le fonti",
  "settings.posterOverlays.ratingsHelp":
    "Ogni fonte ha un riquadro con il suo logo e il punteggio. I riquadri delle fonti per cui un titolo non ha punteggio vengono omessi e gli altri si avvicinano. L’anteprima mostra i punteggi del titolo di anteprima.",
  "settings.posterOverlays.ratingLayout": "Logo",
  "settings.posterOverlays.ratingLayoutAbove": "Sopra il punteggio",
  "settings.posterOverlays.ratingLayoutBeside": "Accanto al punteggio",
  "settings.posterOverlays.stackDirection": "Impilamento",
  "settings.posterOverlays.stackDown": "Verso il basso",
  "settings.posterOverlays.stackUp": "Verso l’alto",
  "settings.posterOverlays.stackRight": "Verso destra",
  "settings.posterOverlays.stackLeft": "Verso sinistra",
  "settings.posterOverlays.stackGap": "Spaziatura",
  "settings.posterOverlays.textFit": "Adattamento del testo",
  "settings.posterOverlays.textFitOff": "Dimensione fissa",
  "settings.posterOverlays.textFitShrink": "Riduci per adattare",
  "settings.posterOverlays.textFitWrap": "A capo, fino a {{lines}} righe",
  "settings.posterOverlays.formatLogos": "Mostra i loghi dei formati",
  "settings.posterOverlays.formatLogosHelp":
    "Disegna Dolby Vision, HDR10+, HDR, Dolby Atmos, TrueHD, Digital Plus, DTS-HD e IMAX come loghi, alla dimensione del testo. Gli altri valori restano testo.",
  "settings.posterOverlays.badgeKindCodec": "Codec video",
  "settings.posterOverlays.badgeKindSource": "Origine",
  "settings.posterOverlays.badgeKindCountdown":
    "Conto alla rovescia per l’eliminazione",
  "settings.posterOverlays.countdownToday": "Esce oggi",
  "settings.posterOverlays.countdownTomorrow": "Esce domani",
  "settings.posterOverlays.countdownInDays": "Esce tra {{count}} giorni",
  "settings.posterOverlays.previewOn": "Anteprima su un poster da",
  "settings.posterOverlays.previewOnMovies": "Film",
  "settings.posterOverlays.previewOnSeries": "Serie",
  "settings.posterOverlays.previewOnAnime": "Anime",
  "settings.posterOverlays.previewShuffle": "Casuale",
  "settings.posterOverlays.previewLibraryPosterTitle":
    "Mostrato su {{title}} dalla tua libreria.",
  "settings.posterOverlays.previewCatalogPosterTitle":
    "Mostrato sopra il piccolo poster di {{title}} della libreria; il rendering reale usa il poster a grandezza piena.",
  "settings.posterOverlays.badgeKindCustom": "Testo",
  "settings.posterOverlays.badgeText": "Testo",
  "settings.posterOverlays.badgeTextHelp":
    "Testo fisso e segnaposto dei campi, per esempio {{example}}.",
  "settings.posterOverlays.showWhen": "Mostra quando",
  "settings.posterOverlays.hideWhen": "Nascondi quando",
  "settings.posterOverlays.conditionHelp":
    "Il badge appare per i valori spuntati in Mostra quando, tranne quelli spuntati in Nascondi quando. Nascondi ha la precedenza.",
  "settings.posterOverlays.conditionTextOnly":
    "Queste condizioni usano una sintassi che i menu a discesa non possono mostrare, quindi si modificano come testo: un campo (ha un valore), campo=a|b o campo!=a|b, con ; tra le clausole.",
  "settings.posterOverlays.conditionField": "Mostra per",
  "settings.posterOverlays.conditionFieldNone": "Sempre (nessuna condizione)",
  "settings.posterOverlays.conditionAll": "Tutti",
  "settings.posterOverlays.conditionNever": "Mai",
  "settings.posterOverlays.editionValuesHelp":
    "Nomi delle edizioni separati da virgole, per esempio Director's Cut, Extended. Lascia vuoto Mostra quando per mostrarlo per ogni edizione. Nascondi ha la precedenza.",
  "settings.posterOverlays.positionX": "X",
  "settings.posterOverlays.positionY": "Y",
  "settings.posterOverlays.width": "Larghezza",
  "settings.posterOverlays.height": "Altezza",
  "settings.posterOverlays.fontSize": "Dimensione del carattere",
  "settings.posterOverlays.letterSpacing": "Spaziatura delle lettere",
  "settings.posterOverlays.cornerRadius": "Raggio degli angoli",
  "settings.posterOverlays.backgroundOpacity": "Opacità dello sfondo (%)",
  "settings.posterOverlays.textColor": "Colore del testo",
  "settings.posterOverlays.backgroundColor": "Colore dello sfondo",
  "settings.posterOverlays.textAlign": "Allineamento del testo",
  "settings.posterOverlays.alignLeft": "Sinistra",
  "settings.posterOverlays.alignCenter": "Centro",
  "settings.posterOverlays.alignRight": "Destra",
  "settings.posterOverlays.coordinatesHelp":
    "Posizioni e dimensioni sono su una griglia di {{width}} x {{height}} che si adatta a ogni poster. Trascina un badge nell’anteprima per spostarlo.",
  "settings.posterOverlays.editAsSvg": "Modifica come SVG",
  "settings.posterOverlays.unsupportedTemplate":
    "Questo modello usa SVG che l’editor visivo non può mostrare, quindi si può modificare solo come SVG qui sotto.",
  "settings.posterOverlays.resetToBuiltin": "Ricomincia dal modello integrato",
  "settings.posterOverlays.preview": "Anteprima",
  "settings.posterOverlays.previewRendering": "Disegno dell’anteprima",
  "settings.posterOverlays.previewLibraryPoster":
    "Mostrato su un poster della tua libreria.",
  "settings.posterOverlays.previewPlaceholder":
    "Mostrato su un segnaposto: ancora nessun poster disegnato per questo tipo di libreria.",
  "settings.posterOverlays.previewError": "Impossibile disegnare l’anteprima.",
  "settings.posterOverlays.sampleTitle": "Valori di anteprima",
  "settings.posterOverlays.sampleChannels": "Canali",
  "settings.posterOverlays.sampleNone": "Nessuno",
  "settings.posterOverlays.sampleEditionDefault": "Versione del regista",
  "settings.posterOverlays.templateValid": "Il modello è valido.",
  "settings.posterOverlays.deleteTemplateTitle": "Eliminare il modello?",
  "settings.posterOverlays.deleteTemplateConfirm":
    "Le librerie che usano «{{name}}» passano al modello integrato e i loro poster vengono ricostruiti.",
  "lists.plexCollection.heading": "Collezione Plex",
  "lists.plexCollection.toggle": "Mostra questa lista in Plex come collezione",
  "lists.plexCollection.help":
    "La collezione prende il nome dalla lista. I titoli vi entrano finché sono nella lista e ne escono quando non lo sono più. Le collezioni create in Plex non vengono mai modificate.",
  "lists.plexCollection.status":
    "{{pushed}} elementi Plex sono nella collezione, da {{titles}} titoli della lista.",
  "lists.plexCollection.failed":
    "Impossibile aggiornare {{count}} elementi: {{error}}",
  "lists.plexCollection.syncNow": "Sincronizza ora le collezioni Plex",
  "lists.plexCollection.syncQueued":
    "Sincronizzazione delle collezioni Plex avviata.",
  "lists.plexCollection.saveFailed":
    "Impossibile modificare l’impostazione della collezione Plex.",
  "lists.plexCollection.syncFailed":
    "Impossibile avviare una sincronizzazione delle collezioni Plex.",
  "lists.plexCollection.sortTitle": "Ordinata in Plex come {{sortTitle}}",
  "lists.plexCollection.order": "Ordine delle collezioni",
  "lists.plexCollection.orderTitle": "Ordine delle collezioni Plex",
  "lists.plexCollection.orderHelp":
    "Ogni provider ha un blocco di numeri, da !1000_ a !9000_, e le sue liste vi vengono ordinate dentro. Spostare una lista la mantiene nel blocco del suo provider; spostare un provider sposta tutto il suo blocco. Le modifiche fatte in Plex vengono sostituite la prossima volta che l’ordine cambia qui.",
  "lists.plexCollection.orderEmpty":
    "Ancora nessuna lista è mostrata in Plex come collezione.",
  "lists.plexCollection.moveUp": "Sposta su",
  "lists.plexCollection.moveDown": "Sposta giù",
  "lists.plexCollection.moveFailed":
    "Impossibile modificare l’ordine delle collezioni.",
  "settings.collectionPosters.title": "Poster delle collezioni",
  "settings.collectionPosters.list": "Lista",
  "settings.collectionPosters.poster": "Poster",
  "settings.collectionPosters.on": "Attivo",
  "settings.collectionPosters.off": "Disattivo",
  "settings.collectionPosters.help":
    "Poster che Scryer disegna per le liste mostrate in Plex come collezioni: il logo del provider su un colore a tua scelta, con il nome della lista o un’etichetta più breve. Scryer ricarica un poster solo quando ne modifichi il design qui; un poster modificato in Plex non viene toccato fino ad allora.",
  "settings.collectionPosters.empty":
    "Ancora nessuna lista è mostrata in Plex come collezione. Attivane una dalla sua lista nella pagina Liste.",
  "settings.collectionPosters.enabled":
    "Disegna il poster di questa collezione",
  "settings.collectionPosters.background": "Sfondo",
  "settings.collectionPosters.label": "Etichetta",
  "settings.collectionPosters.labelHelp":
    "Lascia vuoto per mostrare il nome della lista.",
  "settings.collectionPosters.logoSource": "Logo",
  "settings.collectionPosters.logoSource.provider": "Logo del provider",
  "settings.collectionPosters.logoSource.custom": "La mia immagine",
  "settings.collectionPosters.logoSource.none": "Nessuno",
  "settings.collectionPosters.logoUpload": "Carica immagine",
  "settings.collectionPosters.logoReplace": "Sostituisci immagine",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG o WebP fino a 2 MB, ridimensionata per stare sopra l’etichetta. Uno sfondo trasparente rende meglio.",
  "settings.collectionPosters.logoMissing":
    "Ancora nessuna immagine caricata: PNG, JPEG o WebP fino a 2 MB. Fino ad allora non viene disegnato alcun logo.",
  "settings.collectionPosters.logoTooLarge": "Quell’immagine supera i 2 MB.",
  "settings.collectionPosters.logoUploaded":
    "Immagine caricata; salva il poster per usarla.",
  "settings.collectionPosters.logoUploadFailed":
    "Impossibile caricare l’immagine.",
  "settings.collectionPosters.noLogo":
    "Scryer non ha un logo per questo provider.",
  "settings.collectionPosters.resetColour": "Colore del provider",
  "settings.collectionPosters.save": "Salva poster",
  "settings.collectionPosters.saved":
    "Poster salvato; arriverà in Plex alla prossima sincronizzazione delle collezioni.",
  "settings.collectionPosters.saveFailed": "Impossibile salvare il poster.",
  "settings.collectionPosters.previewAlt": "Anteprima del poster per {{name}}",
  "filterBuilder.matchAria": "Come si combinano le condizioni di valutazione",
  "filterBuilder.matchAll": "Tutte",
  "filterBuilder.matchAny": "Almeno una",
  "filterBuilder.exclude": "Escludi",
  "filterBuilder.not": "Non",
  "filterBuilder.search": "Cerca...",
  "filterBuilder.any": "Qualsiasi",
  "filterBuilder.excludeAria": "Escludi {{label}}",
  "filterBuilder.nothingExcluded": "Nulla di escluso",
  "filterBuilder.chipInclude": "Fai clic per includere",
  "filterBuilder.chipIncluded": "Incluso; fai clic per escludere",
  "filterBuilder.chipExcluded": "Escluso; fai clic per cancellare",
  "filterBuilder.legendInclude": "Includi",
  "filterBuilder.legendExclude": "Escludi",
  "filterBuilder.legendCycle": "Fai di nuovo clic per cambiare",
  "filterBuilder.removeCondition": "Rimuovi condizione",
  "filterBuilder.atLeast": "almeno",
  "filterBuilder.atMost": "al massimo",
  "filterBuilder.exactly": "esattamente",
  "filterBuilder.between": "tra",
  "filterBuilder.inNext": "nei prossimi",
  "filterBuilder.inLast": "negli ultimi",
  "filterBuilder.notInNext": "non nei prossimi",
  "filterBuilder.notInLast": "non negli ultimi",
  "filterBuilder.before": "prima del",
  "filterBuilder.after": "dopo il",
  "filterBuilder.contains": "contiene",
  "filterBuilder.doesNotContain": "non contiene",
  "filterBuilder.startsWith": "inizia con",
  "filterBuilder.doesNotStartWith": "non inizia con",
  "filterBuilder.endsWith": "finisce con",
  "filterBuilder.doesNotEndWith": "non finisce con",
  "filterBuilder.is": "è",
  "filterBuilder.isNot": "non è",
  "filterBuilder.operatorAria": "Confronto",
  "filterBuilder.fieldAria": "Campo",
  "filterBuilder.value": "Valore",
  "filterBuilder.maximum": "Limite superiore",
  "filterBuilder.to": "a",
  "filterBuilder.and": "e",
  "filterBuilder.days": "giorni",
  "filterBuilder.dayCount": "Numero di giorni",
  "filterBuilder.date": "Data",
  "filterBuilder.endDate": "Data di fine",
  "filterBuilder.minimumVotes": "Aggiungi voti minimi",
  "filterBuilder.minimumVotesAria": "Voti minimi",
  "filterBuilder.votesSuffix": "voti o più",
  "filterBuilder.removeMinimumVotes": "Rimuovi voti minimi",
  "filterBuilder.unitMinutes": "min",
  "filterBuilder.yes": "Sì",
  "filterBuilder.no": "No",
  "title.catalogFilters.sectionRatings": "Valutazioni",
  "title.catalogFilters.ratingSource": "Fonte della valutazione",
  "title.catalogFilters.addRating": "Aggiungi valutazione",
  "title.catalogFilters.hideUnrated":
    "Nascondi i titoli senza queste valutazioni",
  "title.catalogFilters.legacyMinimumRating": "Valutazione minima {{value}}",
  "title.catalogFilters.sectionAbout": "Informazioni",
  "title.catalogFilters.originalLanguage": "Lingua originale",
  "title.catalogFilters.country": "Paese",
  "title.catalogFilters.studio": "Studio",
  "title.catalogFilters.network": "Rete",
  "title.catalogFilters.ageRating": "Classificazione",
  "title.catalogFilters.sectionDates": "Date",
  "title.catalogFilters.addDate": "Aggiungi data",
  "title.catalogFilters.dateRelease": "Uscita",
  "title.catalogFilters.dateDigitalRelease": "Uscita digitale",
  "title.catalogFilters.dateFirstAired": "Prima messa in onda",
  "title.catalogFilters.dateEpisodeAired": "Episodio trasmesso",
  "title.catalogFilters.dateAdded": "Aggiunto",
  "title.catalogFilters.sectionFiles": "File",
  "title.catalogFilters.resolution": "Risoluzione",
  "title.catalogFilters.hdrFormat": "Formato HDR",
  "title.catalogFilters.audioCodec": "Codec audio",
  "title.catalogFilters.sectionLibrary": "Nella mia libreria",
  "title.catalogFilters.qualityProfile": "Profilo qualità",
  "title.catalogFilters.minimumAvailability": "Disponibilità minima",
  "title.catalogFilters.seasonsMonitored": "Stagioni monitorate",
  "title.catalogFilters.episodesMonitored": "Episodi monitorati",
  "title.catalogFilters.monitoredAll": "Tutte",
  "title.catalogFilters.monitoredSome": "Alcune",
  "title.catalogFilters.monitoredNone": "Nessuna",
  "title.catalogFilters.hasMissingSeason": "Manca una stagione",
  "title.catalogFilters.releaseGroup": "Gruppo di release",
  "title.catalogFilters.sectionNumbers": "Dimensioni e conteggi",
  "title.catalogFilters.addNumber": "Aggiungi dimensione o conteggio",
  "title.catalogFilters.sizeOnDisk": "Dimensione su disco",
  "title.catalogFilters.averageEpisodeSize": "Dimensione media episodio",
  "title.catalogFilters.seasonCount": "Numero di stagioni",
  "title.catalogFilters.episodeProgress": "Episodi su disco",
  "title.catalogFilters.runtime": "Durata",
  "title.catalogFilters.sectionText": "Testo",
  "title.catalogFilters.addText": "Aggiungi testo",
  "title.catalogFilters.textTitle": "Titolo",
  "title.catalogFilters.textPath": "Percorso",
  "title.catalogFilters.textFileName": "Nome file",
  "savedFilters.mine": "I miei filtri salvati",
  "savedFilters.manage": "Gestisci",
  "savedFilters.loadFailed": "Impossibile caricare i filtri salvati.",
  "savedFilters.none": "Nessun filtro salvato",
  "savedFilters.defaultMarker": "Predefinito",
  "savedFilters.save": "Salva filtro",
  "savedFilters.saveTitle": "Salva questi filtri",
  "savedFilters.saveHint":
    "Solo tu vedi i tuoi filtri salvati, su qualsiasi dispositivo da cui accedi.",
  "savedFilters.namePlaceholder": "Nome del filtro",
  "savedFilters.openWithThis": "Apri questo catalogo con questi filtri",
  "savedFilters.keepView": "Mantieni la vista e l’ordinamento attuali",
  "savedFilters.unsaved": "Questi filtri hanno modifiche non salvate.",
  "savedFilters.update": "Aggiorna",
  "savedFilters.saveAsNew": "Salva come nuovo",
  "savedFilters.revert": "Ripristina",
  "savedFilters.saveFailed": "Impossibile salvare il filtro.",
  "savedFilters.title": "Filtri salvati",
  "savedFilters.description":
    "Filtri salvati da qualsiasi pagina. Ognuno funziona su tutte le pagine che possono usarne le condizioni. Solo tu puoi vederli.",
  "savedFilters.restoreLast":
    "Se un catalogo non ha un filtro predefinito, riaprilo con gli ultimi filtri e ordinamento usati",
  "savedFilters.restoreFailed": "Impossibile salvare l’impostazione.",
  "savedFilters.conditionCount": "Condizioni: {{count}}",
  "savedFilters.noConditions": "Nessuna condizione",
  "savedFilters.keepsView": "Mantiene vista e ordinamento",
  "savedFilters.rename": "Rinomina",
  "savedFilters.renameAria": "Nome del filtro salvato",
  "savedFilters.confirmDelete": "Elimina filtro",
  "savedFilters.defaultFailed": "Impossibile modificare il filtro predefinito.",
  "savedFilters.deleteFailed": "Impossibile eliminare il filtro.",
  "savedFilters.empty":
    "Non hai ancora filtri salvati. Salvane uno dal pannello filtri di qualsiasi pagina.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Questo filtro ha più condizioni o valori di quanti un filtro ne consenta.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Un valore del filtro è troppo lungo.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Scegli una fonte di valutazione dall’elenco.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Controlla i numeri di questo filtro: ognuno richiede un valore, nessuno può essere negativo e un intervallo deve andare dal minore al maggiore.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Controlla le date di questo filtro: ognuna richiede una data o un numero di giorni validi e un intervallo deve andare dal più vecchio al più recente.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Inserisci un nome per il filtro salvato.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "Il nome del filtro salvato è troppo lungo.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Hai già un filtro salvato con questo nome qui.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Hai raggiunto il numero massimo di filtri salvati qui. Eliminane uno per salvarne un altro.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Quel filtro salvato non esiste più.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Questo filtro è troppo grande per essere salvato.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Impossibile salvare questo filtro perché il suo contenuto non è valido.",
  "filterBuilder.listIncomplete":
    "Questo elenco è incompleto: vengono mostrati solo i primi 2.000 valori.",
  "title.catalogFilters.unknownProfile": "Profilo sconosciuto",
  "savedFilters.unreadable":
    "Salvato da una versione più recente di Scryer; non può essere applicato qui.",
  "discovery.originalTitle": "Titolo originale",
  "savedFilters.openDiscoverWithThis": "Apri Scopri con questi filtri",
  "pageFilters.button": "Filtri",
  "pageFilters.clearAll": "Cancella tutto",
  "pageFilters.sectionItem": "Elemento",
  "pageFilters.itemType": "Tipo di elemento",
  "pageFilters.itemMovie": "Film",
  "pageFilters.itemEpisode": "Episodio",
  "pageFilters.itemSpecial": "Speciale",
  "pageFilters.sectionEntry": "Voce",
  "pageFilters.entryKind": "Tipo di voce",
  "pageFilters.kindSeriesPremiere": "Première della serie",
  "pageFilters.kindSeasonPremiere": "Première di stagione",
  "pageFilters.kindSeasonFinale": "Finale di stagione",
  "pageFilters.kindSpecial": "Speciale",
  "pageFilters.episodeTitle": "Titolo episodio",
  "pageFilters.sectionEvent": "Evento",
  "pageFilters.startedBy": "Avviato da",
  "pageFilters.actorUser": "Utente",
  "pageFilters.actorAnonymous": "Anonimo",
  "pageFilters.actorSystem": "Sistema",
  "pageFilters.eventTime": "Ora dell'evento",
  "pageFilters.addEventTime": "Aggiungi ora dell'evento",
  "savedFilters.openPageWithThis": "Apri questa pagina con questi filtri",
  "savedFilters.notApplicable":
    "Questo filtro riguarda solo tipi di media che qui non puoi vedere.",
  "error.reason.INTERFACE_FILTER_BLANK":
    "Le voci dei filtri non possono essere vuote.",
  "title.catalogFilters.minimumAge": "Età minima",
  "title.catalogFilters.certificationLevel": "Livello di classificazione",
  "unit.years": "anni",
  "filterBuilder.choose": "Scegli",
  "savedFilters.skippedHere": "Condizioni non applicabili qui: {{count}}",
  "savedFilters.savedOn": "Salvato in {{page}}",
  "savedFilters.defaultFor": "Predefinito in:",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Questo titolo non ha quel profilo qualità, oppure è disattivato per questo titolo.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "La destinazione del file è già tenuta per un altro profilo qualità di questo titolo, quindi questo download attende un'importazione manuale.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "Il file della libreria che verrebbe sostituito è tenuto per un altro profilo qualità di questo titolo, quindi è stato lasciato al suo posto.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "Appartiene a un altro profilo qualità di questo titolo. Ricarica la pagina e riprova.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Questo elemento ricercato appartiene a un altro titolo. Ricarica la pagina e riprova.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Impossibile rimuovere questo profilo qualità perché una libreria lo aggiunge accanto al suo profilo qualità principale o un titolo tiene file per esso.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Questa ricerca non può scegliere un profilo qualità. Usa invece la ricerca interattiva.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "Il template di rinomina mette {quality_profile}, o il gruppo facoltativo che lo contiene, subito dopo un punto. Metti invece uno spazio o un trattino prima.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Questa libreria aggiunge profili qualità, quindi il suo template di rinomina deve includere {quality_profile}. Aggiungi il token al template, poi salva di nuovo.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Questi file appartengono a profili qualità diversi del titolo, quindi non si può scegliere un file principale tra loro.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "L'unione porterebbe file di un profilo qualità che la libreria del titolo di destinazione non aggiunge. Aggiungi prima quel profilo qualità alla libreria di destinazione.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Un altro file sul disco ha già il nome che questo file prenderebbe con quel profilo qualità.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "Il file è cambiato durante lo spostamento, quindi non è stato spostato nulla. Riprova.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Questo titolo non ha quel profilo qualità, oppure è disattivato per questo titolo.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Rinomina del file non riuscita. Il file è rimasto com'era.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "Non è stato possibile pianificare un nome per il file con quel profilo qualità. Controlla il template di rinomina della libreria.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "Il file appartiene già a quel profilo qualità.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Quel profilo qualità tiene i suoi file in un'altra cartella radice, e spostarvi i file non è ancora supportato.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Questo file è condiviso con un film collegato di un altro titolo, quindi non può passare a un altro profilo qualità.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Questa libreria aggiunge già quel profilo qualità.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "Impossibile trovare quel profilo qualità. Ricarica la pagina e riprova.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "Impossibile trovare la libreria.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "Il profilo qualità principale non si può cambiare qui.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "Il file sostitutivo appartiene a un profilo qualità diverso da quello del file che sostituirebbe.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "Questo è già il profilo qualità principale della libreria. Scegline un altro.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "I file di ogni profilo qualità stanno nella cartella del titolo, quindi il template di rinomina deve includere {quality_profile} per dar loro nomi propri. Aggiungi il token al template, poi riprova.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Tenere i file di un profilo qualità in un'altra cartella radice non è ancora disponibile.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND":
    "Impossibile trovare il titolo.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "La libreria del titolo non aggiunge questo profilo qualità.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "Il titolo usa un altro profilo qualità al posto di questo.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Sono selezionati troppi titoli da modificare in una volta. Selezionane meno e riprova.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Quel profilo qualità non è aggiunto alla libreria di questo titolo. Ricarica la pagina e riprova.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Quel profilo qualità non esiste più.",
  "qualityProfiles.addedFallback": "Profilo qualità aggiuntivo",
  "qualityProfiles.mainFallback": "Profilo qualità principale",
  "qualityProfiles.wanted": "Ricercato",
  "qualityProfiles.noFileYet": "Nessun file per ora.",
  "qualityProfiles.moveAction": "Sposta in un altro profilo qualità",
  "qualityProfiles.import.asDownloaded": "Come scaricato",
  "qualityProfiles.import.fileLabel": "Profilo qualità per {{file}}",
  "qualityProfiles.library.addLabel": "Aggiungi un profilo qualità",
  "qualityProfiles.library.empty":
    "Nessun profilo qualità aggiuntivo. I titoli tengono file solo per il profilo qualità principale.",
  "qualityProfiles.library.heading": "Profili qualità aggiuntivi",
  "qualityProfiles.library.help":
    "I titoli di questa libreria tengono anche un file per ogni profilo qualità aggiunto qui, accanto a quello principale nella cartella del titolo. Il template di rinomina deve includere {quality_profile}.",
  "qualityProfiles.library.loadFailed":
    "Impossibile caricare i profili qualità aggiuntivi.",
  "qualityProfiles.library.profileLabel": "Profilo qualità",
  "qualityProfiles.library.remove": "Rimuovi {{name}}",
  "qualityProfiles.library.removeDescription":
    "I titoli smettono di cercare {{name}}. I suoi elementi ricercati e le release in attesa vengono scartati, e un download ancora in corso per esso attende un'importazione manuale. I file già tenuti per esso restano sul disco; non viene eliminato nulla. Se lo aggiungi di nuovo in seguito, quei file non gli vengono riassegnati.",
  "qualityProfiles.library.removeTitle": "Rimuovere questo profilo qualità?",
  "qualityProfiles.library.saveFailed":
    "Impossibile salvare i profili qualità aggiuntivi.",
  "qualityProfiles.merge.blockedHeading":
    "Questi file appartengono a un profilo qualità che la libreria del titolo di destinazione non aggiunge:",
  "qualityProfiles.merge.planItemBlocked":
    "Appartiene a un profilo qualità che la libreria del titolo di destinazione non aggiunge.",
  "qualityProfiles.merge.unnamedFile": "File senza nome",
  "qualityProfiles.move.arrivedAsAdditional":
    "Quel profilo qualità aveva già un file principale, quindi questo viene tenuto come aggiuntivo.",
  "qualityProfiles.move.confirm": "Sposta",
  "qualityProfiles.move.description":
    "Scegli a quale profilo qualità appartiene {{file}}. Il file viene rinominato di conseguenza.",
  "qualityProfiles.move.destination": "Profilo qualità",
  "qualityProfiles.move.done": "{{file}} ora appartiene a {{name}}.",
  "qualityProfiles.move.failed": "Impossibile spostare il file.",
  "qualityProfiles.move.leftPrimary": "{{name}} ora non ha un file principale.",
  "qualityProfiles.move.nothingDeleted":
    "Non viene eliminato nulla. Cambiano solo il profilo qualità e il nome di questo file.",
  "qualityProfiles.move.title": "Sposta in un altro profilo qualità",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Questo titolo non ha il profilo qualità {{name}}, oppure è disattivato per questo titolo.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Questo titolo non ha il profilo qualità {{name}}, oppure è disattivato per questo titolo.",
  "qualityProfiles.search.label": "Profilo qualità da cercare",
  "qualityProfiles.title.heading": "Profili qualità",
  "qualityProfiles.title.help":
    "Scegli per quali profili qualità aggiunti questo titolo tiene i file. Il profilo qualità principale vale sempre.",
  "qualityProfiles.title.keepFiles": "Tieni i file per {{name}}",
  "qualityProfiles.title.offConfirm": "Smetti di tenere",
  "qualityProfiles.title.offDescription":
    "Questo titolo smette di cercare {{name}}. I suoi elementi ricercati e le release in attesa per esso vengono scartati, e un download ancora in corso per esso attende un'importazione manuale. I file già tenuti per esso restano sul disco; non viene eliminato nulla.",
  "qualityProfiles.title.offTitle": "Smettere di tenere i file per {{name}}?",
  "qualityProfiles.title.ownChoice": "Impostato per questo titolo",
  "qualityProfiles.title.saveFailed":
    "Impossibile salvare la scelta del profilo qualità.",
  "qualityProfiles.title.useLibrary": "Usa l'impostazione della libreria",
  "rename.blocked.qualityProfileNamesUnavailable":
    "Non è stato possibile leggere i nomi dei profili qualità di questo titolo, quindi i suoi file mantengono i nomi attuali.",
  "settings.renameFunctionQualityProfileTitle": "Profilo qualità",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} è il nome del profilo qualità aggiunto a cui appartiene un file, ed è vuoto per quello principale, quindi il gruppo sparisce dai nomi dei file principali. Le librerie con profili qualità aggiuntivi hanno bisogno di questo token.",
  "settings.renameTokenQualityProfile":
    "Profilo qualità (solo profili aggiuntivi)",
  "wanted.decision.heldForOtherProfile":
    "Trattenuto per un altro profilo qualità",
  "notifications.title": "Notifiche",
  "notifications.titleWithCount": "Notifiche ({{count}})",
  "notifications.empty": "Ancora niente",
  "notifications.emptyHint": "Qui compaiono i messaggi chiusi e le attività mandate in background.",
  "notifications.background": "In esecuzione in background",
  "notifications.recent": "Recenti",
  "notifications.clearAll": "Cancella tutto",
  "transcoding.title": "Transcodifica",
  "transcoding.unavailable": "La transcodifica è disponibile quando le funzionalità sperimentali sono attive.",
  "transcoding.previewNotice": "La transcodifica è in anteprima. Queste impostazioni vengono salvate, ma per ora nessun file viene convertito o eliminato.",
  "transcoding.tab.settings": "Impostazioni",
  "transcoding.tab.profiles": "Profili",
  "transcoding.settings.addWindow": "Aggiungi fascia",
  "transcoding.settings.allowedAlways": "La transcodifica può essere eseguita ora.",
  "transcoding.settings.allowedUntil": "La transcodifica può essere eseguita ora, fino a {{time}}.",
  "transcoding.settings.blockedOutsideWindow": "La transcodifica è ora fuori dalla sua pianificazione.",
  "transcoding.settings.blockedPaused": "La transcodifica è in pausa.",
  "transcoding.settings.blockedUntil": "La transcodifica è fuori dalla sua pianificazione fino a {{time}}.",
  "transcoding.settings.noWindows": "Nessuna fascia: la transcodifica può essere eseguita in qualsiasi momento.",
  "transcoding.settings.paused": "Metti in pausa la transcodifica",
  "transcoding.settings.pausedHelp": "Le codifiche in corso si mettono in pausa e quelle in coda attendono finché non disattivi questa opzione.",
  "transcoding.settings.removeWindow": "Rimuovi fascia",
  "transcoding.settings.saved": "Impostazioni di transcodifica salvate.",
  "transcoding.settings.schedule": "Pianificazione",
  "transcoding.settings.scheduleHelp": "La transcodifica viene eseguita solo in queste fasce, nell’ora locale di questa istanza.",
  "transcoding.settings.windowEnd": "Fine",
  "transcoding.settings.windowHelp": "Una fascia la cui fine non è dopo l’inizio supera la mezzanotte; lo stesso inizio e fine significano l’intera giornata.",
  "transcoding.settings.windowStart": "Inizio",
  "transcoding.profile.audio": "Audio",
  "transcoding.profile.audioCopied": "L’audio viene copiato senza modifiche.",
  "transcoding.profile.deleteHelp": "Il profilo di transcodifica viene eliminato. L’operazione non può essere annullata.",
  "transcoding.profile.deleteTitle": "Eliminare {{name}}?",
  "transcoding.profile.edit": "Modifica",
  "transcoding.profile.empty": "Nessun profilo di transcodifica per ora.",
  "transcoding.profile.intro": "Un profilo di transcodifica indica come convertire un file. Sceglilo in un profilo qualità per usarlo.",
  "transcoding.profile.mkvNote": "Le codifiche vengono scritte come file MKV.",
  "transcoding.profile.new": "Nuovo profilo",
  "transcoding.profile.notWholeNumber": "{{field}} deve essere un numero intero.",
  "transcoding.profile.saved": "Profilo di transcodifica salvato.",
  "transcoding.profile.video": "Video",
  "transcoding.profile.videoCopied": "Il video viene copiato senza modifiche.",
  "transcoding.qualityProfile.help": "Converti con un profilo di transcodifica i file ottenuti da questo profilo qualità.",
  "transcoding.qualityProfile.noProfiles": "Nessun profilo di transcodifica per ora. Creane uno in Automazione, Transcodifica.",
  "transcoding.qualityProfile.noTranscode": "Non transcodificare",
  "transcoding.qualityProfile.original": "File originale",
  "transcoding.qualityProfile.profile": "Profilo di transcodifica",
  "transcoding.qualityProfile.saved": "Scelta di transcodifica salvata.",
  "transcoding.original.KEEP": "Conserva l’originale",
  "transcoding.original.DELETE": "Elimina l’originale",
  "transcoding.originalHelp.KEEP": "Il file originale viene conservato dopo che la sua codifica è nella libreria.",
  "transcoding.originalHelp.DELETE": "Quando la sua codifica è nella libreria, il file originale viene eliminato.",
  "transcoding.mediaInfo.sectionSource": "Codificato da",
  "transcoding.mediaInfo.kind": "Creato da",
  "transcoding.mediaInfo.kind.TRANSCODE": "Transcodifica di Scryer",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Codifica fatta fuori da Scryer",
  "transcoding.mediaInfo.sourceFile": "File di origine",
  "transcoding.mediaInfo.quality": "Qualità",
  "transcoding.field.audioAction": "Tracce audio",
  "transcoding.field.bitDepth": "Profondità di bit",
  "transcoding.field.bitratePerChannel": "Bitrate per canale",
  "transcoding.field.channels": "Canali",
  "transcoding.field.effort": "Impegno",
  "transcoding.field.encoder": "Encoder",
  "transcoding.field.ffmpegAudio": "Impostazioni audio di ffmpeg",
  "transcoding.field.ffmpegVideo": "Impostazioni video di ffmpeg",
  "transcoding.field.format": "Formato",
  "transcoding.field.hardware": "Hardware",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Lingue",
  "transcoding.field.level": "Livello",
  "transcoding.field.lossless": "Audio lossless",
  "transcoding.field.quality": "Qualità",
  "transcoding.field.qualityScale": "Qualità (da 1 a 10)",
  "transcoding.field.rav1e": "Impostazioni di rav1e",
  "transcoding.field.resolution": "Risoluzione",
  "transcoding.help.effort": "Più impegno produce un file più piccolo a parità di qualità, ma richiede più tempo.",
  "transcoding.help.expertBlank": "Lascia un campo vuoto per usare il valore predefinito dell’encoder.",
  "transcoding.help.qualityScale": "10 è la qualità più alta e il file più grande.",
  "transcoding.help.resolution": "«Come l’origine» mantiene la dimensione originale dell’immagine.",
  "transcoding.help.simpleVideo": "In Semplice, l’HDR è gestito automaticamente e Scryer sceglie profondità di bit, impegno e hardware.",
  "transcoding.encoder.REMOTE_WORKER": "Worker remoto",
  "transcoding.encoder.IN_SCRYER": "In Scryer",
  "transcoding.encoderHelp.REMOTE_WORKER": "Un worker eseguito su un’altra macchina codifica con ffmpeg, usando gli encoder hardware se disponibili.",
  "transcoding.encoderHelp.IN_SCRYER": "Scryer codifica in AV1 da solo, sulla macchina su cui gira.",
  "transcoding.level.SIMPLE": "Semplice",
  "transcoding.level.INTERMEDIATE": "Intermedio",
  "transcoding.level.EXPERT": "Esperto",
  "transcoding.levelHelp.SIMPLE": "Scegli un preset di qualità; Scryer sceglie il resto.",
  "transcoding.levelHelp.INTERMEDIATE": "Imposta la qualità da 1 a 10 e scegli HDR, profondità di bit, impegno e hardware.",
  "transcoding.levelHelp.EXPERT": "Tutto ciò che offre Intermedio, più le impostazioni proprie dell’encoder.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.resolution.SAME_AS_SOURCE": "Come l’origine",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "Alta qualità",
  "transcoding.qualityPreset.BALANCED": "Bilanciato",
  "transcoding.qualityPreset.SMALL_FILE": "File più piccolo",
  "transcoding.hdr.AUTOMATIC": "Automatico",
  "transcoding.hdr.TO_SDR": "Converti in SDR",
  "transcoding.hdr.KEEP": "Mantieni HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "Mantieni HDR, rimuovi Dolby Vision",
  "transcoding.bitDepth.TEN": "10 bit",
  "transcoding.bitDepth.EIGHT": "8 bit",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Come l’origine",
  "transcoding.effort.SLOW": "Lento (file più piccolo)",
  "transcoding.effort.NORMAL": "Normale",
  "transcoding.effort.FAST": "Veloce (file più grande)",
  "transcoding.hardware.PREFER_GPU": "Preferisci GPU",
  "transcoding.hardware.GPU_ONLY": "Solo GPU",
  "transcoding.hardware.CPU_ONLY": "Solo CPU",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Converti ogni traccia",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Aggiungi una traccia stereo",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Stereo",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Come l’origine",
  "transcoding.audioChannels.SURROUND_51": "Surround 5.1",
  "transcoding.lossless.KEEP": "Mantieni le tracce lossless",
  "transcoding.lossless.CONVERT": "Converti le tracce lossless",
  "transcoding.audioLanguages.ALL": "Tutte le lingue",
  "transcoding.audioLanguages.ORIGINAL_AND_USER": "Lingua originale e lingue preferite",
  "transcoding.rav1eTune.PSNR": "PSNR",
  "transcoding.rav1eTune.PSYCHOVISUAL": "Psicovisivo",
  "transcoding.expert.encoder": "Encoder",
  "transcoding.expert.crf": "CRF (qualità costante)",
  "transcoding.expert.preset": "Preset",
  "transcoding.expert.filmGrain": "Grana della pellicola",
  "transcoding.expert.tune": "Ottimizzazione",
  "transcoding.expert.keyframeInterval": "Intervallo dei fotogrammi chiave",
  "transcoding.expert.pixelFormat": "Formato pixel",
  "transcoding.expert.toneMap": "Tone mapping",
  "transcoding.expert.scaler": "Scaler",
  "transcoding.expert.encoderParams": "Parametri dell’encoder",
  "transcoding.expert.extraArgs": "Argomenti ffmpeg aggiuntivi",
  "transcoding.expert.deinterlace": "Deinterlacciamento",
  "transcoding.expert.bitrateKbps": "Bitrate (kbps)",
  "transcoding.expert.vbr": "Modalità VBR",
  "transcoding.expert.frameDuration": "Durata del frame",
  "transcoding.expert.application": "Tipo di applicazione",
  "transcoding.expert.downmix": "Downmix",
  "transcoding.expert.loudness": "Loudness",
  "transcoding.expert.trackRule": "Regola delle tracce",
  "transcoding.expert.speed": "Velocità",
  "transcoding.expert.quantizer": "Quantizzatore",
  "transcoding.expert.tiles": "Tile",
  "transcoding.expert.minKeyframeInterval": "Intervallo minimo dei fotogrammi chiave",
  "transcoding.expert.maxKeyframeInterval": "Intervallo massimo dei fotogrammi chiave",
  "transcoding.expert.lowLatency": "Bassa latenza",
  "transcoding.expert.encoderDefault": "Predefinito dell’encoder",
  "transcoding.refusal.audioBitrateNotOffered": "Questo bitrate audio non è disponibile.",
  "transcoding.refusal.expertSettingsForOtherEncoder": "Queste impostazioni esperte appartengono all’altro encoder.",
  "transcoding.refusal.expertValueInvalid": "{{field}} ha un valore non consentito.",
  "transcoding.refusal.formatNotOffered": "Questo formato non è disponibile per questo encoder.",
  "transcoding.refusal.hardwareNotOffered": "Questa scelta hardware non è disponibile per questo encoder.",
  "transcoding.refusal.nameRequired": "Inserisci un nome.",
  "transcoding.refusal.nameTooLong": "Il nome è troppo lungo.",
  "transcoding.refusal.nothingToConvert": "Attiva il video o l’audio: un profilo deve convertire qualcosa.",
  "transcoding.refusal.profileInUse": "Un profilo qualità usa questo profilo di transcodifica. Rimuovi prima quella scelta.",
  "transcoding.refusal.profileNameTaken": "Esiste già un profilo di transcodifica con questo nome.",
  "transcoding.refusal.profileNotFound": "Questo profilo di transcodifica non esiste più.",
  "transcoding.refusal.qualityOutOfRange": "La qualità deve essere compresa tra 1 e 10.",
  "transcoding.refusal.qualityProfileNotFound": "Questo profilo qualità non esiste più.",
  "transcoding.refusal.qualityProfileNotSaved": "Salva questo profilo qualità prima di sceglierne un profilo di transcodifica.",
  "transcoding.refusal.settingNotAtLevel": "{{field}} non è disponibile a questo livello.",
  "transcoding.refusal.settingRequired": "{{field}} è obbligatorio.",
  "transcoding.refusal.tooManyWindows": "Una pianificazione può contenere al massimo {{max}} fasce.",
  "transcoding.refusal.unnamedSetting": "Un’impostazione",
  "transcoding.refusal.windowTimeInvalid": "La fascia {{window}} ha un orario di inizio o fine non valido.",
  "transcoding.refusal.windowWithoutDays": "La fascia {{window}} non ha giorni selezionati.",
  "transcoding.refusal.workerAlreadyRevoked": "Questo worker è già revocato.",
  "transcoding.refusal.workerLimitReached": "Puoi registrare al massimo {{max}} worker.",
  "transcoding.refusal.workerNameTaken": "Esiste già un worker con questo nome.",
  "transcoding.refusal.workerNotFound": "Questo worker non esiste più.",
  "transcoding.health.scratchNotWritable": "La cartella di lavoro non ha superato il test di scrittura.",
  "transcoding.health.scratchBelowFloor": "La cartella di lavoro ha meno spazio libero di quello che serve al worker.",
  "transcoding.health.ffmpegMissing": "ffmpeg non è stato trovato.",
  "transcoding.health.noUsableEncoder": "L’ffmpeg del worker non offre alcun encoder utilizzabile da Scryer.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder": "Il worker è impostato per usare solo l’hardware, ma nessun encoder hardware ha superato il test.",
  "transcoding.health.clockSkew": "L’orologio del worker differisce da quello di Scryer più di quanto consenta la connessione.",
  "transcoding.health.sourceGuardUnavailable": "Il worker non è riuscito a proteggere il modo in cui ffmpeg legge i file sorgente, quindi non accetta lavori.",
  "transcoding.health.ffmpegTooOld": "L’ffmpeg {{release}} del worker è precedente a {{minimum}}, la versione più vecchia usata da Scryer, quindi non riceve lavori.",
  "transcoding.health.ffmpegReleaseUnknown": "L’ffmpeg del worker non riporta alcun numero di versione. Scryer richiede ffmpeg {{minimum}} o successivo, quindi non riceve lavori.",
  "transcoding.workers.title": "Worker",
  "transcoding.workers.help": "Un worker è una macchina che esegue codifiche ffmpeg per Scryer. Registralo qui, poi dagli il suo token.",
  "transcoding.workers.empty": "Nessun worker registrato.",
  "transcoding.workers.register": "Registra worker",
  "transcoding.workers.registerHelp": "Dai un nome al worker. Scryer mostrerà poi, una sola volta, un token per collegarlo.",
  "transcoding.workers.tokenTitle": "Token per {{name}}",
  "transcoding.workers.tokenHelp": "Dai questo token al worker per collegarlo. Viene mostrato solo ora, funziona una volta e scade se non viene usato.",
  "transcoding.workers.enrolmentHelp": "Dai questa stringa di registrazione al worker per collegarlo. Contiene l'indirizzo di collegamento di Scryer, l'impronta della sua chiave e un token. Viene mostrata solo ora, funziona una volta e scade se non viene usata.",
  "transcoding.workers.linkNotListening": "Il collegamento dei worker non è in ascolto, quindi viene mostrato solo il token. Imposta SCRYER_TRANSCODE_LINK_BIND e SCRYER_TRANSCODE_LINK_ADDRESS e riavvia Scryer per emettere stringhe di registrazione.",
  "transcoding.workers.connected": "Connesso",
  "transcoding.workers.disconnected": "Non connesso",
  "transcoding.workers.tokenExpires": "Il token scade il {{time}}",
  "transcoding.workers.lastSeen": "Visto l’ultima volta il {{time}}",
  "transcoding.workers.busy": "In codifica",
  "transcoding.workers.idle": "Inattivo",
  "transcoding.workers.takesNoJobs": "Non riceve lavori",
  "transcoding.workers.rename": "Rinomina",
  "transcoding.workers.revoke": "Revoca",
  "transcoding.workers.revokeTitle": "Revocare {{name}}?",
  "transcoding.workers.revokeHelp": "Il worker non potrà più collegarsi. Resta in questo elenco finché non lo rimuovi.",
  "transcoding.workers.removeTitle": "Rimuovere {{name}}?",
  "transcoding.workers.removeHelp": "Il worker esce da questo elenco e non potrà più collegarsi.",
  "transcoding.workers.runtime": "Eseguito come",
  "transcoding.workers.runtime.CONTAINER": "Container",
  "transcoding.workers.runtime.NATIVE": "Nativo",
  "transcoding.workers.runtime.UNKNOWN": "Sconosciuto",
  "transcoding.workers.status.REVOKED": "Revocato",
  "transcoding.workers.status.AWAITING_ENROLMENT": "In attesa di collegamento",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Token scaduto",
  "transcoding.workers.status.NEVER_CONNECTED": "Collegato, non ancora segnalato",
  "transcoding.workers.status.SEEN": "Segnalato",
  "transcoding.workers.system": "Sistema",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}} ({{threads}} thread)",
  "transcoding.workers.memory": "Memoria",
  "transcoding.workers.scratch": "Spazio di lavoro",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} liberi su {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegFound": "Trovato",
  "transcoding.workers.ffmpegNotFound": "Non trovato",
  "transcoding.workers.ffmpegNoRelease": "Nessun numero di versione",
  "transcoding.workers.ffmpegSource.BUNDLED": "Incluso nel worker",
  "transcoding.workers.ffmpegSource.OPERATOR": "Scelto nelle impostazioni del worker",
  "transcoding.workers.ffmpegSource.PATH": "Trovato nel percorso di sistema",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Build di Jellyfin",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Origine sconosciuta",
  "transcoding.workers.encoders": "Encoder",
  "transcoding.workers.hardwareEncoders": "Encoder hardware",
  "transcoding.workers.standing.current": "Aggiornato",
  "transcoding.workers.standing.behind": "Aggiornamento disponibile: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Aggiornamento disponibile",
  "transcoding.workers.standing.refused": "Troppo vecchio per collegarsi; aggiornalo",
  "transcoding.workers.standing.tooNew": "Troppo recente per questo Scryer; aggiorna Scryer",
  "transcoding.workers.standing.latestUnknown": "Ultima versione sconosciuta",
};

export default it;

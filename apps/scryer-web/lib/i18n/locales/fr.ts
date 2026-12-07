import type { LocaleDictionary } from "../types";

const fr: LocaleDictionary = {
  "settings.defaultMonitorType": "Surveillance par défaut des nouveaux titres",
  "settings.defaultMonitorTypeHelp":
    "Sélection initiale lors de l'ajout ou de la demande d'un titre. Les titres existants et les abonnements aux listes ne changent pas.",
  "settings.libraryDefaultTitleTags": "Étiquettes des nouveaux titres",
  "settings.libraryDefaultTitleTagsHelp":
    "Ajoutées à chaque titre ajouté à cette bibliothèque, manuellement, depuis une liste ou par l'approbation d'une demande. Les titres trouvés par une analyse de la bibliothèque et ceux déjà présents ne changent pas.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Cette version de Prowlarr n’est pas prise en charge. Mettez Prowlarr à jour vers la 2.0 ou une version ultérieure.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "La configuration du proxy est introuvable.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "Un proxy est attribué au client de téléchargement, mais le dépôt des proxys n'est pas branché.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "La tâche de recherche de récupération est introuvable.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "L'URL de téléchargement de la release n'est pas valide.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Indicateur de release non pris en charge.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Le nom et la source de la release sont requis et doivent être de taille limitée.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "Un client sélectionné nécessite un protocole de release.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "La taille de la release ne doit pas être négative.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "L'URL ou la liste d'indicateurs de la release dépasse la limite de saisie.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "L'URL de la release doit utiliser HTTP, HTTPS ou un magnet valide.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Le mot de passe de remplacement est requis.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Les octets NZB résolus ne sont pas valides.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "Le client de téléchargement choisi par le routage est introuvable.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd nécessite une clé d'API ou un nom d'utilisateur et un mot de passe.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Cet élément recherché est introuvable. Actualisez la page.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED":
    "L'auteur de la recherche est désactivé.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "L'auteur de la recherche n'existe plus.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "L'auteur de la recherche est indisponible.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Type de recherche enregistrée non valide.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED":
    "Le type de recherche est requis.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Type de recherche non pris en charge.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "Une recherche d'acquisition est déjà en cours.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Version de recherche enregistrée non prise en charge.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "La saison et l'épisode doivent comporter des valeurs numériques.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "La saison et l'épisode sont requis.",
  "error.reason.ACQUISITION_SEASON_INVALID":
    "La saison doit être un nombre entier.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "Le sujet de recherche du pack de saison n'a ni titre recherchable ni identifiants externes.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID":
    "Valeur de saison non valide.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "Un profil de partage portant ce nom existe déjà.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "Le profil de partage est introuvable.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "La bibliothèque sélectionnée est indisponible ou incompatible avec ce point de terminaison.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "La saison sélectionnée ne correspond plus à ce titre. Actualisez le titre et réessayez.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "Le sujet de recherche du film de série n'a pas de titre recherchable.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "La charge utile dépasse la limite de taille de préparation.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "Ce titre est en cours de déplacement. La recherche sera disponible une fois le déplacement terminé.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Le titre est introuvable.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Le titre sélectionné est introuvable.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "Le titre n'a ni nom ni identifiants externes.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "La configuration du proxy de transport attribué n'est pas valide.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "L'élément recherché est introuvable.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID":
    "Type d'élément recherché enregistré non valide.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Identité de tâche Weaver non valide.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID":
    "Identifiant de tâche Weaver non valide.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "Ce Weaver est trop ancien pour les torrents. Mettez Weaver à jour pour l'utiliser avec les torrents.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "Les clés d'API sont réservées aux utilisateurs qui gèrent les paramètres système.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Les déclarations de clés d'API de développement doivent avoir des identifiants de recherche uniques.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Déclaration de clé d'API de développement non valide.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "L'identifiant de recherche de la clé d'API de développement entre en conflit avec une clé gérée par un utilisateur.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "L'identifiant de recherche de la clé d'API de développement a un secret différent.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "Le propriétaire de la clé d'API de développement n'existe pas.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "Les clés d'API issues de l'environnement sont gérées par SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED":
    "La clé d'API a expiré ou a été révoquée.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "Le libellé de la clé d'API ne doit pas contenir de caractères de contrôle.",
  "error.reason.API_KEY_LABEL_REQUIRED":
    "Le libellé de la clé d'API est requis.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "Le libellé de la clé d'API ne doit pas dépasser 120 caractères.",
  "error.reason.API_KEY_OWNER_DISABLED":
    "Le propriétaire de la clé d'API est désactivé.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "Le propriétaire de la clé d'API n'existe plus.",
  "error.reason.API_KEY_VALUE_INVALID": "Clé d'API non valide.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "L'avis de mise à jour de l'application n'est pas disponible.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Refus d'écraser une sauvegarde existante de l'application.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag ne correspond pas à l'avis de mise à jour actuel de l'application.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag ne doit pas être vide.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion ne correspond pas à l'avis de mise à jour actuel de l'application.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion doit être strictement plus récente que la version en cours d'exécution.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion ne doit pas être vide.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "L'installation n'est pas éligible à la mise à niveau de l'application.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Empreinte de l'installateur non valide.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "L'espace libre est insuffisant pour la mise à niveau de l'application.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "Une tâche de mise à niveau de l'application est déjà en cours.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "Le journal de mise à niveau de l'application enregistre une phase non prise en charge.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "Le journal de mise à niveau de l'application utilise un schéma non pris en charge.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "Aucun avis de mise à jour de l'application n'est disponible.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "L'exécutable en cours n'a pas de répertoire parent.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "L'exécution de la mise à niveau de l'application est introuvable.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "Le tag du manifeste de mise à niveau ne correspond pas à expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "La version du manifeste de mise à niveau ne correspond pas à expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "Vous n'avez pas l'autorisation d'effectuer cette action.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "Vous n'avez pas accès à cette bibliothèque.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "La mise en file de fichiers supplémentaires ne peut pas remplacer un média existant.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "La mise en file de fichiers supplémentaires ne prend pas encore en charge les portées de collection.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "La mise en file de fichiers supplémentaires nécessite une portée titre ou épisode.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "La mise en file de fichiers supplémentaires ne prend en charge que les portées titre et épisode unique.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "La mise en file de fichiers supplémentaires par titre ne prend en charge que les films.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "La recherche de la meilleure release n'est pas prise en charge pour les portées de collection.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "L'entrée de la liste de blocage est introuvable.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Le changement de type d'un titre n'est pas pris en charge, car les titres ne peuvent pas passer d'une bibliothèque à une autre.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "Au moins un champ de collection doit être fourni.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "L'index de la collection est requis.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "La collection est introuvable.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED":
    "Le type de collection est requis.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Type de collection inconnu.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "Un profil de qualité configuré est absent du catalogue.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "La confirmation de l'aperçu de suppression est requise avant de supprimer des fichiers sur le disque.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "Un téléchargement est déjà en file pour ce titre.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "Le client de téléchargement sélectionné est désactivé.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "Le client de téléchargement sélectionné n'existe pas.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Le client de téléchargement sélectionné n'est pas éligible.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "Au moins un champ d'épisode doit être fourni.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "Il manque le numéro d'épisode de l'épisode.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "Il manque le numéro de saison de l'épisode.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "L'épisode est introuvable.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Les recherches d'épisodes nécessitent une saison.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Le type d'épisode est requis.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Type d'épisode inconnu.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "Le téléchargement existant ne peut plus être remplacé en toute sécurité.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "Cet identifiant externe est déjà attribué à un autre titre.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "L'un des indexeurs sélectionnés est inconnu.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "La recherche interactive de releases est introuvable.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "La bibliothèque est introuvable.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "Une étiquette figure à la fois dans les ajouts et les retraits ; choisissez l'un des deux.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "Cette release est un lien magnet et n'a aucun fichier à télécharger.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "Une suppression est déjà en cours pour ce fichier multimédia.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND":
    "Le fichier multimédia est introuvable.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "La langue des métadonnées doit être l'une des suivantes : eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces ou rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "La disponibilité minimum doit être announced, in_cinemas ou released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "La disponibilité minimale n'est valable que pour les films.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "Au plus 50 releases peuvent être téléchargées à la fois.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND":
    "L'entité du film est introuvable.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG n'a renvoyé aucune métadonnée pour ce film.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Les recherches de films ne peuvent pas inclure de saison ni d'épisode.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "Le film n'a pas de chemin de dossier canonique.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "Cette étiquette n'est pas définie ; un administrateur doit l'ajouter dans les Paramètres avant qu'elle puisse être appliquée.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "Aucun profil de qualité n'est configuré ; choisissez un profil global, de catégorie, de bibliothèque ou de titre.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "Cette release n'a aucune source de téléchargement utilisable.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "Un renommage en attente fait référence à une étiquette de titre qui n'existe plus.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Le fichier de film principal ne peut être défini que pour les films, les fichiers de films de série ou les fichiers d'épisodes.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Fournissez exactement un identifiant de titre ou une requête, pas les deux.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Sélectionnez au moins une release à télécharger.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Cette release ne figure plus dans les résultats de recherche. Relancez la recherche.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL":
    "La release n'a pas de protocole.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "La release n'a aucune source de téléchargement utilisable.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "La taille de la release ne correspond pas au candidat signé.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId doit désigner une racine de la bibliothèque du titre.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "La bibliothèque du titre doit avoir au moins un dossier racine.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED":
    "La requête de recherche est requise.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Le fichier sélectionné se trouve hors du dossier de film canonique du titre.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "Les fichiers de release sélectionnés dépassent la limite de 64 Mio du lot de téléchargement.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "Le film de série n'appartient pas au titre.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "Le lien du film de série est introuvable.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND":
    "Le film de série est introuvable.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "Au moins un film de série doit être fourni.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Les recherches de films de série ne peuvent pas inclure de saison ni d'épisode.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "L'ID SMG doit être un nombre positif.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG n'a aucune série pour ce titre.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID":
    "JSON d'instantané non valide.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Le titre de l'instantané est manquant ou ambigu.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "Le titre de l'instantané n'existe plus.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "Au moins une étiquette à ajouter ou à retirer doit être fournie.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Les titres de ce type n'ont pas de métadonnées de série.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "Un titre peut porter au plus 50 étiquettes ; cette modification lui en laisserait davantage.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED":
    "Type de titre non pris en charge.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "Au moins un champ de titre doit être fourni.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "Une identité de titre est requise.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Le nom du titre est requis.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Au moins un titre doit être fourni.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "Une étiquette de titre a changé pendant que son renommage était en attente.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Trop de recherches interactives simultanées.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "L'ID TVDB doit être un nombre.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "Une transition de candidat doit indiquer les états qu'elle attend.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "La fin d'une étape d'action de cycle de vie doit porter un résultat de tentative.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "La règle de cycle de vie a déjà un candidat actif pour ce titre.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "La progression de séquence de cycle de vie accepte au plus 100 candidats par page.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "Le lancement d'une tâche générique de cycle de vie doit commencer à l'état de lancement.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Le marqueur d'échec de la séquence de cycle de vie ne comporte pas l'identifiant de l'étape en échec.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Les reçus de tâche de cycle de vie acceptés nécessitent un véritable identifiant d'exécution de tâche.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "L'appartenance à la séquence de cycle de vie est terminale jusqu'à une non-correspondance confirmée.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "Une transition de reçu de tâche de cycle de vie doit indiquer les états attendus.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "La projection des reçus de séquence de cycle de vie accepte au plus 700 étapes.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "Une étape d'action de cycle de vie réessayée doit faire avancer sa tentative.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "Cette règle de cycle de vie a des candidats actifs ou un historique d'actions ; désactivez-la plutôt.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "L'étape d'action de cycle de vie ne correspond pas à l'identité de séquence enregistrée.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "La prise en charge d'une étape d'action de cycle de vie doit démarrer une tentative en cours non négative.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "Le marqueur d'échec de la séquence de cycle de vie ne conserve pas son préfixe d'étapes.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "La prise en charge d'une étape d'action de cycle de vie a une identité de cible non valide.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Le marqueur de réussite de la séquence de cycle de vie ne comporte pas de preuves complètes des étapes.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "Le marqueur terminal de cycle de vie ne correspond pas aux preuves d'étapes enregistrées.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "Le marqueur terminal de la séquence de cycle de vie et l'état terminal du candidat divergent.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "Le marqueur terminal de la séquence de cycle de vie a des identifiants d'étapes attendus non valides.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "Le plugin n'est plus installé.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Les paramètres de plugin nécessitent un plugin installé.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "Une portée est requise pour remplacer les profils de qualité.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "Une portée est requise pour lister les profils de qualité.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Les ensembles de règles copiés doivent être des règles utilisateur ordinaires.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "L'ensemble de règles n'appartient pas au pack demandé.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "La portée et la clé du paramètre sont requises pour supprimer une surcharge de paramètre.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Cette clé de paramètre existe dans plusieurs catégories.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "La portée et la clé du paramètre sont requises pour lire un paramètre.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "La portée et la clé du paramètre sont requises pour modifier un paramètre.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "La valeur du paramètre ne peut pas être vide.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "La configuration du fournisseur de sous-titres est introuvable.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "Au moins un champ de configuration du fournisseur de sous-titres doit être fourni.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY":
    "Clé de paramètre inconnue.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "La charge utile du blob de sauvegarde n'est pas du base64 valide.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "Il manque les octets base64 dans la charge utile du blob de sauvegarde.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "La ligne de sauvegarde contient une valeur bytea PostgreSQL non prise en charge.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "La base de données restaurée a échoué à la validation des clés étrangères.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "La ligne de sauvegarde contient un entier hors de la plage i64 de SQLite.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "La ligne de sauvegarde contient une valeur numérique non prise en charge.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "Il manque une colonne obligatoire dans la ligne de sauvegarde.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "La ligne de sauvegarde contient null dans une colonne obligatoire.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Impossible d'importer la ligne de sauvegarde pour.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID":
    "Ligne de sauvegarde non valide pour.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "La ligne de sauvegarde doit être un objet.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE":
    "Impossible de lire la ligne de sauvegarde.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "Charge utile de table de sauvegarde manquante pour.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "L'ensemble des tables de la sauvegarde ne correspond pas au catalogue de restauration actuel.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "La ligne de sauvegarde contient un horodatage obligatoire vide.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "La vérification des migrations de la base de données a échoué ; migrations en attente.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "La restauration d'un répertoire de sauvegarde préparé n'est prise en charge que pour PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE ne contenait pas de mot de passe.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "Impossible de lire SCRYER_DB_PASSWORD_FILE.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "L'URL du stockage PostgreSQL doit inclure un nom de base de données.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "L'URL du stockage PostgreSQL doit inclure un hôte.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Impossible de définir le mot de passe PostgreSQL dans l'URL du stockage.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "Le stockage PostgreSQL nécessite SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE ou un mot de passe dans l'URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "L'URL du stockage PostgreSQL doit inclure un sslmode explicite.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "Le mode SSL PostgreSQL n'est pas pris en charge.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "Impossible de définir le nom d'utilisateur PostgreSQL dans l'URL du stockage.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "Le stockage PostgreSQL nécessite SCRYER_DB_USER ou un nom d'utilisateur dans l'URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Impossible d'encoder la charge utile de l'événement de domaine restauré.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Impossible de compacter l'explication de release restaurée.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Impossible d'encoder l'explication de release restaurée.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "Une explication de release restaurée présente est encodée comme null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "La valeur restaurée contient du JSON non valide.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "Une valeur restaurée obligatoire est null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "Le nombre de lignes de la table restaurée ne correspond pas à la sauvegarde.",
  "error.reason.DATASTORE_URL_INVALID": "SCRYER_DB_URL non valide.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "L'URL du stockage doit utiliser SQLite ou PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "Un type de changement de contexte de découverte n'est pas pris en charge.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "La mise en avant de l'accueil de la découverte est introuvable.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "Le rechargement incrémental de la découverte aboutit à plus de 250 sujets modifiés, au-delà de la limite de SMG.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "Un changement de découverte en attente a un JSON de sujet précédent non valide.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "Un changement de découverte en attente a un JSON de sujet brut non valide.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "Il manque le JSON de sujet brut d'un changement de découverte en attente.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "Il manque la clé de sujet d'un changement de découverte en attente.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "Il manque la clé de sujet précédente d'une nouvelle correspondance de découverte en attente.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "Il manque la clé de sujet d'un retrait de découverte en attente.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "JSON de configuration du client de téléchargement non valide.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "JSON de configuration du client de téléchargement non valide.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Les correspondances de chemins distants enregistrées ne sont pas valides.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "Une ligne de correspondance de chemin distant répète un chemin distant déjà associé.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Chaque ligne de correspondance de chemin distant doit utiliser le format REMOTE => LOCAL.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "Le chemin local d'une correspondance de chemin distant doit être absolu.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "Le chemin distant d'une correspondance de chemin distant ne peut pas se terminer par une espace.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "Le chemin distant d'une correspondance de chemin distant ne peut pas commencer par une espace.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "Il manque le chemin local d'une ligne de correspondance de chemin distant.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "Il manque le chemin distant d'une ligne de correspondance de chemin distant.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Aucune installation de ce plugin n'est en cours.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "L'épisode est introuvable.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "Vous n'avez pas accès à cette bibliothèque.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "Le compte externe est déjà lié à une autre identité du fournisseur.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "Ce compte est déjà lié à un autre utilisateur.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "La version d'API de l'application externe n'est pas prise en charge.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Impossible de déterminer la version de l'application externe.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "L'application externe n'a pas indiqué de version d'API.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "L'URL source a un hôte non valide.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "La session d'importation n'existe plus. Connectez-vous de nouveau.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "L'URL source appartient à une autre application.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID":
    "L'URL source n'est pas valide.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "L'URL source ne doit pas contenir de chaîne de requête ni de fragment.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Impossible de joindre l'application source. Vérifiez l'URL et qu'elle est bien en cours d'exécution.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "L'application source a rejeté la clé d'API.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Trop de requêtes vers l'application source. Réessayez dans un instant.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "L'application source ne propose pas l'API attendue. Vérifiez l'URL et son chemin de base.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "L'application source a renvoyé une réponse que Scryer n'a pas pu lire.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "L'application source a renvoyé plus de données que Scryer n'en accepte.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "Cette demande d'importation de règles n'est pas valide.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "Cette importation a déjà été lancée avec une autre source. Lancez une nouvelle importation.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "Cette importation de règles n'existe pas ou appartient à un autre utilisateur.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Trop d'importations de règles sont en cours. Attendez que l'une d'elles se termine.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "Une clé d'API est requise pour cette source.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer ne sait pas encore convertir les règles de cette source.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Impossible de lire les règles de l'application source.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "La source contient plus de règles qu'une importation n'en accepte.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "L'importation de règles a été interrompue avant la fin.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "Une règle portant ce nom existe déjà ; elle a donc été ignorée.",
  "error.reason.RULE_IMPORT_ITEM_FAILED":
    "Cette règle n'a pas pu être importée.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Certains profils de qualité n'ont pas pu être lus depuis la source.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "La source fait référence à plus d'applications connectées qu'une importation n'en lit.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "Ce format personnalisé utilise des conditions que Scryer ne peut pas convertir ; aucune règle n'a donc été enregistrée.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "Ce format personnalisé n'a pas pu être lu ; aucune règle n'a donc été enregistrée.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Les profils de qualité notent ce format différemment et Scryer ne peut pas en faire correspondre certains à un seul profil de qualité Scryer. La règle vaut 0 jusqu'à ce que vous la vérifiiez.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer n'a pas pu préparer l'importation à partir de ses propres paramètres. Aucune règle n'a été enregistrée.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "Le score suit le profil de qualité Scryer portant le même nom.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Tous les profils de qualité notent ce format 0 ; la règle vaut donc 0.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "Ce groupe de règles n'a pas pu être traduit ; il a donc été enregistré comme règle de départ à terminer manuellement.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr a renvoyé plus de données qu'une importation n'en lit.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Les groupes de règles de Maintainerr n'ont pas pu être lus.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Le catalogue de règles de Maintainerr n'a pas pu être lu.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr contient plus de groupes de règles qu'une importation n'en accepte.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "Les profils de qualité Sonarr ou Radarr renvoyés par Maintainerr n'ont pas pu être lus.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "Cette version de l'application externe n'est pas prise en charge ; une version majeure plus récente est requise.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Impossible de revendiquer une racine de bibliothèque comme dossier de titre.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Impossible de comparer le dossier à un dossier appartenant à un autre titre.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Impossible d'inspecter un dossier appartenant à un autre titre.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Impossible d'inspecter le dossier du titre.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Impossible de résoudre le dossier du titre.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "Le dossier appartient déjà à un autre titre.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "Le dossier enregistré du titre est une racine de bibliothèque, pas un dossier de titre ; corrigez d'abord le dossier du titre.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "Le dossier chevauche un dossier appartenant à un autre titre.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Impossible de revendiquer un dossier de titre situé hors des racines de sa bibliothèque.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "La destination de restauration depuis la corbeille chevauche le dossier d'un autre titre ; les fichiers de la corbeille ont été conservés.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Le chemin de restauration depuis la corbeille se trouve hors du dossier actuel du titre ; résolvez le changement de dossier avant de restaurer.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "Ce titre possède déjà un autre dossier.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "Le dossier du titre a changé pendant l'enregistrement. Rechargez et réessayez.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "Le dossier du titre doit être un chemin absolu sans remontée vers un dossier parent.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "Le lecteur ou le volume du dossier du titre est absent.",
  "error.missingDriveNamed":
    "Le dossier du titre {{titleFolder}} est inaccessible : le lecteur ou le volume {{missingDrive}} est absent.",
  "error.weaverVersionUnsupportedNamed":
    "Les torrents nécessitent Weaver {{requiredVersion}} ou une version plus récente ; ce Weaver indique la version {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "Un lien créé à la destination n'a pas pu être prouvé comme étant la source et n'a pas pu être supprimé ; il se trouve donc toujours à {{leftBehindPath}}. La source a été conservée ; vérifiez ce chemin avant de réessayer.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Le chemin du dossier du titre est requis.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "Une racine multimédia configurée est vide.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "Une racine multimédia configurée n'est pas un répertoire.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "Une racine multimédia configurée est un lien symbolique.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "Une racine multimédia configurée est indisponible.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "Une racine multimédia configurée est illisible.",
  "error.reason.HTTP_API_EXPLORER_DISABLED":
    "L'explorateur d'API est désactivé.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Mode d'accès à l'explorateur d'API en double.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Mode d'accès à l'explorateur d'API non valide.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "La session de l'explorateur d'API a changé.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "L'explorateur d'API nécessite une session web.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "En-tête d'autorisation non valide.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "L'archive de sauvegarde est introuvable.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "L'autorisation de téléchargement de la sauvegarde n'est pas valide.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Une autorisation de téléchargement de la sauvegarde est requise.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID":
    "Nom de fichier de sauvegarde non valide.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "Les métadonnées de la sauvegarde sont introuvables.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Le ticket de téléchargement de sauvegarde n'est pas accepté dans la requête.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Demande de téléchargement de release non valide.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "Les données initiales de l'administrateur par défaut ont changé pendant l'amorçage.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "Une clé d'API avec cet identifiant de recherche n'est pas gérée par l'environnement.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "La session d'authentification a été invalidée.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED":
    "Le compte Emby est désactivé.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "L'administrateur Emby ne peut pas lister les clés d'API.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Identifiant d'avatar Emby non valide.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID":
    "L'URL de base d'Emby n'est pas valide.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "L'URL de base d'Emby ne peut pas contenir de segments de chemin.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "L'URL de base d'Emby doit être une URL HTTP(S) absolue sans identifiants, requête ni fragment.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Identifiants Emby Connect non valides.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Le compte Emby Connect ne peut pas accéder au serveur configuré.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "La connexion Emby Connect a échoué.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID":
    "Identifiants Emby non valides.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "L'identifiant Emby n'est pas valide.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "L'URL du point de terminaison Emby n'est pas valide.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Le compte Emby doit être un administrateur local.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "L'identité du serveur Emby ne correspond pas à la connexion enregistrée.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "L'URL fournie n'est pas un serveur Emby.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "La clé d'API Emby n'est pas valide ou ne permet pas de lister les utilisateurs.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "La vérification de l'utilisateur Emby a échoué.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "L'identité du compte externe doit être présente lors de la revendication.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Le compte externe est introuvable.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Le compte Jellyfin doit être administrateur pour créer une clé d'API Scryer.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Identifiants d'administrateur Jellyfin non valides.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Le jeton d'administrateur Jellyfin ne permet pas de lister les clés d'API.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "La clé d'API Jellyfin est indisponible.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "L'URL de clé d'API Jellyfin n'est pas valide.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "La clé d'API Jellyfin n'est pas valide ou n'a pas accès à la liste des utilisateurs.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "L'URL d'authentification Jellyfin n'est pas valide.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "L'URL de base de Jellyfin n'est pas valide.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "L'URL de base de la connexion Jellyfin ne doit pas contenir de requête ni de fragment.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Identifiants Jellyfin non valides.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "L'URL fournie ne s'est pas identifiée comme un serveur Jellyfin.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "L'URL des informations système Jellyfin n'est pas valide.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "L'URL des utilisateurs Jellyfin n'est pas valide.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "L'identifiant d'utilisateur Jellyfin n'est pas valide.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "La clé d'API Jellyfin n'est pas valide ou ne permet pas de lister les utilisateurs.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "L'URL d'utilisateur Jellyfin n'est pas valide.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "La vérification de l'utilisateur Jellyfin a échoué.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Impossible de supprimer la dernière méthode de connexion disponible.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "Le défi de vérification de connexion est introuvable.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "L'URL de base du serveur multimédia n'est pas valide.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "L'actualisation du serveur multimédia nécessite une clé d'API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "L'analyse du catalogue du serveur multimédia nécessite une clé d'API.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "La lecture d'un signal du serveur multimédia nécessite un identifiant d'utilisateur du fournisseur.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Le client OAuth est désactivé ou indisponible.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "L'autorisation OAuth est introuvable.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "La session de suppression de passkey n'est plus à jour.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "La session d'enregistrement de passkey n'est plus à jour.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Le changement de mot de passe n'est plus requis.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID":
    "Jeton d'authentification Plex non valide.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Le jeton d'authentification Plex est requis.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "L'actualisation Plex nécessite un serveur sélectionné.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "L'analyse du catalogue Plex nécessite un serveur sélectionné.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Le compte Plex n'a pas accès au serveur configuré.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Le jeton Plex n'est pas valide ou ne permet pas de lister les utilisateurs.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "La session de remplacement des codes de récupération n'est plus à jour.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "Le défi TOTP est introuvable.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "L'identifiant TOTP est introuvable.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "La session de désactivation TOTP n'est plus à jour.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "La session d'enregistrement TOTP n'est plus à jour.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "L'utilisateur est introuvable.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "Les paramètres d'interface de l'utilisateur sont introuvables.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Le défi WebAuthn est introuvable.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "L'identifiant WebAuthn est introuvable.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "Le flux d'importation actif est introuvable.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Limite de répertoires ou de profondeur dépassée lors de la détection des archives.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Limite d'entrées dépassée lors de la détection des archives.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Une entrée de l'archive sort du répertoire d'extraction.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "Les archives du téléchargement sont en cours d'extraction ; l'importation les attend.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "Le dossier d'extraction du téléchargement contient quelque chose que Scryer n'a pas créé pour lui ; il est laissé en place. Videz-le, puis relancez l'importation.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "Une extraction précédente des archives du téléchargement a échoué ; la prochaine tentative n'est pas encore prévue.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "L'extraction des archives du téléchargement a échoué ; l'importation réessaiera plus tard.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "L'extraction des archives du téléchargement a pris trop de temps ; l'importation réessaiera plus tard.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "L'extraction des archives du téléchargement a échoué à chaque tentative ; relancez l'importation pour réessayer.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "L'extraction des archives du téléchargement a été bloquée précédemment ; relancez l'importation pour réessayer.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Téléchargé, mais le fichier n'était pas meilleur que celui déjà présent dans la bibliothèque. Bloqué sur tous les indexeurs pour ne pas être téléchargé de nouveau.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "L'extraction de l'archive nécessite une destination d'importation résolue avant la préparation de la sortie.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "L'archive contient des archives imbriquées sur plus de 2 niveaux.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "L'archive contient plus de 16 archives imbriquées.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "L'archive correspond à un titre, mais ses fichiers extraits n'ont pas pu être déplacés vers la destination du titre sans copie.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "Le répertoire de sortie de l'archive ne se trouve pas dans l'espace de préparation.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "Le plugin d'archives ne prend pas en charge l'extraction de ce format d'archive.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "La sortie du manifeste du plugin d'archives n'est pas un fichier ordinaire.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "Le manifeste du plugin d'archives indique une taille différente pour un fichier extrait.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "La sortie du plugin d'archives contient un lien symbolique.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "La sortie du plugin d'archives contient trop de répertoires.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "La sortie du plugin d'archives contient trop d'entrées.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "La sortie du plugin d'archives contient trop de fichiers.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "La sortie du plugin d'archives dépasse la limite de 2 Tio.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "La sortie du plugin d'archives n'est pas un fichier ordinaire.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "La sortie du plugin d'archives est trop volumineuse.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "L'archive correspond à un titre mais n'a pas pu être extraite de nouveau dans la destination du titre.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "La source de l'archive se trouve dans sa propre sortie d'extraction.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Les métadonnées de la source de l'archive sortent de son répertoire source.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Les métadonnées de la source de l'archive dépassent la limite d'entrées.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Les métadonnées de la source de l'archive doivent identifier un fichier ordinaire.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "La source de l'archive n'est pas un répertoire ordinaire.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "La source de l'archive ne doit pas être un lien symbolique.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "Le répertoire de sortie de préparation de l'archive n'est pas vide.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Les résultats de la vérification d'import Sonarr ou Radarr ne sont plus disponibles. Relancez la vérification.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "L'importation a changé pendant la demande de nouvelle tentative ; actualisez son historique.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "Le nettoyage enregistré n'a pas d'attribution de routage valide.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "Le localisateur de nettoyage est réutilisé ou l'identité est ambiguë.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "L'état de nettoyage enregistré n'est pas valide.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "Refus de supprimer la racine de sortie du client de téléchargement.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "Refus de supprimer le contenu du client de téléchargement, car il chevauche une racine de bibliothèque configurée.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "Le client n'indique aucun téléchargement terminé ; une nouvelle tentative d'importation ne peut pas relancer un téléchargement en échec ou actif.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "L'identifiant de tâche du client appartient désormais à un autre téléchargement ; utilisez l'importation manuelle pour les fichiers conservés.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "Le sous-titre signalé par le client n'est pas un fichier ordinaire.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "Le sous-titre signalé par le client est un point d'analyse.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "Le client a renvoyé une autre identité de téléchargement ; actualisez et réessayez.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "Le téléchargement terminé n'a pas encore été observé ; libérez de nouveau une fois qu'il l'aura été.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "La source terminée n'a pas d'identité de téléchargement fiable ; utilisez l'importation manuelle.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "La copie a été conservée à sa destination, car la source ne contient plus le fichier.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Impossible de déterminer si la destination existante est le fichier source lui-même. Rien n'a été supprimé. Si un chemin conservé est affiché, la source s'y trouve au lieu de se trouver sous son propre nom.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "La destination existante est le fichier source lui-même ; supprimer la source supprimerait donc la seule copie. Rien n'a été supprimé.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "Un fichier que cette importation n'a pas placé se trouve déjà à la destination. Rien n'y a été remplacé.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Les cibles d'importation d'un disque doivent correspondre exactement à ses correspondances d'épisodes explicites.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "La sélection d'un disque ne peut pas inclure une cible d'épisode ou de film de série distincte.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Sélection de disque non valide ou limite de correspondances dépassée.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Les titres de disque nécessitent des correspondances explicites et distinctes vers un seul épisode.",
  "error.reason.IMPORT_DISK_FULL":
    "L'espace disque est insuffisant pour importer le fichier.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "Ce téléchargement est déjà en cours d'importation.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "Le téléchargement est déjà réglé ; actualisez son historique.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "Ce téléchargement attend le rapprochement d'une nouvelle tentative d'importation.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "Le téléchargement est occupé ou l'importation a changé ; actualisez et réessayez.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Le téléchargement terminé du client de téléchargement n'est pas disponible pour le nettoyage du contenu.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "La configuration du client de téléchargement ne correspond plus à cette source ; utilisez l'importation manuelle.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "Le client de téléchargement est introuvable.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "La correspondance de chemins du client de téléchargement a une racine locale inutilisable.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "Le point de contrôle de nettoyage du contenu du client de téléchargement n'est pas un répertoire.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "Le nettoyage du contenu du client de téléchargement nécessite un identifiant de client configuré.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "Le chemin du contenu du client de téléchargement doit être absolu.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "Le chemin du contenu du client de téléchargement n'est ni un fichier, ni un répertoire, ni un lien symbolique.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "Le chemin du contenu du client de téléchargement se trouve hors de la racine de sortie du client.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "Le chemin du contenu du client de téléchargement passe par un lien symbolique.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "Le téléchargement a échoué ; relancez le téléchargement avant d'importer.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "Le téléchargement contient plus de 256 jeux d'archives.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "Ce téléchargement n'a pas encore d'identité stable ; ses sources restent retenues.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "Une importation de ce téléchargement n'a aucun titre par rapport auquel autoriser sa libération.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "Le répertoire du contenu téléchargé n'est plus un véritable répertoire.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "Le répertoire du contenu téléchargé contient trop d'entrées pour être inventorié en toute sécurité.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "Une entrée de l'inventaire du contenu téléchargé n'est pas un chemin relatif sûr.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "L'état actuel du téléchargement dans le client n'a pas pu être établi ; réessayez lorsque son historique sera disponible.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "Ce téléchargement est toujours en cours d'importation ; libérez ses sources une fois celle-ci terminée.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "Vous n'avez accès à aucune bibliothèque.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED":
    "L'épisode n'a pas pu être chargé.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "L'épisode est introuvable.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Les disques épisodiques nécessitent des correspondances de titres de lecture ; les disques de films ne peuvent pas être associés à des épisodes.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "La configuration de l'importation externe liste la même entrée plusieurs fois.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "instanceId en double dans la configuration de l'importation externe.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "Le brouillon de secret de la configuration de l'importation externe ne peut pas être vide ; effacez plutôt le brouillon.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "Un secret de la configuration de l'importation externe est trop long.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "Un secret de la configuration de l'importation externe ne peut pas être vide.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "La configuration de l'importation externe prend en charge au plus 500 remplacements de chaque type.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "La configuration de l'importation externe prend en charge au plus 25 clés d'API d'instance.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "L'espace de travail de l'archive extraite n'est pas accessible.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "Le fichier source est introuvable.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "Le contenu du fichier a changé depuis l'importation ; la source et l'entrée du client sont conservées.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "Le nettoyage du contenu du fichier nécessite une propriété durable de la tâche.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "La propriété du contenu du fichier n'est pas vérifiée ; la source et l'entrée du client sont conservées.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "La récupération dont provient ce téléchargement n'a pas pu être résolue ; libérez de nouveau une fois que ce sera possible.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "La vidéo importée n'a pas de radical de nom de fichier.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "La vidéo importée n'a pas de répertoire parent.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Quota disque insuffisant pour les sous-titres scene ; l'espace de travail est conservé.",
  "error.reason.IMPORT_IO_FAILED":
    "L'opération sur le système de fichiers a échoué.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "Vous n'avez pas accès à cette bibliothèque.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "Les identifiants des candidats d'importation manuelle doivent être uniques.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "L'identifiant du candidat d'importation manuelle est requis.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "Au moins un candidat d'importation manuelle est requis.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "Une cible d'épisode de l'importation manuelle n'appartient pas à ce titre.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "La cible d'épisode de l'importation manuelle est indisponible.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "Le fichier d'importation manuelle doit avoir un nom de fichier.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Le fichier d'importation manuelle se trouve hors de la racine source de confiance.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Le chemin du fichier d'importation manuelle se trouve hors de la racine source de confiance.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Le fichier d'importation manuelle n'est pas accessible.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Une correspondance d'import manuel peut cibler un épisode ou un film lié, pas les deux.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Une correspondance d'import manuel doit cibler un épisode ou un film lié.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Le chemin d'importation manuelle n'est pas accessible.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "L'auteur de la demande d'importation manuelle n'existe plus.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "Il manque l'auteur de la demande d'importation manuelle.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "Une cible de film de série de l'importation manuelle n'appartient pas à ce titre.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "La cible de film de série de l'importation manuelle est indisponible.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "La source de l'importation manuelle a une identité de téléchargement canonique en conflit.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "La source de l'importation manuelle n'est pas un fichier.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "La racine source de l'importation manuelle n'est ni un fichier ni un répertoire.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "La racine source de l'importation manuelle est requise.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "La racine source de l'importation manuelle n'est pas accessible.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Le titre de l'importation manuelle ne correspond pas à la soumission Scryer qui a récupéré ce téléchargement.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "Le titre choisi manuellement n'est pas celui pour lequel ce téléchargement a été soumis.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "Un épisode de disque associé n'appartient plus au titre de l'importation.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Le fichier multimédia a changé avant la publication des métadonnées d'importation.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND":
    "Le fichier multimédia est introuvable.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Impossible de mettre à niveau ce fichier en toute sécurité, car aucune racine multimédia configurée n'a pu être résolue.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Plusieurs sous-titres scene correspondent à la même destination ; les sources sont conservées.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "Une tentative d'importation plus récente possède ce téléchargement ; actualisez son historique.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "Cette importation ne retient pas ses sources.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "Aucune tentative d'importation terminée n'est disponible pour réessayer ; utilisez l'importation manuelle.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "L'identité de nettoyage NZBGet a changé.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "Le retrait de l'historique NZBGet supprimerait des données conservées ou non vérifiées.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "Le parent de suppression native NZBGet est indisponible.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "Le chemin de suppression native NZBGet n'est pas vérifié.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Les informations de nettoyage NZBGet de ce téléchargement ne sont plus disponibles.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Refus de mettre à niveau, car l'ancien fichier se trouve hors des racines multimédias actuelles ; gardez l'ancienne racine configurée jusqu'à ce que les fichiers existants soient déplacés, remplacés ou supprimés.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "La propriété du répertoire de contenu n'est pas vérifiée ; refus de supprimer un répertoire partagé.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "Le contenu chevauche une racine de corbeille.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "Le chemin du contenu du client de téléchargement ne doit pas être une racine du système de fichiers ni contenir de remontée.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "Le système de fichiers a refusé l'accès à l'importation.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Les résultats de la vérification d'import Prowlarr ne sont plus disponibles. Relancez la vérification.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "L'enregistrement d'importation est en conflit avec l'identité de sa source terminée ; utilisez l'importation manuelle.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Refus de mettre à niveau, car aucun paramètre de corbeille n'a pu être résolu pour la racine de l'ancien fichier.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Refus de remplacer l'ancien fichier pendant la mise à niveau, car ce n'est pas un fichier ordinaire.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Libérer ces sources libère aussi une importation pour un titre dont vous ne pouvez pas résoudre les importations.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "L'importation est introuvable.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "Cette nouvelle tentative d'importation est déjà en cours ou attend un rapprochement.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "L'enregistrement d'importation à réessayer est introuvable.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Les nouvelles tentatives automatiques d'importation se sont arrêtées : les tentatives répétées n'ont pas progressé. Relancez l'importation une fois la cause corrigée.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "La sélection de disque enregistrée a changé avant la publication des métadonnées d'importation.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Limite de taille cumulée des sous-titres scene dépassée ; l'espace de travail est conservé.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "Le contexte de livraison des sous-titres scene est indisponible.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "La destination du sous-titre scene existe déjà avec un contenu différent ; la source est conservée.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Limite d'entrées du répertoire des sous-titres scene dépassée.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Limite d'imbrication du répertoire des sous-titres scene dépassée.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Limite du nombre de fichiers de sous-titres scene dépassée ; l'espace de travail est conservé.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Le descripteur du sous-titre scene se trouve hors de son espace de travail ou est un point d'analyse.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Le chemin du descripteur du sous-titre scene n'est pas de l'UTF-16 valide.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Le sous-titre scene se trouve hors de son espace de travail.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Le sous-titre scene n'est pas un fichier ordinaire de taille limitée.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Le sous-titre scene n'est pas un fichier ordinaire.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Composant de chemin de sous-titre scene non valide.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Le chemin du sous-titre scene contient un lien symbolique.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Chemin de sous-titre scene non valide.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Le chemin du sous-titre scene n'a pas de nom de fichier.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Limite de taille du sous-titre scene dépassée.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "La préparation des sous-titres scene nécessite un espace de travail d'archive dédié.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "L'espace de préparation des sous-titres scene est indisponible.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "L'identité de l'espace de travail des sous-titres scene a changé.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Les scripts planifiés nécessitent une planification.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Le script est introuvable.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "Le déclencheur d'un script ne peut pas être modifié après sa création.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "Le téléchargement source a échoué.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "La source de l'importation manuelle est indisponible.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Seules les importations en échec ou ignorées peuvent être relancées.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Refus de remplacer l'ancien fichier pendant la mise à niveau, car c'est un lien symbolique.",
  "error.reason.IMPORT_UNAVAILABLE": "L'importation ne peut plus être annulée.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH":
    "Chemin d'entrée d'archive dangereux.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "Le fichier existant a été conservé, car la préparation de son remplacement a échoué.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Refus de mettre à niveau, car le chemin de la corbeille n'est pas sûr.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "Vous n'avez pas l'autorisation d'effectuer cette action.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "La clé d'API semble être une valeur masquée ; saisissez la vraie clé.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Attribuez un indexeur pour tester HTTP/3 CONNECT via sa destination.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "L'URL de base ne doit pas contenir d'identifiants intégrés.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "L'URL de base doit inclure un hôte.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "L'URL de base doit utiliser http ou https.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Les proxys de résolution de défis n'acceptent ni nom d'utilisateur ni mot de passe.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED":
    "L'identifiant du client est requis.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "Le nom du client ne peut pas être vide.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED":
    "Le type de client est requis.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "Ce téléchargement est déjà en cours de traitement.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "Le téléchargement est déjà résolu ; rien à ignorer.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "La configuration du client de téléchargement n'est pas valide.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "La configuration du client de téléchargement est introuvable.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "Le client de téléchargement ne prend pas en charge toutes les familles de protocoles requises par l'indexeur.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "Ce client de téléchargement ne prend pas en charge les nouvelles tentatives avec mot de passe.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "Au moins un champ du client de téléchargement doit être fourni.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "L'identifiant de l'élément du client de téléchargement est requis.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "Le nom du client de téléchargement est requis.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Ce type de client de téléchargement n'est pas pris en charge.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "Ce téléchargement n'est pas dans un état permettant de l'importer manuellement pour le moment.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "La soumission du téléchargement est introuvable.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "Le téléchargement n'est plus disponible pour l'importation manuelle.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Activez ce proxy avant de tester sa route sortante.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "Un champ obligatoire est vide.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Les sources retenues n'ont pas pu être réglées.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "Le point de terminaison HTTP/3 CONNECT doit être https://host[:port] sans chemin, requête ni fragment.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT nécessite un point de terminaison https.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "L'URL de base du proxy HTTP doit utiliser http ou https.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "L'identifiant de configuration de l'indexeur est requis.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "La configuration de l'indexeur n'est pas valide.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Les paramètres de l'indexeur doivent être un objet JSON.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "La configuration de l'indexeur est introuvable.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "Le test de connexion de l'indexeur n'a pas renvoyé de document caps Newznab valide.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Le test de connexion de l'indexeur a échoué.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Le test de connexion du client de téléchargement a échoué.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "L'indexeur est injoignable.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "L'URL de connexion de l'indexeur est requise.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "Cet indexeur ne prend pas en charge les torrents ; aucun profil de partage ne peut donc lui être attribué.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "Au moins un champ d'indexeur doit être fourni.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED":
    "L'identifiant de l'indexeur est requis.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "Le nom de l'indexeur ne peut pas être vide.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Le plugin d'indexeur déclare plus d'un champ d'URL de connexion.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "Le fournisseur d'indexeur ne déclare aucune famille de protocoles prise en charge.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "Ce type de fournisseur d'indexeur n'est pas pris en charge.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "Le fournisseur d'indexeur est indisponible.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "L'indexeur a rejeté la requête.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Les paramètres de l'indexeur ont changé pendant la validation ; rechargez et testez de nouveau.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "Vous n'avez pas accès à cette bibliothèque.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Les indexeurs enfants gérés ne peuvent pas être synchronisés directement.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Les indexeurs enfants gérés sont contrôlés par la synchronisation de leur parent.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Les indexeurs enfants gérés sont contrôlés par la synchronisation de leur parent et ne peuvent pas être modifiés directement.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "Un indexeur enfant géré nécessite une clé d'enfant.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "Un indexeur enfant géré nécessite un parent.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "Le plan des enfants gérés liste la même clé d'enfant plusieurs fois.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Chaque entrée d'indexeur enfant géré nécessite une clé enfant.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "Un enfant géré nécessite un nom.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "Un enfant géré nécessite un type de fournisseur.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "Le routage des enfants gérés liste la même portée plusieurs fois.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "Une portée de routage d'enfant géré n'est pas prise en charge.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Les indexeurs gérés ne peuvent pas utiliser de proxy ; l'application gestionnaire se charge de la résolution des défis.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "Le candidat d'importation manuelle est indisponible.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Les fichiers d'importation manuelle ne sont plus disponibles.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "La sélection d'importation manuelle a changé ; rouvrez la boîte de dialogue d'importation.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "Le titre de la sélection d'importation manuelle est indisponible.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "La sélection d'importation manuelle est indisponible ; rouvrez la boîte de dialogue d'importation.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Le titre de l'importation manuelle ne correspond pas à la soumission Scryer qui a récupéré ce téléchargement.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "Un client de téléchargement associé n'existe plus.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Le nombre maximal de requêtes par minute doit être d'au moins 1, ou vide pour aucune limite.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Le nombre maximal de requêtes par minute se définit sur chaque indexeur géré, pas sur l'indexeur qui les synchronise.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "La limite mensuelle de requêtes configurée localement pour cet indexeur est atteinte.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "La limite mensuelle de récupérations configurée localement pour cet indexeur est atteinte.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "L'utilisation mensuelle de l'indexeur n'a pas pu être vérifiée durablement ; la requête a été refusée.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Les limites mensuelles de requêtes et de récupérations doivent être des nombres entiers positifs, ou vides pour aucune limite.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "Le plancher de seeders minimum ne peut pas être négatif.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "Une entrée DNS n'est pas une adresse de serveur DNS ; la ligne `DNS` attend des adresses IP.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "Aucun client de gestion d'indexeurs n'est disponible pour ce type de fournisseur.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "Aucun fournisseur d'indexeur n'est disponible pour ce type de fournisseur.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Seuls les tunnels SSH acceptent une phrase secrète de clé privée.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Seuls les proxys à tunnel SSH épinglent une clé d'hôte.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Seuls les tunnels acceptent une clé privée.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Une nouvelle tentative avec mot de passe nécessite un client de téléchargement précis.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "Le plugin a renvoyé des champs de configuration non valides.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "La clé privée doit être un bloc PEM commençant par -----BEGIN et se terminant par -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "Ce type de fournisseur ne prend pas en charge la synchronisation d'enfants gérés.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Le type de fournisseur ne peut pas être vide.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Les indexeurs Prowlarr ne peuvent pas utiliser de résolveurs de défis ; Prowlarr se charge de la gestion des défis.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Les parents de gestion Prowlarr ne peuvent pas recevoir de profil de partage.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Les parents de gestion Prowlarr ne peuvent pas être associés à un client de téléchargement.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Les proxys de ce type n'utilisent pas de protocole de résolution de défis.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "L'URL de base du proxy doit inclure un hôte.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "L'URL de base du proxy n'est pas valide. Saisissez une URL complète avec un schéma pris en charge, un hôte et un port.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "L'URL de base du proxy est requise.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "La configuration du proxy est introuvable.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "Le proxy est attribué à des clients de téléchargement activés.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "Le proxy est attribué à des indexeurs activés.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "La configuration du proxy est attribuée à un ou plusieurs clients de téléchargement.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "La configuration du proxy est attribuée à un ou plusieurs indexeurs.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "L'identifiant de configuration du proxy est requis.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "La configuration du proxy est introuvable.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "Les identifiants du proxy ne sont pas valides.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Le proxy est désactivé pour ce client de téléchargement.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "Le proxy est désactivé pour cet indexeur.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "Au moins un champ de proxy doit être fourni.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "Le nom du proxy est requis.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Le mot de passe du proxy nécessite un nom d'utilisateur.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Le délai d'expiration du proxy doit être compris entre 1 et 120 secondes.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "L'URL de base du proxy ne doit pas contenir d'identifiants ; utilisez les champs nom d'utilisateur et mot de passe.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Le DNS distant ne s'applique qu'aux proxys SOCKS.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "Au moins un champ de profil de partage doit être fourni.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "L'identifiant du profil de partage est requis.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Le profil de partage est introuvable.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "Le profil de partage est toujours attribué à un indexeur ou à un client de téléchargement.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "Les proxys SOCKS4 ne transportent pas d'identifiants ; utilisez SOCKS5 pour un proxy authentifié.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "L'URL de base du proxy SOCKS4 doit utiliser socks4 ou socks4a.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Les schémas socks5h:// et socks4a:// résolvent les noms au niveau du proxy. Utilisez socks5:// ou socks4:// pour les résoudre localement.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "L'URL de base du proxy SOCKS5 doit utiliser socks5 ou socks5h.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "La clé privée SSH n'a pas pu être lue.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "Les tunnels SSH n'acceptent pas de mot de passe ; utilisez une clé privée Ed25519 ou ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "Les tunnels SSH nécessitent une clé privée Ed25519 ou ML-DSA.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "Les tunnels SSH nécessitent un nom d'utilisateur.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "L'URL de base du tunnel SSH doit utiliser ssh.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Le protocole de proxy enregistré ne correspond pas à son fournisseur.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "L'URL de test doit utiliser HTTP ou HTTPS et ne contenir aucun identifiant.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "Ce téléchargement suivi est en cours de traitement.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "Le téléchargement suivi est introuvable.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Seul un téléchargement dont l'importation est bloquée ou en échec peut être ignoré.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "La MTU du tunnel est hors de la plage autorisée.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "L'adresse de l'interface WireGuard n'est pas valide.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "Les tunnels WireGuard nécessitent au moins une adresse d'interface ; copiez la ligne `Address` de la configuration WireGuard (par exemple `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "L'URL de base WireGuard doit utiliser wireguard.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Seuls les tunnels WireGuard acceptent une clé publique de pair, une clé pré-partagée, des adresses de tunnel, des serveurs DNS, une MTU ou un keepalive.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "Les clés WireGuard ne sont pas valides.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "Les tunnels WireGuard s'authentifient avec des clés, pas avec un nom d'utilisateur ou un mot de passe.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "Les tunnels WireGuard n'ont aucune clé d'hôte à réinitialiser.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "Les tunnels WireGuard nécessitent la clé publique du pair issue de la section `[Peer]`.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "Les tunnels WireGuard nécessitent une clé privée ; les clés WireGuard font 32 octets en base64, exactement comme `wg genkey` les affiche (44 caractères se terminant par `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Les tâches de récupération de release doivent être lancées depuis la mutation de récupération.",
  "error.reason.JOB_TASK_FAILED": "La tâche en arrière-plan demandée a échoué.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Les tâches de recherche d'acquisition doivent être lancées depuis la mutation de recherche d'acquisition.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "Vous n'avez pas l'autorisation d'effectuer cette action.",
  "error.reason.JOB_ALREADY_RUNNING": "Cette tâche est déjà en cours.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Les tâches de mise à niveau de l'application doivent être lancées depuis la mutation de mise à niveau de l'application.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "L'encodage des illustrations est en cours d'arrêt.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "L'actualisation de la bibliothèque en arrière-plan est temporairement désactivée.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "L'exécution de tâche personnalisée ne désigne aucun script.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "Une exécution de tâche personnalisée nécessite l'identifiant du script planifié à exécuter.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "La découverte incrémentale nécessite une génération active.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "La découverte incrémentale nécessite une empreinte précédente.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "Le vidage de la corbeille est déjà en cours.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Le remplissage rétroactif des empreintes complètes est en cours d'arrêt.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "Vous n'avez pas accès à cette bibliothèque.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Les tâches de suppression de bibliothèque doivent être lancées en supprimant la bibliothèque.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Les opérations d'emplacement doivent être lancées depuis la mutation d'opération d'emplacement.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Les tâches de suppression de fichiers multimédias doivent être lancées depuis la mutation de suppression de fichier multimédia.",
  "error.reason.JOB_NO_LIBRARIES":
    "Cette tâche n'a aucune bibliothèque sur laquelle s'exécuter.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "Cette tâche ne peut s'exécuter que selon sa planification configurée.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Refus de restaurer cette entrée de la corbeille, car son chemin d'origine se trouve hors des racines de la bibliothèque.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Les lots de la corbeille ne peuvent pas inclure le même élément plusieurs fois.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Les lots de la corbeille sont limités à 250 éléments.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Sélectionnez au moins un élément de la corbeille.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND":
    "L'entrée de la corbeille est introuvable.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "Une opération est déjà en cours pour cette entrée de la corbeille.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Les tâches de purge de la corbeille doivent être lancées depuis la mutation de la corbeille.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "Une restauration est déjà en cours pour cette entrée de la corbeille.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "Une restauration depuis la corbeille est déjà en cours pour l'une des destinations sélectionnées.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Les tâches de restauration depuis la corbeille doivent être lancées depuis la mutation de restauration.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "L'aperçu de restauration depuis la corbeille est obsolète ; revoyez le choix en cas de conflit.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Refus de remplacer la destination de restauration, car ce n'est pas un fichier ordinaire.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Refus de remplacer le fichier, car la corbeille est indisponible.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "La destination de restauration a changé après la confirmation ; prévisualisez et réessayez cet élément.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "Ce script planifié est déjà en cours.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "Ce script planifié est désactivé.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "Ce script planifié n'existe plus.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Le script est introuvable.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "Ce script n'est pas un script planifié.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Les entrées de la corbeille sélectionnées ne peuvent pas partager la même destination de restauration.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Sélectionnez des fichiers, des saisons ou des titres pour actualiser les scores.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Refus de remplacer la destination de restauration, car c'est un lien symbolique.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Les tâches de suppression de titre doivent être lancées depuis la mutation de suppression de titre.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Les tâches de renommage de titre doivent être lancées depuis la mutation de renommage.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "Vous n'avez pas l'autorisation de consulter la corbeille.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Limite de profondeur de la détection automatique des titres atteinte.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "La taille du lot doit être positive.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "La collection n'appartient pas à ce titre.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "Un dossier racine configuré n'est pas valide.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Les bibliothèques par défaut ne peuvent pas être supprimées.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Ce type de média n'a pas de bibliothèque par défaut.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Choisissez une surveillance par défaut prise en charge par cette bibliothèque.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Refus de supprimer un répertoire lors de la suppression d'un fichier unique.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Refus de supprimer ce chemin, car il se trouve hors des dossiers racine configurés.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Refus de supprimer ce chemin, car il n'a pas de répertoire parent.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "Cette bibliothèque est déjà en cours de suppression.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "Le dossier de destination contient une limite de titre indépendante ou non résolue.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Refus de restaurer ce fichier de la corbeille, car sa destination est occupée.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Groupe facultatif de dossier d'épisode non valide.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Modèle de dossier d'épisode non valide.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "Au moins un identifiant d'épisode est requis.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "Au moins un épisode doit être sélectionné.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "Le sous-titre externe est introuvable.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Impossible de rattacher le fichier d'importation en attente au film sélectionné.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Impossible d'associer le fichier d'importation en attente aux épisodes sélectionnés.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "Le dossier de destination contient déjà d'autres dossiers de titres ; c'est un dossier d'organisation, pas un dossier de titre.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Les conflits de propriété de dossier ne peuvent être ni associés ni adoptés.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "Un dossier lié nécessite une résolution explicite de sa propriété avant l'analyse.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Le fichier de suppression de cycle de vie a changé ; une nouvelle évaluation est requise.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "L'empreinte de suppression de cycle de vie a changé.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Les cibles de suppression de cycle de vie ont changé ; une nouvelle évaluation est requise.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND":
    "Le fichier multimédia est introuvable.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "L'identité du média est en conflit avec le dossier de titre proposé.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Refus de supprimer ou de restaurer ce fichier, car aucune racine multimédia configurée n'est disponible.",
  "error.reason.LIBRARY_NAME_REQUIRED": "Le nom de la bibliothèque est requis.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "Aucun dossier racine configuré n'est disponible pour une suppression sûre.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "Ce titre a des fichiers ; sa numérotation de bibliothèque ne change donc qu'avec le renommage qui les déplace.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "Cette importation en attente n'attend pas de choix de numérotation de bibliothèque.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Certains fichiers ne peuvent pas être déplacés vers la nouvelle numérotation ; elle n'a donc pas été modifiée.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "La disposition des épisodes pour cette numérotation n'a pas pu être enregistrée ; la numérotation et les fichiers ont donc été laissés tels quels.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "La numérotation a été modifiée, mais sa disposition des épisodes n'a pas pu être enregistrée et la numérotation précédente n'a pas pu être rétablie. Aucun fichier n'a été déplacé.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "Un ou plusieurs épisodes sélectionnés n'appartiennent pas au titre cible.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Seuls les sous-titres téléchargés depuis un fournisseur peuvent être ajoutés à la liste de blocage.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "Le dossier possédé est indisponible.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "Le chemin ne peut pas sortir de sa racine.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "Le chemin ou le modèle de nommage contient un composant de chemin non valide ; utilisez uniquement des composants relatifs et non vides, autres que . et ..",
  "error.reason.LIBRARY_PATH_INVALID": "Le chemin doit être absolu.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY":
    "Le chemin de la bibliothèque n'est pas un répertoire.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Refus de supprimer ou de restaurer ce chemin, car il se trouve hors des racines multimédias configurées.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "Cette importation en attente est déjà en cours de résolution.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "Le répertoire d'importation en attente ne contient aucun fichier à rattacher.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "L'importation en attente n'a pas de titre connu.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Le fichier d'importation en attente est indisponible.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "L'identifiant de l'importation en attente est requis.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Trop d'importations en attente à ignorer en une seule fois.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "L'importation en attente est introuvable.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Le chemin de l'importation en attente est un dossier, pas un fichier ; il ne peut donc pas être associé à des épisodes. Son lien de titre obsolète a été effacé : rechargez les importations en attente et rattachez de nouveau le dossier à un titre.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Le chemin de l'importation en attente est manquant ou non valide.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Le chemin de l'importation en attente n'est pas un fichier.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Le chemin de l'importation en attente n'est ni un fichier ni un répertoire.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "Le chemin de l'importation en attente n'a pas de dossier parent.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Le chemin de l'importation en attente est indisponible.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "L'importation en attente nécessite une association explicite aux épisodes.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "Le chemin du média enregistré n'a pas de dossier.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Le chemin du média enregistré se trouve hors du dossier de son titre.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Le chemin du sous-titre enregistré se trouve hors du dossier de son titre.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Refus de mettre ce fichier à la corbeille, car le chemin de la corbeille n'est pas sûr.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "L'identifiant de l'entrée de la corbeille n'est pas un identifiant opaque valide.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Refus de supprimer ou de restaurer ce fichier, car ce n'est pas un fichier ordinaire.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Le renommage est désactivé pour ce type de média.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "Un renommage est déjà en cours pour ce titre.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "Les dossiers de titres sélectionnés se chevauchent.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "Le chemin de renommage proposé se trouve hors de la racine de sa bibliothèque.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Les fichiers ont changé après l'aperçu du renommage. Relancez l'aperçu du renommage.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "Le type demandé ne correspond pas au type du titre.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "La bibliothèque est introuvable.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "Aucune racine de bibliothèque n'est configurée pour ce type de média.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "Cette racine de bibliothèque est déjà utilisée par une autre bibliothèque.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED":
    "Cette racine de bibliothèque ne peut pas être utilisée.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Les racines d'une bibliothèque doivent être uniques.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "La même racine est listée deux fois. Conservez une seule entrée par racine.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "Les racines confirmées pour le retrait ne correspondent plus à l'enregistrement. Rechargez la bibliothèque et réessayez.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "Cet enregistrement retirerait des racines qui n'ont pas été confirmées. Rechargez la bibliothèque et vérifiez les racines avant d'enregistrer.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "Ce dossier est déjà une racine de cette bibliothèque. Conservez la racine existante au lieu de l'ajouter de nouveau.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Les bibliothèques nécessitent au moins un dossier racine.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "Un titre situé sous une racine en cours de retrait est occupé par un déplacement ou une suppression. Réessayez une fois l'opération terminée.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "Une analyse de bibliothèque est déjà en cours.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "La session d'analyse de la bibliothèque ne peut pas être annulée.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "Le dossier n'est pas une limite de titre valide pour l'analyse.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "La session d'analyse de la bibliothèque est introuvable.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "L'analyse de bibliothèque n'est pas prise en charge pour ce type.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "La suppression par politique ciblée ne peut pas supprimer de répertoires.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "Le dossier sélectionné est un dossier d'organisation ou une disposition de titres mixte ; sélectionnez le dossier du titre qui contient ses médias.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Refus de supprimer ou de restaurer ce fichier, car c'est un lien symbolique.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "Le modèle de nommage contient une accolade non appariée.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "Le modèle de nommage doit inclure un jeton d'identité.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "Le groupe facultatif du modèle n'est pas valide.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED":
    "Le modèle de renommage est requis.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "Le modèle de nommage utilise un jeton non pris en charge.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "Le titre existe déjà dans cette bibliothèque.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "Le répertoire du titre n'est pas un répertoire.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "Le dossier du titre chevauche un autre titre ; refus de supprimer les médias.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "Une identité de titre est requise.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "Identifiant de titre en double dans la demande de renommage.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "L'analyse de bibliothèque par titre n'est prise en charge que pour les titres épisodiques.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER":
    "Le titre ne possède aucun dossier.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "Le titre n'a aucun média enregistré.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "Au moins un titre est requis pour le renommage.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Jeton de dossier d'épisode non fermé.",
  "error.reason.LIST_ACCOUNT_DISABLED": "Le compte est désactivé.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "La liaison de compte de liste est introuvable.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "Le compte de liste est introuvable.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "L'ajout et la recherche nécessitent l'autorisation de gérer les titres.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Impossible de démarrer la liaison du compte.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Les modifications de départ nécessitent l'autorisation de gérer les titres.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND":
    "L'exclusion de liste est introuvable.",
  "error.reason.LIST_OWNER_DISABLED":
    "Le propriétaire de la liste est désactivé.",
  "error.reason.LIST_OWNER_NOT_FOUND":
    "Le propriétaire de la liste est introuvable.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Les listes personnelles ne sont pas autorisées pour ce membre.",
  "error.reason.LIST_PROVIDER_NOT_FOUND":
    "Le fournisseur de liste est introuvable.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Le compte de cette liste a changé pendant la requête. Actualisez la page et réessayez.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "L'abonnement à la liste est introuvable.",
  "error.reason.LIST_TITLE_NOT_FOUND": "Le titre est introuvable.",
  "error.reason.LIST_USER_NOT_FOUND": "L'utilisateur est introuvable.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "Le catalogue ne peut pas associer un fichier situé hors du dossier enregistré du titre. Corrigez d'abord sa correspondance de dossier.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "Le chemin de catalogue de ce titre est ambigu. Corrigez sa correspondance de dossier avant de le déplacer.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "Le plan confirmé ne contient aucune instruction pour ce titre.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Impossible de comparer les fichiers. Vérifiez qu'ils sont lisibles et réessayez ; la source a été conservée.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "La destination a changé pendant la comparaison. La source a été conservée ; réessayez lorsque les fichiers ne changeront plus.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "La copie de destination ne contient plus le contenu que ce déplacement avait prouvé identique à la source. La source a été conservée ; réessayez pour comparer de nouveau les fichiers.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "La destination n'a pas assez d'espace libre pour ce fichier. La source a été conservée ; libérez de l'espace et réessayez.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "Le chemin de préparation de destination est occupé par un fichier que ce déplacement n'a pas écrit. Les deux fichiers ont été conservés ; déplacez ou supprimez ce fichier et réessayez.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer n'est pas autorisé à écrire ce fichier à la destination. La source a été conservée ; vérifiez les autorisations du dossier et réessayez.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Choisissez une bibliothèque ou une racine de destination.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "Le titre de destination est introuvable.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "Un chemin existant n'est pas un fichier ordinaire. Résolvez le chemin en conflit et réessayez ; la source a été conservée.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "Un fichier a changé avant le nettoyage de la source. La source a été conservée ; réessayez pour la comparer de nouveau.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "Un fichier a changé pendant sa comparaison. La source a été conservée ; réessayez lorsque les fichiers ne changeront plus.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "Le fichier a changé pendant le calcul de l'empreinte.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "Le dossier appartient déjà à un autre titre ; choisissez d'échanger ou de reprendre.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "Le dossier ne se trouve dans aucune racine de cette bibliothèque.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "Le dossier n'appartient pas à un autre titre ; cette résolution ne s'applique donc pas.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "Le dossier est une racine de bibliothèque, pas un dossier de titre.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED":
    "Le chemin du dossier est requis.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Le remplissage rétroactif des empreintes complètes est déjà en cours.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Remplissage rétroactif des empreintes complètes annulé.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "La bibliothèque est introuvable.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND":
    "La racine de bibliothèque est introuvable.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "La fusion de ces titres est bloquée.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "La fusion n'a aucune correspondance d'identité valide.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "Plusieurs enregistrements du catalogue pointeraient vers le même chemin. Résolvez ce conflit de catalogue avant de confirmer le déplacement manuel.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "L'opération d'emplacement est introuvable.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Les bibliothèques sources de l'opération d'emplacement sont indisponibles.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "Cette opération d'emplacement est toujours en cours ; annulez-la ou attendez d'abord qu'elle s'arrête.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "Une opération d'emplacement possède actuellement ces éléments.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "Le dossier ne doit pas contenir de composants . ou ..",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Le chemin est introuvable.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "Le dossier sélectionné se résout hors de la racine de sa bibliothèque.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "Le dossier enregistré du titre est une racine de bibliothèque, pas un dossier à échanger ; reprenez plutôt le dossier.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING":
    "La récupération est déjà en cours.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "La récupération est déjà validée ; un reçu manquant ne peut pas autoriser une autre copie.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Limite de détection du contenu atteinte.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Aucun des dossiers parents de la destination de récupération n'existe.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "La destination de récupération n'est pas un dossier de titre valide.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "La destination a changé pendant la détection du contenu.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "La destination n'a pas pu être revendiquée ; les fichiers d'origine et préparés sont conservés.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "Le contenu de la destination ne correspond pas ; les deux fichiers sont conservés.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Plusieurs fichiers de destination correspondent à l'empreinte de la source manquante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Aucun fichier de destination ne correspond au hachage du contenu complet de la source manquante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "Plusieurs fichiers de destination ont le nom et la taille de la source manquante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "Aucun fichier de destination n'a le nom et la taille de la source manquante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Limite d'inventaire de la destination générée dépassée.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Le plan de récupération n'a pas de destination.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "La destination se trouve hors de la bibliothèque du titre.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Un autre titre possède un dossier de destination qui chevauche celui-ci.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "Le parent de la destination de récupération n'est pas un répertoire.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "La destination n'a pas de parent.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Les destinations des fichiers de récupération entrent en collision ou sortent du dossier du titre.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "Une destination est déjà associée à un autre enregistrement de média.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "Aucune racine de destination prouvée.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "Aucune destination prouvée.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "La destination générée contient du contenu sans rapport ; la propriété reste non résolue.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "La récupération ne suit pas les chemins contenant des segments point.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "L'identité du système de fichiers est indisponible.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "L'identité du système de fichiers n'est pas prise en charge.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Le fichier de récupération ne figure pas dans le plan enregistré.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Un autre titre suit un fichier source ou de destination.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Limite de détection des dossiers atteinte ; aucune réparation automatique.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Plusieurs dossiers identifient ce titre.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "L'identité exacte du dossier a changé ; la propriété reste non résolue.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "Aucun média ni dossier à identifiant exact n'établit la propriété.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "L'identité du dossier suivi contredit le titre.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED":
    "Empreinte complète manquante.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "La destination générée n'est pas le dossier enregistré de cette récupération.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "La destination générée n'est pas un répertoire.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "La destination générée existe déjà sans preuve de propriété.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Les preuves d'identité du dossier se contredisent.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Le fichier annexe d'identité n'est pas pris en charge ou est trop volumineux.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "La récupération nécessite une copie de destination indépendante, pas un lien physique.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Le média ne se trouve pas directement dans l'ancêtre corrompu.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "Le média n'a pas de dossier parent.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "La récupération nécessite un chemin natif absolu du système de fichiers.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "La propriété du titre a changé ; les originaux sont conservés.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Le chemin de récupération est indisponible.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "Le plan de récupération est introuvable.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Plan de récupération non pris en charge.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "La destination de récupération chevauche le stockage de la corbeille configuré.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "La récupération nécessite un fichier ordinaire.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "La récupération ne suit pas les points d'analyse.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Les racines de la bibliothèque ont changé ; la récupération nécessite un nouveau plan.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "La bibliothèque du titre n'a aucune racine configurée.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "La propriété du titre ne relève pas d'un cas de corruption de racine.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "La racine de bibliothèque de cette récupération n'est plus configurée.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "La racine sélectionnée est introuvable.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "La racine sélectionnée ne se trouve pas sous l'ancêtre corrompu.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "La source et la destination sont toutes deux introuvables.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "La source a changé pendant la vérification.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "La source manquante n'a aucune preuve de contenu complète.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "Le nom de fichier source est indisponible.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "La source manquante n'a aucune empreinte complète attestée.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "La source suivie ne se trouve ni dans le dossier prouvé, ni directement dans l'ancêtre corrompu.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "Le parent de la source est indisponible.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "La récupération ne suit pas les liens symboliques.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "Le titre a changé pendant la récupération ; les correspondances d'origine sont conservées.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "Le titre est introuvable.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "Le média suivi a changé ; les originaux sont conservés.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "Le fichier multimédia associé n'a pas pu être transféré. Ses fichiers annexes ont été conservés.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "Le transfert du média associé a été interrompu. La source a été conservée.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "Un déplacement de racine porte sur une seule bibliothèque ; choisissez une bibliothèque de destination pour une sélection qui en couvre plusieurs.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Choisissez un nouveau chemin pour cette racine.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Ce dossier racine n'est pas une racine configurée de la bibliothèque.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "Le dossier sélectionné chevauche le dossier d'un autre titre ; aucune propriété n'a été modifiée.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "Cette sélection n'a rien à déplacer.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "Un nettoyage a mis la source de côté pour la distinguer de sa copie, et elle n'a pas pu être remise sous son propre nom. Elle est conservée là où elle a été mise de côté, et rien n'a été supprimé.",
  "error.setAsideSourceKeptNamed":
    "Un nettoyage a mis la source de côté pour la distinguer de sa copie, et elle n'a pas pu être remise sous son propre nom. Elle est conservée à {{leftBehindPath}}, et rien n'a été supprimé.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "La source a changé avant le nettoyage ; elle a été conservée.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "La source a changé pendant le placement du fichier.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "La source a changé pendant le transfert. Elle a été conservée ; réessayez lorsque le fichier ne changera plus.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "La source ou la destination a changé avant le nettoyage.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "La source et la destination sont le même chemin.",
  "error.reason.LOCATION_STALE_PLAN":
    "Le plan a changé. Prévisualisez-le de nouveau.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "Ce titre ne possède aucun dossier à échanger ; reprenez plutôt le dossier.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Sélectionnez au moins un titre à déplacer.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "Le fichier transféré doit être vérifié de nouveau avant que son entrée de catalogue puisse être mise à jour.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "La vérification du fichier transféré n'est pas terminée. Son entrée de catalogue n'a pas été modifiée.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "Un lien créé à la destination n'a pas pu être prouvé comme étant la source et n'a pas pu être supprimé ; il s'y trouve donc toujours. La source a été conservée ; vérifiez ce chemin avant de réessayer.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "La vérification du fichier transféré a échoué.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "La destination n'a pas passé la vérification.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "Cette règle a déjà exécuté des actions sur votre bibliothèque, et la supprimer effacerait la trace de ce qu'elle a fait. Réglez-la plutôt sur Désactivée : la règle s'arrête immédiatement et son historique est conservé.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Couverture de fichiers du cycle de vie ambiguë.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "Le nombre de candidats a changé. Vérifiez le nombre actuel avant d'armer.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "La suppression d'un élément enfant nécessite un épisode ou une saison.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "Cette règle suit actuellement des titres, et la supprimer les abandonnerait sans laisser de trace. Réglez-la plutôt sur Désactivée, ou effacez d'abord les candidats.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles a un prérequis Unmonitor incompatible.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles nécessite une étape Unmonitor préalable.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "L'exclusion de cycle de vie est introuvable.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "Un champ obligatoire est vide.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "La propriété des fichiers du cycle de vie a changé.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Les fichiers ciblés par le cycle de vie ont changé ; une nouvelle évaluation est requise.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "Le délai de grâce doit être de zéro jour ou plus.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "Le délai de grâce ne doit pas dépasser 3650 jours (dix ans).",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Les films n'ont pas d'inventaire d'épisodes.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Cette règle lit des informations sur des personnes précises ; l'enregistrer nécessite donc l'autorisation de gérer les autorisations. Demandez à un administrateur de l'enregistrer, ou réécrivez la règle sans ces informations.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "L'aperçu accepte au plus 50 titres.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "L'aperçu nécessite entre un et cinquante sujets.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Le sujet de l'aperçu est manquant, hors des bibliothèques de la règle, ou n'appartient pas aux titres et à la portée sélectionnés.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "La règle a changé pendant la confirmation ; vérifiez-la de nouveau avant d'armer la suppression.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "La configuration de la règle doit être vérifiée de nouveau avant d'armer la suppression ; rouvrez la confirmation.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED":
    "L'évaluation de la règle a échoué.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "La compilation de la règle de cycle de vie a échoué.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "L'ensemble de règles de cycle de vie est introuvable.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "Cette règle est fournie avec Scryer et ne peut pas être modifiée. Elle peut être consultée, et son état peut être changé.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "Cette règle est fournie avec Scryer et ne peut pas être supprimée. Réglez-la plutôt sur Désactivée.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "Cette règle est fournie avec Scryer et ne peut pas être renommée.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "La source de la règle de cycle de vie n'est pas valide.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "L'action de cette règle ne change jamais rien ; elle ne peut donc s'exécuter qu'en simulation.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED":
    "La validation de la règle a échoué.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Les paramètres d'étape de la séquence de cycle de vie ne sont pas valides.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "L'identifiant du sujet de cycle de vie est requis.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Type de sujet de cycle de vie non valide.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "Le sujet de cycle de vie est introuvable ou n'appartient plus à ce titre.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "L'identité du candidat à l'arrêt de surveillance par le cycle de vie ne correspond pas à son titre.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "Le résultat de l'analyse du média n'est pas valide.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Le nombre de processus pour les illustrations doit être deux ou quatre.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "L'encodeur JPEG en cache a renvoyé un AVIF non valide.",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "L'encodeur JPEG en cache a renvoyé un WebP non valide.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG":
    "L'image en cache n'est pas un JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Impossible de décoder le JPEG en cache.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Taille du JPEG en cache ou largeur cible non valide.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Type de JPEG en cache non pris en charge.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "Le JPEG en cache dépasse la limite de taille de la source.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "La prolongation de la revendication doit se situer dans le futur.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "La prolongation de la revendication doit allonger un bail fini en cours.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND": "La collection est introuvable.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "Au moins un champ de collection doit être fourni.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "La bibliothèque de destination est introuvable.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "L'analyse du disque doit être vérifiée avant que les épisodes puissent être rendus disponibles.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Les correspondances d'épisodes de disque nécessitent une image ISO.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Correspondance d'épisode de disque en double.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Correspondance d'épisode de disque non valide ou incomplète.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Limite de correspondances d'épisodes de disque dépassée.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "L'épisode du disque appartient à un autre titre ou n'existe plus.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "La sélection de disque nécessite une image ISO.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "La durée d'un titre de disque est invraisemblable pour l'épisode auquel il est associé.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Chaque épisode et chaque titre de lecture distinct ne peuvent figurer que dans une seule correspondance.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Les correspondances d'épisodes nécessitent un titre de série.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "L'épisode est introuvable.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "Au moins un champ d'épisode doit être fourni.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "Les identifiants externes correspondent déjà à plusieurs titres.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "La bibliothèque du type est introuvable.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "Le fichier multimédia est introuvable.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED":
    "La propriété du fichier multimédia a changé.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "Impossible de décoder l'image.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Les dimensions de l'image doivent être non nulles.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "Cette image a plus de pixels qu'une illustration ne peut en avoir.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Impossible de détecter le format de l'image.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED":
    "Format d'image non pris en charge.",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "Ce JPEG progressif utilise un sous-échantillonnage des couleurs que Scryer ne peut pas décoder.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "L'image ne contient aucun titre de disque reconnu.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Les octets de la réponse du proxy d'images ne correspondent pas à son type de contenu image.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Type de contenu du proxy d'images non pris en charge.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "La réponse du proxy d'images est trop volumineuse.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Source du proxy d'images non approuvée.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "La source de l'image a échoué à la validation d'URL HTTP publique.",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "Le fichier image est incomplet : ses données s'arrêtent avant le dernier pixel.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "La bibliothèque est introuvable.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Le chemin de la bibliothèque doit être un répertoire.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE":
    "Erreur de chemin de bibliothèque.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "Cette racine de bibliothèque est déjà configurée.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "La racine de bibliothèque est introuvable.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "Ce dossier est déjà une racine de cette bibliothèque. Conservez la racine existante au lieu de l'ajouter de nouveau.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "Le chemin d'une racine de bibliothèque ne peut pas être vide.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "La racine de bibliothèque ne peut pas être retirée tant que des titres y font référence.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "La revendication de cycle de vie n'est plus active.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND":
    "Le compte de liste est introuvable.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "L'exclusion de liste est introuvable.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "La sélection de film de la liste est manquante.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "L'abonnement à la liste est introuvable.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "L'opération d'emplacement est introuvable.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "Un titre de disque associé a une analyse incomplète ou non prise en charge.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "Un titre de disque associé n'a pas de durée établie.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "Un titre de disque associé n'existe plus ; vérifiez la correspondance.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "L'épisode associé n'appartient pas à ce titre.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Associez chaque titre de disque complet à un seul épisode ; les épisodes combinés nécessitent des titres de lecture distincts créés à cet effet.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "Au plus 16 langues de recherche sont autorisées.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "Le film sélectionné n'a aucune identité prise en charge.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Les diagnostics natifs ne sont pas compilés pour cette cible.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Identité numérique de titre de disque non valide.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "L'importation en attente n'a pas pu être résolue pour le titre.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "L'identifiant de connexion de la correspondance de lecture ne correspond pas à la cible d'enregistrement.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Récupération annulée avant la validation dans le catalogue ; les correspondances d'origine sont conservées.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Limite de preuves du catalogue de récupération dépassée ; aucune modification effectuée.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED":
    "L'identité de la récupération a changé.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED":
    "Le média a changé pendant la récupération.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "La récupération ne peut pas être replanifiée dans son état actuel.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Opération de récupération non valide.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "L'opération de récupération est introuvable.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "Le plan de récupération a changé ou reste non résolu.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING":
    "Racine de récupération manquante.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Limite de preuves de préparation de la récupération dépassée.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "Le titre de la récupération est introuvable.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "La récupération nécessite des reçus de vérification complète concordants.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "Le fichier de récupération n'a aucun reçu de vérification durable.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Le chemin du média enregistré a changé avant l'inspection.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Le chemin cible du renommage est requis pour les actions de déplacement.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "Le titre de disque demandé n'a pas pu être établi ; vérifiez son état d'inspection.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "Le titre de disque demandé n'existe pas.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "La surveillance avancée n'est valable que pour les séries et les anime.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "Le titre de la demande a changé pendant l'approbation ; réessayez.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Le nom du profil de qualité approuvé est requis.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Le profil de qualité approuvé est requis.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "La prolongation de la revendication doit allonger un bail fini dans le futur.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "Cette demande de média ne vous appartient pas.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "Les identifiants externes correspondent à plusieurs titres.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED":
    "L'identifiant de la demande de média est requis.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Le type de la bibliothèque ne correspond pas au type du média demandé.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND":
    "La bibliothèque est introuvable.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "La revendication de cycle de vie est introuvable.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "L'approbation d'un film de liste doit conserver le film sélectionné.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "La demande d'un film de liste doit conserver le film sélectionné.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Les demandes de médias doivent inclure un identifiant SMG recherchable.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "La surveillance avancée nécessite au moins une saison ou un film de série.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG n'a renvoyé aucune métadonnée pour ce film.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Seule une demande de média écartée peut être rouverte.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "La demande est introuvable.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING": "La demande n'est plus en attente.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "La demande de média n'est plus en attente.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Seule une demande de média écartée peut être rouverte.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "L'identifiant du profil de qualité est requis.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Le profil de qualité sélectionné est inconnu.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "Un motif de libération est requis.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "Le profil de qualité demandé n'est pas autorisé pour cette bibliothèque.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "Le type de surveillance de la demande n'est pas pris en charge.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "Le titre de la demande est requis.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "La demande de média est introuvable.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "La demande de média n'est plus en attente.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "Le titre existe déjà dans la bibliothèque cible.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "Le titre est en cours de modification ; relancez l'approbation.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "Le titre a changé pendant l'approbation ; réessayez.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "Le titre est introuvable.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "La taille du lot doit être supérieure à 0.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "Une langue de recherche est inconnue ; choisissez une langue proposée par le sélecteur de langues de recherche.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED":
    "La racine sélectionnée a changé.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "Le lien du film de série est introuvable.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Les comptes ne peuvent être choisis que depuis un serveur Jellyfin ou Emby ; les comptes Plex sont liés en se connectant avec Plex.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "L'URL de base du serveur multimédia doit être une URL HTTP ou HTTPS.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "L'URL de base du serveur multimédia ne doit pas contenir de requête ni de fragment.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "L'URL de base du serveur multimédia est requise.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Le nom d'utilisateur et le mot de passe de l'administrateur Emby sont tous deux requis.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Le nom d'utilisateur et le mot de passe de l'administrateur Jellyfin sont tous deux requis.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "Impossible de changer le fournisseur d'une connexion ayant des comptes liés.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "La modification de l'URL d'un serveur Emby nécessite une clé d'API enregistrée.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Choisissez soit une clé d'API Emby, soit des identifiants d'administrateur local, pas les deux.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Choisissez soit une clé d'API Jellyfin, soit des identifiants de connexion d'administrateur Jellyfin, pas les deux.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "L'identifiant de connexion du serveur multimédia est requis.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "La connexion au serveur est introuvable.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "La connexion au serveur multimédia est référencée par des comptes liés ; désactivez-la plutôt.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "La connexion au serveur multimédia est référencée par des canaux de notification ; désactivez-la plutôt.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Détectez et sélectionnez un serveur Plex avant d'activer la connexion, la liaison ou l'ajout automatique.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "La clé d'API Emby est requise.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "L'avatar Emby est introuvable.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "La connexion Emby n'a aucune identité de serveur vérifiée.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "La connexion Emby nécessite une clé d'API d'intégration vérifiée.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Le test de connexion Emby nécessite une clé d'API d'intégration enregistrée.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "La configuration Emby Connect n'accepte ni clé d'API collée ni identifiants d'administrateur local.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "La connexion Emby Connect nécessite une identité de serveur vérifiée.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Le mot de passe Emby Connect est requis.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "La connexion via Emby Connect est désactivée pour cette connexion.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Le test Emby Connect nécessite une connexion Emby.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Le nom d'utilisateur ou l'e-mail Emby Connect est requis.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "L'identité du serveur Emby ne correspond pas à la connexion enregistrée.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "La liste des utilisateurs Emby nécessite une connexion Emby.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "La liste des utilisateurs Emby nécessite une clé d'API d'intégration enregistrée.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "Une connexion Emby activée doit conserver une clé d'API vérifiée.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "L'épisode est introuvable.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "L'URL externe du serveur multimédia ne doit pas contenir d'identifiants.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "L'URL externe du serveur multimédia doit être une URL HTTP ou HTTPS.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "L'URL externe du serveur multimédia ne doit pas contenir de requête ni de fragment.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "La liste des utilisateurs Jellyfin nécessite une connexion Jellyfin.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "La liste des utilisateurs Jellyfin nécessite une clé d'API enregistrée ; enregistrez une clé d'API pour charger les utilisateurs Jellyfin.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "La configuration Emby locale n'accepte pas les identifiants Emby Connect.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Les correspondances de chemins du serveur multimédia doivent avoir des chemins sources uniques.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Le compte Plex n'a pas accès au serveur sélectionné.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex n'a renvoyé aucun serveur accessible pour ce compte.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "L'identité du serveur Emby Connect sélectionné ne correspond pas au serveur joignable.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "Le serveur Plex sélectionné n'a pas été renvoyé par la détection Plex.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Sélectionnez un serveur Emby Connect.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Sélectionnez un serveur Plex avant d'enregistrer cette connexion.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Connectez-vous avec Plex avant de sélectionner un serveur Plex.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Connectez-vous avec Plex pour tester cette connexion.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "La source du média a changé pendant l'inspection.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "La source ou la sélection du média a changé pendant l'inspection ; actualisez et réessayez.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "La source ou la sélection du média a changé pendant l'association ; actualisez et réessayez.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Le changement de type d'un titre n'est pas pris en charge, car les titres ne peuvent pas passer d'une bibliothèque à une autre.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Type de contenu de l'image du titre non pris en charge.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "L'hôte de l'image du titre n'est pas un fournisseur d'illustrations approuvé.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Les redirections d'image de titre ne sont pas autorisées.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "L'image du titre dépasse la taille maximale autorisée.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "L'URL de l'image du titre ne doit pas contenir d'identifiants.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "L'URL de l'image du titre ne doit pas être vide.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "L'URL de l'image du titre doit inclure un hôte.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID":
    "URL de l'image du titre non valide.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "L'URL de l'image du titre doit utiliser http ou https.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "Les titres sélectionnés ne peuvent pas être fusionnés.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY":
    "Le nom du titre ne peut pas être vide.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "Le slug du titre correspond à plusieurs titres.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "Le titre a atteint sa limite d'étiquettes.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND":
    "L'étiquette du titre est introuvable.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "Au moins un champ de titre doit être fourni.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "Un transfert nécessite à la fois une bibliothèque et une racine de destination.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "Aucun flux vidéo n'a été trouvé dans le média sélectionné.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Les canaux de notification ne peuvent pas référencer de connexions à des serveurs multimédias.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "Le canal de notification est désactivé.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "Le fournisseur de la connexion au serveur multimédia du canal de notification ne correspond pas au type de canal.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "Le nom du canal ne doit pas être vide.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND": "Le canal est introuvable.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Type de canal non valide.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "La configuration de notification doit être un objet JSON.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "Il n'est pas possible de s'abonner à ce type d'événement de notification.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Type d'événement de notification inconnu.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "La connexion au serveur multimédia est désactivée.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "La connexion au serveur multimédia est introuvable.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Les fournisseurs de notification de serveur multimédia doivent être ciblés via des connexions à des serveurs multimédias.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Les cibles de notification de serveur multimédia doivent être gérées dans Serveurs multimédias.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "Le fournisseur de serveur multimédia n'est pas valide.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "L'URL de base du serveur multimédia Plex n'est pas valide.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Aucun plugin de notification installé ne prend en charge ce type de canal.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "Ce fournisseur de notification ne prend pas en charge l'un des événements sélectionnés.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "Ce fournisseur de notification ne prend pas en charge les notifications de test.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "Il manque un paramètre obligatoire à ce fournisseur de notification.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "Ce fournisseur de notification n'est pas disponible.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "L'abonnement est introuvable.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "La cible de l'abonnement aux notifications est requise.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "Un identifiant de cible de notification est requis pour ce type de cible.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Type de cible de notification non valide.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Le type de cible de notification est requis lorsqu'un identifiant de cible est fourni.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Le code d'autorisation sans authentification n'est plus autorisé.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "L'octroi d'actualisation sans authentification n'est plus autorisé.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "La liaison du code d'autorisation ne correspond pas.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "Le code d'autorisation a expiré ou a déjà été utilisé.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "Le code d'autorisation n'est pas valide.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "La session du code d'autorisation n'est plus valide.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "Le code d'autorisation n'est plus valide.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "Le client OAuth est désactivé ou indisponible.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "Le nom d'affichage du client OAuth est requis.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "Le nom d'affichage du client OAuth ne doit pas dépasser 120 caractères.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "Le client OAuth est introuvable.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Client OAuth inconnu.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "Le paramètre code_challenge doit être une valeur S256 base64url valide.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "Le paramètre code_challenge_method doit être S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "Le paramètre code_verifier doit comporter de 43 à 128 caractères non réservés selon la RFC 7636.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Les URI de redirection OAuth personnalisées doivent être des URL HTTPS absolues sans identifiants.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "L'autorisation OAuth est révoquée ou indisponible.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "La portée d'autorisation demandée n'est pas prise en charge.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "Plusieurs connexions Jellyfin correspondent. Choisissez une connexion.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED":
    "La vérification PKCE a échoué.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "Les URI de redirection OAuth doivent être uniques.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "Le paramètre redirect_uri ne doit pas contenir de fragment.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID":
    "URI de redirection OAuth non valide.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Cette redirect_uri n'est pas autorisée pour ce client OAuth.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "Au moins une URI de redirection OAuth est requise.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "Le client du jeton d'actualisation ne correspond pas.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID":
    "Le jeton d'actualisation n'est pas valide.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED":
    "Le jeton d'actualisation a été réutilisé.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED":
    "Le jeton d'actualisation est révoqué.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "La session du jeton d'actualisation n'est plus valide.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "Le jeton OAuth est mal formé.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS":
    "L'utilisateur OAuth n'existe plus.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "Ce plugin est déjà installé.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "Le plugin est déjà à la version de la release sélectionnée.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Plusieurs plugins d'extraction d'archives activés prennent en charge ce format. Désactivez-en un dans Paramètres → Plugins.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "Le chemin du plugin d'archives se trouve hors de la racine autorisée.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "Le chemin du plugin d'archives n'est pas un chemin relatif sûr.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "L'artefact du plugin doit inclure au moins une empreinte.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Les redirections ne sont pas autorisées pour cet artefact de plugin.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "Une redirection d'artefact de plugin ne comportait pas d'en-tête Location.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "Une redirection d'artefact de plugin comportait un en-tête Location non valide.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "Une redirection d'artefact de plugin comportait une URL Location non valide.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "Le téléchargement de l'artefact du plugin a été redirigé trop de fois.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "L'artefact du plugin n'a pas pu être considéré comme fiable.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "Ce plugin est bloqué sur cette version de Scryer ; il ne peut donc pas être testé.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "La décompression brotli des plugins n'est pas compilée pour cette cible.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "Il s'agit d'un plugin intégré ; désinstallez toute version de remplacement téléchargée avant d'envoyer une build locale.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Impossible de rétablir ce plugin intégré, car aucune définition intégrée n'est disponible.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Impossible de désinstaller les plugins intégrés ; désactivez-les plutôt.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "La redirection du catalogue de plugins ne contenait aucun artefact.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "La valeur catalog_version d'une redirection de catalogue de plugins doit être supérieure à zéro.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "La redirection du catalogue de plugins n'a produit aucun catalogue utilisable.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "JSON de redirection du catalogue de plugins non valide.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "La redirection du catalogue de plugins doit inclure au moins un artefact.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "La redirection du catalogue de plugins utilise un schéma non pris en charge.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "Le catalogue de plugins utilise un schéma non pris en charge.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "JSON du catalogue de plugins v3 non valide.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "La version du catalogue n'est pas valide.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "La version du catalogue de plugins doit être supérieure à zéro.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "Le plugin a changé pendant la préparation de son environnement d'exécution.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Les paramètres du client de téléchargement ne sont pas valides.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "Le niveau approuvé d'une source de catalogue communautaire doit être verified_community.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "Une source de catalogue communautaire doit publier exactement un plugin.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "La source de catalogue communautaire a publié un plugin autre que celui pour lequel elle a été approuvée.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Le dépôt signataire de la source de catalogue communautaire ne correspond pas à son dépôt approuvé.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "Le dépôt source de la source de catalogue communautaire ne correspond pas à son dépôt approuvé.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "Le niveau de support de la source de catalogue communautaire ne correspond pas à son niveau approuvé.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "Une source de catalogue communautaire ne doit pas publier de packs de règles.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "Le catalogue de plugins liste plusieurs fois le même identifiant de source communautaire.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "Une source de catalogue communautaire ne doit pas publier de sources communautaires imbriquées.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "Le niveau de support d'une source communautaire doit être verified_community.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "Le descripteur du composant diffère de ses métadonnées enregistrées.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "Le descripteur du composant initialisé diffère des métadonnées intégrées.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "Le remplacement du composant a modifié l'identité du plugin.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "La mise à niveau du plugin est bloquée par des composants installés.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Le contenu décompressé dépasse sa taille maximale.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "La limite de taille décompressée dépasse la taille maximale de tampon de cette plateforme.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "L'identifiant du descripteur du plugin téléchargé ne correspond pas à l'identifiant du registre.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "L'algorithme d'empreinte est manquant.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "L'empreinte blake3 de l'artefact du plugin ne correspond pas.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID":
    "La chaîne d'empreinte n'est pas valide.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "La valeur de l'empreinte doit être hexadécimale.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED":
    "La valeur de l'empreinte est manquante.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "L'artefact du plugin n'inclut pas d'empreinte blake3.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "Le type du plugin téléchargé ne correspond pas à celui attendu par le registre.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "Le type de fournisseur du plugin téléchargé ne correspond pas à celui attendu par le registre.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "La version du SDK du plugin téléchargé ne correspond pas à la release sélectionnée.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "La version du plugin téléchargé ne correspond pas à la release sélectionnée.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "Un champ obligatoire est vide.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED":
    "Le propriétaire GitHub est manquant.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "Le dépôt GitHub doit inclure le propriétaire et le dépôt.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "URL de dépôt GitHub non valide.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "Le nom du dépôt GitHub est manquant.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "Le catalogue de plugins liste plusieurs fois le même identifiant de plugin.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "L'hôte de l'indexeur n'est pas autorisé pour cette instance.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Version du pack installé non valide.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "Le descripteur des paramètres du plugin installé n'est pas disponible.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "La version installée n'est pas valide.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "Le descripteur enregistré du plugin n'est pas valide.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "Le fournisseur de listes ne lit que les listes propres à un membre et nécessite le compte lié de ce membre.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "Le catalogue de plugins manuel n'est pas en UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "Il manque le dépôt GitHub de la source du catalogue de plugins manuel.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "Il manque le dépôt source du plugin manuel.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Les dépôts de plugins manuels doivent être hébergés sur github.com.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "Un dépôt de plugin manuel doit publier exactement une entrée de plugin.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "Le dépôt du plugin manuel n'a aucune release compatible avec le SDK.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "Le dépôt du plugin manuel a publié un plugin provenant d'un autre dépôt source.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Le nom du fichier du plugin manuel envoyé est requis.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Le plugin manuel envoyé doit être un fichier .wasm ou .wasm.zst.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "Le contenu du plugin manuel envoyé n'est pas du base64 valide.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "L'envoi d'un plugin manuel nécessite une acceptation explicite des risques.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "Il manque le descripteur enregistré du plugin.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "Il manque l'algorithme d'empreinte WASM enregistré du plugin.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "Il manque la valeur d'empreinte WASM enregistrée du plugin.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "Il manque le contenu WASM enregistré du plugin.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "Il manque à l'artefact du plugin une empreinte blake3 utilisable.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "Une empreinte doit utiliser le format pris en charge <algorithm>:<hex>.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "Les points de terminaison configurés de l'indexeur n'ont pas pu être résolus.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "Le profil de fournisseur Newznab sélectionné n'est pas valide.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Ce plugin n'est pas disponible dans le catalogue de plugins.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "Le plugin n'a plus de release compatible avec cette version de Scryer.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Ce plugin n'est plus installé.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Le plugin officiel NZBgeek n'est pas disponible pour la migration depuis l'indexeur intégré.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "Le contenu dépasse sa taille maximale.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "Le contenu est trop volumineux pour valider sa taille décompressée.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "Ce type de fournisseur est réservé au code officiel.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "La configuration du proxy est introuvable.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Le proxy est désactivé pour ce client de téléchargement.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "La taille d'un artefact de release de plugin doit être supérieure à zéro.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "Un artefact de release de plugin doit inclure wasm_digests.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "Une release de plugin comporte des lignes de variante et d'encodage d'artefact en double.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "Une release de plugin a un max_scryer_version non valide.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "Une release de plugin a un min_scryer_version non valide.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "Une release de plugin a un min_scryer_version supérieur à son max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "Une release doit inclure au moins un artefact.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "La version de la release du plugin n'est pas valide.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "Un plugin liste plusieurs fois la même version de release.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "Le plugin demande la capacité de processus hôte, réservée aux plugins officiels.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Un paramètre obligatoire du plugin est manquant.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Ce plugin n'est pas installé.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "Le catalogue de packs de règles a changé pendant le téléchargement.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "Le pack de règles contient un identifiant de règle en double.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "Le pack de règles ne contient aucune règle.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "Le pack de règles contient une règle dont des champs obligatoires sont manquants.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "Le pack de règles ne correspond pas à l'identifiant et à la version du catalogue.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "Le pack de règles a un champ obligatoire vide.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "Le catalogue de plugins liste plusieurs fois le même identifiant de pack de règles.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "Un pack de règles a un min_scryer_version non valide.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND":
    "Le pack de règles est introuvable.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "Le pack de règles n'a aucun artefact compatible.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "Une release de pack de règles doit inclure rule_pack_digests.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "Un pack de règles liste plusieurs fois la même version de release.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "L'artefact sélectionné du pack de règles utilise un encodage non pris en charge.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "Le pack de règles utilise une version de schéma non prise en charge.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "Un plugin a un sdk_constraint non valide.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "L'artefact sélectionné du plugin n'a pas la taille indiquée par le catalogue.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "L'artefact sélectionné du plugin est trop volumineux pour être validé.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "L'artefact sélectionné du plugin utilise un encodage non pris en charge.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Paramètre de plugin inconnu.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID":
    "Valeur de paramètre de plugin non valide.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "La vérification des signatures de plugins n'est pas compilée pour cette cible.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "Le dépôt signataire du plugin ne correspond pas à son dépôt source.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Les paramètres du fournisseur de sous-titres doivent être un objet JSON.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "Il manque une liaison d'hôte obligatoire au fournisseur de sous-titres.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "Le chemin d'entrée des sous-titres doit désigner un fichier.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "L'entrée des sous-titres dépasse la limite de taille.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "L'entrée des sous-titres dépasse la limite de durée.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "Le chemin de synchronisation des sous-titres doit désigner un fichier.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "La sortie du plugin de synchronisation des sous-titres n'est pas un fichier ordinaire.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "La sortie du plugin de synchronisation des sous-titres sort du répertoire de sortie.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "Le plugin de synchronisation des sous-titres a renvoyé un chemin de sortie inattendu.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "La sortie de la synchronisation des sous-titres dépasse la limite de taille.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Le test de connexion n'est pas pris en charge pour ce type de client.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "Ce type de plugin n'est pas pris en charge pour la préparation intégrée.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "Ce type de plugin n'est pas pris en charge pour la restauration intégrée.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "Ce type de plugin n'est pas pris en charge pour la suppression à l'exécution.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "Ce type de plugin n'est pas pris en charge pour l'installation ou la mise à jour à l'exécution.",
  "error.reason.PLUGIN_URL_INVALID":
    "L'URL n'est pas valide ; elle doit utiliser http ou https.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "L'empreinte utilise un algorithme non pris en charge.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "L'artefact WASM du plugin dépasse la limite de 128 Mio.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "La compression zstd des plugins n'est pas compilée pour cette cible.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "La décompression zstd des plugins n'est pas compilée pour cette cible.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Le téléchargement d'artefacts n'est pas pris en charge par ce client.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "L'encodage JPEG en cache n'est pas disponible.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "La catégorie doit faire au plus 255 octets, sans caractères de contrôle.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "La détection du routage du client n'est pas prise en charge.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "La sélection de titre de disque n'est pas prise en charge par cet analyseur.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "La configuration de l'indexeur est introuvable.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Les paramètres de l'indexeur ont changé pendant la validation ; rechargez et réessayez.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Plusieurs titres trouvés pour la recherche par slug.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT":
    "Sélectionnez un client de téléchargement.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Les diagnostics structurels ne sont pas pris en charge par cet analyseur.",
  "error.reason.QUALITY_FILE_NOT_FOUND":
    "Le fichier sélectionné est introuvable.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "L'évaluation du score du fichier a échoué ; l'évaluation précédente est conservée.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "Les données de calcul du score du fichier ont changé ; actualisez de nouveau.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND":
    "Le fichier multimédia est introuvable.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND":
    "Le titre multimédia est introuvable.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "L'actualisation du score appartient à un autre utilisateur.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "La file d'actualisation des scores est pleine.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "L'utilisateur de l'actualisation du score n'existe plus.",
  "error.reason.QUALITY_SEASON_NOT_FOUND":
    "La saison sélectionnée est introuvable.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Sélectionnez entre 1 et 1000 fichiers, saisons ou titres.",
  "error.reason.QUALITY_TITLE_NOT_FOUND":
    "Le titre sélectionné est introuvable.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "Les résultats de recherche ont expiré. Relancez la recherche.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "La sélection de release n'a pas pu être vérifiée. Relancez la recherche.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Impossible de construire le moteur de règles de demande.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "Un champ obligatoire est vide.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "Un bail doit durer de 1 à 3650 jours (dix ans), ou être permanent.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Le type de la bibliothèque ne correspond pas au type du média demandé.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND":
    "La bibliothèque est introuvable.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "Vous n'êtes pas autorisé à lire la décision de cette demande.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Les demandes de médias doivent inclure des identifiants externes SMG.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "L'identifiant de la demande de média est requis.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "La demande de média est introuvable.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "Cette règle lit des informations sur des personnes précises ; son enregistrement nécessite donc l'autorisation de gérer les autorisations. Demandez à un administrateur de l'enregistrer, ou réécrivez la règle sans ces informations.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "Une demande peut porter au plus 16 étiquettes.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED":
    "L'évaluation de la règle a échoué.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED":
    "La compilation de la règle a échoué.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED":
    "La validation de la règle a échoué.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "La bibliothèque d'exemple est introuvable.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "Le demandeur d'exemple est introuvable.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND":
    "L'ensemble de règles de demande est introuvable.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "Une étiquette peut comporter au plus 64 caractères.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "Une étiquette contient un caractère non pris en charge ; utilisez des lettres, des chiffres, '.', '_', '-' ou des espaces.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED":
    "L'étiquette ne doit pas être vide.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "Une étiquette ne peut pas commencer par le préfixe réservé 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Les mises à jour automatiques des packs de règles nécessitent un correctif stable sur la version majeure/mineure installée.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "L'installation du pack de règles intégré est entrée en conflit avec une autre modification.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Le pack TRaSH intégré ne contient aucun modèle.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID":
    "Pack TRaSH intégré non valide.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Le pack TRaSH intégré a une identité ou un schéma non pris en charge.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Impossible d'adopter des règles de langue héritées en double pour ce modèle.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "La copie d'une règle suivie nécessite de désactiver sa source.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "La désactivation de la règle d'origine nécessite une règle à copier.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Les modèles activés doivent être des membres uniques du pack sélectionné.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "Impossible de sélectionner un épisode lors du test d'une règle de film.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "L'épisode n'appartient pas à ce titre.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "L'épisode est introuvable.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "Un épisode est requis pour tester une règle de série ou d'anime.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Impossible de construire le moteur de règles.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Les langues de l'indexeur sont trop volumineuses pour un aperçu du score.",
  "error.reason.RULE_INPUT_RETIRED":
    "La règle utilise un champ d'entrée retiré.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "Cette règle est gérée par un paramètre simplifié. Modifiez le paramètre au lieu de modifier directement la règle.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Les packs de langue TRaSH Guides gérés utilisent leur politique de langue prédéfinie et ne peuvent pas être filtrés.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Les règles gérées ou suivies doivent être copiées avant d'être modifiées.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "Le fichier multimédia ne couvre pas cet épisode.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Ce fichier multimédia est introuvable pour ce titre.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Une seule règle activée peut utiliser un groupe exclusif.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "Ce pack de règles est déjà installé.",
  "error.reason.RULE_PACK_FACET_INVALID":
    "Le type du pack de règles n'est pas valide.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "L'installation du pack de règles est entrée en conflit avec une autre modification.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "Identifiant de modèle de priorité du pack de règles en double.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Les paramètres du pack de règles font référence à un modèle inconnu ou supprimé.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "Identifiant de modèle du pack de règles en double.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "La mise à jour du pack de règles doit être une version plus récente.",
  "error.reason.RULE_PACK_UP_TO_DATE": "Le pack de règles est déjà à jour.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "La version ou l'empreinte du pack de règles ne correspond pas à la release vérifiée du catalogue.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "Un aperçu ne peut pas modifier et copier une règle en même temps.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "Un aperçu nécessite soit un brouillon, soit un ensemble de règles enregistré.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "La date de publication doit être un horodatage RFC 2822 ou RFC 3339.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "Le nom de la release est trop long pour un aperçu du score.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Les règles de ce pack ne peuvent pas être copiées.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "Au moins un champ de l'ensemble de règles doit être fourni.",
  "error.reason.RULE_SET_NOT_FOUND": "L'ensemble de règles est introuvable.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "L'ensemble de règles n'est suivi par aucun pack de règles.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "La taille en octets ne peut pas être négative.",
  "error.reason.RULE_SOURCE_INVALID": "La source de la règle n'est pas valide.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "La source de la règle utilise des champs retirés.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "Un fichier multimédia enregistré est évalué selon sa propre taille et ses propres informations d'annonce ; les entrées de taille et d'annonce ne s'appliquent qu'à un nom de release.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "Un filtre d'étiquettes ne s'applique qu'aux ensembles de règles gérés.",
  "error.reason.RULE_TARGETS_PERSON":
    "Les règles de demande ne peuvent pas cibler une personne.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Le test d'une règle enregistrée ne peut pas inclure de contexte de brouillon, de modification ou de copie.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Testez soit un nom de release, soit un fichier multimédia enregistré, pas les deux.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Un titre et soit un nom de release, soit un fichier multimédia enregistré sont requis.",
  "error.reason.RULE_TITLE_REQUIRED": "Un titre est requis.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "Cette règle est suivie par un pack communautaire. Modifiez ses paramètres via le pack suivi afin que les révisions d'appartenance restent atomiques, ou copiez-la pour personnaliser son contenu.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Les mises à jour automatiques du pack de règles suivi sont désactivées.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "Le pack de règles suivi a changé ; rechargez et réessayez.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "Le pack de règles suivi est introuvable.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "Une règle suivie est manquante.",
  "error.reason.RULE_VALIDATION_ERROR": "Erreur de validation de la règle.",
  "error.reason.RULE_VALIDATION_FAILED": "La validation de la règle a échoué.",
  "error.reason.RULE_VERSION_INVALID":
    "La version n'est pas une version sémantique valide.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE":
    "Le nombre de votes ne peut pas être négatif.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID":
    "La planification du script n'est pas valide.",
  "error.reason.STANDBY_NOT_FOUND": "Ce candidat enregistré n'existe plus.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "Ce candidat enregistré n'est plus disponible. Actualisez la liste et réessayez.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "La release enregistrée n'a pas pu être mise en file. Elle reste disponible pour une nouvelle tentative.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "Cette release figure sur la liste de blocage du titre. Retirez-la de la liste de blocage pour la mettre en file.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "Cette release est déjà dans la file de téléchargement.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Une autre recherche ou mise en file est en cours pour ce titre. Réessayez quand elle sera terminée.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "Aucun mot de passe n'est défini pour ce compte.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Revendication de capacité d'acteur inconnue.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "L'administrateur est désactivé par SCRYER_DISABLE_DEFAULT_ADMIN ; retirez ce paramètre et redémarrez avant d'utiliser l'administrateur par défaut.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "Le mot de passe administrateur est requis.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET nécessite SCRYER_ADMIN_PASSWORD ou SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Le nom d'utilisateur administrateur est requis.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN nécessite un autre administrateur local complet activé disposant d'un mot de passe utilisable.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous est réservé à l'attribution d'audit sans authentification.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "La session d'authentification a été invalidée.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "Cette archive de sauvegarde est chiffrée et nécessite un mot de passe.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "Cette sauvegarde contient autre chose que des fichiers et des dossiers ; elle ne peut donc pas être restaurée.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "L'archive de sauvegarde n'est pas valide.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "L'archive de sauvegarde est introuvable.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "L'espace disque libre est insuffisant pour décompresser cette sauvegarde en vue de la restauration.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "L'archive de sauvegarde est encore en cours de création.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "Les tables de la sauvegarde ne correspondent pas à ce que cette version de Scryer peut restaurer.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "Cette sauvegarde contient plus d'entrées qu'une sauvegarde Scryer n'en comporte ; elle ne peut donc pas être restaurée.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "Le manifeste des sommes de contrôle de la sauvegarde est incomplet.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "Une somme de contrôle de la sauvegarde ne correspond pas.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "La sauvegarde n'a pas pu être créée.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Sujet de téléchargement de sauvegarde inconnu.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "Le nom de fichier du jeton de téléchargement de sauvegarde ne correspond pas à la requête.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Jeton de téléchargement de sauvegarde non valide.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Type de jeton de téléchargement de sauvegarde non valide.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Le sujet du jeton de téléchargement de sauvegarde ne correspond pas à l'acteur.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Le sujet du jeton de téléchargement de sauvegarde est vide.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Les métadonnées de chiffrement de la sauvegarde ne sont pas valides.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "L'exportation de la sauvegarde nécessite une clé maîtresse de chiffrement configurée.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "L'exportation de la sauvegarde nécessite un mot de passe non vide.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID":
    "Nom de fichier de sauvegarde non valide.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "Cette version du format de sauvegarde n'est pas prise en charge.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "Le manifeste de la sauvegarde n'est pas valide.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING":
    "Manifeste de la sauvegarde manquant.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Les métadonnées de la sauvegarde sont introuvables.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Le chemin d'une partie de la sauvegarde sort de la racine de l'archive.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Le chemin d'une partie de la sauvegarde doit être un fichier ordinaire.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Le chemin d'une partie de la sauvegarde est illisible.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Un mot de passe de sauvegarde est requis pour les sauvegardes complètes.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "Le contenu des secrets de la sauvegarde n'est pas valide.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Contenu des secrets de la sauvegarde manquant.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "L'administrateur initial n'a aucun identifiant utilisable.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "Un nouvel administrateur initial nécessite SCRYER_ADMIN_PASSWORD ou SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Impossible de modifier l'état de connexion de l'utilisateur actuel.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Impossible de créer admin tant que SCRYER_DISABLE_DEFAULT_ADMIN vaut true.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Impossible de supprimer l'utilisateur actuel.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Impossible de supprimer l'administrateur par défaut ; désactivez plutôt sa connexion.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Impossible de supprimer le dernier administrateur complet.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Impossible de rétrograder le dernier administrateur complet.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Impossible de désactiver admin sans un autre administrateur utilisable.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Impossible de désactiver le dernier administrateur complet utilisable.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Impossible de provisionner ou de sélectionner admin tant que SCRYER_DISABLE_DEFAULT_ADMIN vaut true.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Impossible de retirer votre propre accès à la gestion des utilisateurs ou des autorisations.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Impossible de réinitialiser vos propres facteurs d'authentification.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Impossible de déterminer la clé de signature de téléchargement de sauvegarde pour cet utilisateur.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Impossible de déterminer la clé de signature des releases candidates pour cet utilisateur.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "Cette connexion d'authentification est désactivée.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "Cette connexion d'authentification n'est pas configurée pour la connexion externe.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Impossible d'attribuer un nom d'utilisateur Scryer au compte externe.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Identifiants non valides.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE":
    "Identifiants indisponibles.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "Le mot de passe actuel est incorrect.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID":
    "Mot de passe actuel non valide.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "Le mot de passe actuel est requis.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Le mot de passe actuel est requis pour la réauthentification.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "L'identifiant de clé d'accès détectable a changé pendant l'authentification.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "L'identifiant de clé d'accès détectable n'appartient pas à l'utilisateur identifié.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "L'identifiant de clé d'accès détectable est introuvable.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Le compte Emby est déjà lié ou invité.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "La connexion Emby n'a aucune identité de serveur vérifiée.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "La connexion via Emby Connect est désactivée pour cette connexion.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Les invitations Emby nécessitent une clé d'API d'intégration enregistrée.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Les invitations Emby nécessitent de sélectionner un utilisateur Emby dans le sélecteur.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "La connexion Emby a échoué.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "L'en-tête de la sauvegarde chiffrée est tronqué.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "L'en-tête des métadonnées de la sauvegarde chiffrée est tronqué.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Les métadonnées de la sauvegarde chiffrée sont tronquées.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "La longueur du contenu de la sauvegarde chiffrée n'est pas valide.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "La longueur du contenu de la sauvegarde chiffrée est tronquée.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "Le contenu de la sauvegarde chiffrée est tronqué ou non valide.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "Cette version de sauvegarde chiffrée n'est pas prise en charge.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Les utilisateurs gérés en externe ne peuvent pas définir de mot de passe Scryer.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "Le compte externe est désactivé.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "Le compte externe est désactivé et doit être réparé par un administrateur.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "Le compte externe est introuvable.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "Le compte externe n'est pas invité.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Impossible de calculer le prochain jour de sauvegarde.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Impossible de déchiffrer l'archive de sauvegarde : mot de passe incorrect ou données corrompues.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Impossible de dériver la clé de chiffrement de la sauvegarde à partir du mot de passe.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Impossible de terminer l'authentification par clé d'accès détectable.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Impossible de terminer l'authentification par clé d'accès.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Impossible de terminer l'enregistrement de la clé d'accès.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Impossible d'identifier l'authentification par clé d'accès détectable.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Impossible de déterminer l'heure locale de sauvegarde configurée.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Impossible de démarrer l'authentification par clé d'accès détectable.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Impossible de démarrer l'authentification par clé d'accès.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Impossible de démarrer l'enregistrement de la clé d'accès.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Le compte Jellyfin est déjà lié ou invité.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "L'autorisation de la connexion Jellyfin a changé.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "La connexion Jellyfin n'est pas disponible.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Identifiants Jellyfin non valides.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Les invitations Jellyfin nécessitent de sélectionner un utilisateur Jellyfin dans le sélecteur.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Les invitations Jellyfin nécessitent une clé d'API Jellyfin enregistrée afin que Scryer puisse déterminer l'identifiant immuable de l'utilisateur.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "L'autorisation de la liaison Jellyfin a changé.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "L'identifiant d'utilisateur Jellyfin n'est pas valide.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "La vérification de l'utilisateur Jellyfin a échoué.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Impossible de délier la dernière connexion externe sans mot de passe local ni clé d'accès.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "Le défi de vérification de connexion a déjà été utilisé.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "Le défi de vérification de connexion a expiré.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "Le défi de vérification de connexion a été invalidé.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "Le défi de vérification de connexion n'est pas disponible.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "L'utilisateur de la vérification de connexion n'est pas disponible.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Jeton de téléchargement de sauvegarde mal formé.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Jeton mal formé.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "Une sauvegarde manuelle est déjà en cours.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "Le nouveau mot de passe doit être différent du mot de passe temporaire.",
  "error.reason.SECURITY_NOT_ENABLED":
    "Ce fournisseur de connexion n'est pas activé pour cet usage.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "Le client OAuth n'est pas disponible.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "L'autorisation OAuth n'est pas éligible à la liaison Jellyfin.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Les jetons OAuth ne peuvent pas porter de capacités d'acteur.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "Les jetons OAuth ne peuvent pas porter d'autorisations d'application.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Revendications du jeton OAuth non valides.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "L'authentification par clé d'accès n'est pas configurée.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Contenu de la réponse d'authentification par clé d'accès non valide.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "L'authentification par clé d'accès n'est pas disponible tant que la connexion par formulaire est désactivée.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "Le défi de clé d'accès n'appartient pas à l'utilisateur actuel.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Le défi de clé d'accès n'appartient pas à cette vérification de connexion.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "Le défi de clé d'accès a expiré.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "Le défi de clé d'accès n'est pas lié à un acteur.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "Le défi de clé d'accès n'est pas une cérémonie d'authentification.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "Le défi de clé d'accès est introuvable.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "Le défi de clé d'accès n'est pas une cérémonie d'enregistrement.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "La session du défi de clé d'accès a été invalidée.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "Le défi de clé d'accès a enregistré une cérémonie d'authentification.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "Le défi de clé d'accès a enregistré une cérémonie d'enregistrement.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "Le défi de clé d'accès a un objectif d'authentification inattendu.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "Le défi de clé d'accès a un objectif d'enregistrement inattendu.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "L'identifiant de clé d'accès a changé pendant l'authentification.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "L'identifiant de clé d'accès n'appartient pas à l'utilisateur du défi.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "L'identifiant de clé d'accès n'appartient pas à cette vérification de connexion.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "Une clé d'accès avec cet identifiant est déjà enregistrée.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "L'identifiant de clé d'accès est introuvable.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "Le facteur de clé d'accès n'est plus disponible.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "Le défi de réauthentification par clé d'accès appartient à un autre utilisateur.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "La réauthentification par clé d'accès n'est pas disponible pour ce compte.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Contenu de la réponse d'enregistrement de clé d'accès non valide.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Revendications du jeton d'inscription au changement de mot de passe non valides.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Version de hachage du mot de passe non prise en charge.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "Le mot de passe doit comporter au moins {{minLength}} caractères.",
  "wanted.standby": "Réserve · {{count}}",
  "wanted.standbyTooltip":
    "{{count}} candidats enregistrés seront essayés si la capture en cours échoue.",
  "wanted.standbyScopeNote":
    "Compte les lignes de cette portée ; les packs de saison sont comptés sur l'épisode d'ancrage de la saison.",
  "wanted.loadingStandby": "Chargement des candidats enregistrés…",
  "wanted.standbyCandidates": "Candidats en réserve · {{count}}",
  "wanted.downloadStandby": "Télécharger",
  "wanted.downloadStandbyLabel": "Télécharger {{name}}",
  "wanted.standbyConflictTitle": "Téléchargements déjà en cours",
  "wanted.standbyConflictDescription":
    "Mettre {{name}} en file d'attente à côté de ces téléchargements, ou les annuler et le mettre en file à leur place.",
  "wanted.standbyQueue": "Mettre en file",
  "wanted.standbyQueuedRefreshFailed":
    "La release a été mise en file, mais la liste n'a pas pu être actualisée. Rechargez la page pour voir l'état actuel.",
  "wanted.standbyCancelAndQueue": "Annuler et mettre en file",
  "wanted.standbyQueuedCancelFailed":
    "La release a été mise en file, mais {{count}} téléchargement(s) en conflit n'ont pas pu être annulés et sont toujours en cours.",
  "wanted.standbyRank": "Rang {{rank}}",
  "wanted.standbyIndexer": "Indexeur",
  "wanted.standbySize": "Taille",
  "wanted.standbySeeders": "Seeders",
  "wanted.standbyScore": "Score",
  "wanted.standbyAge": "Âge",
  "wanted.seasonPack": "Pack de saison",
  "wanted.noStandbyCandidates": "aucun candidat en réserve",
  "settings.oauthJellyfinCallbackCopied": "URL de rappel Jellyfin copiée.",
  "settings.oauthClientIdCopied": "ID client OAuth copié.",
  "status.copyFailedSelected":
    "Copie impossible. Le texte est sélectionné ; appuyez sur Ctrl+C ou ⌘C.",
  "status.copyFailed":
    "Copie impossible : le navigateur a refusé l'accès au presse-papiers.",
  "pendingImports.conflict.returnToConflicts":
    "Retour aux conflits de dossiers",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "Ce renommage de dossier laisserait un fichier de film supplémentaire hors du dossier du titre. Conservez le nom du dossier ou déplacez le titre avec ses fichiers supplémentaires avant de renommer.",
  "pendingImports.conflict.taskMissing":
    "Cette tâche de résolution n'est plus disponible. Consultez l'Activité pour ses opérations d'emplacement ou fermez ce panneau de progression.",
  "pendingImports.conflict.hideProgress": "Masquer la progression",
  "pendingImports.conflict.showFiles": "Afficher les fichiers",
  "pendingImports.conflict.sampledFiles":
    "Seul un échantillon des chemins est affiché ; les totaux incluent tous les fichiers.",
  "pendingImports.conflict.ownershipHelp":
    "Ce titre possède déjà {{folder}}. Prévisualisez « Tout adopter » ou « En garder un » pour régler ses dossiers, ou utilisez « Corriger la correspondance » si ce dossier appartient à un autre titre.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Sélectionnez les conflits de dossiers en attente à résoudre.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "Un conflit sélectionné n'existe plus. Actualisez la page.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "Ce conflit ne peut pas être résolu avec ce processus.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "Un fichier ou dossier en conflit n'existe plus. Rétablissez l'accès ou analysez de nouveau la bibliothèque.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "Le chemin d'un dossier en conflit désigne un fichier au lieu d'un répertoire.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer n'a pas l'autorisation de lire un fichier ou dossier en conflit.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "Un fichier ou dossier en conflit n'a pas pu être lu. Vérifiez l'accès au stockage et actualisez l'aperçu.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "L'aperçu du conflit n'a pas pu être préparé. Actualisez l'aperçu et consultez les journaux du serveur si l'échec persiste.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} ne peuvent pas être résolus et seront ignorés.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "Un dossier se trouve hors des racines autorisées ou n'est pas accessible en toute sécurité.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "La propriété d'un dossier a changé. Actualisez l'aperçu.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "Le média nécessaire pour résoudre ce conflit est manquant.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Des fichiers ou la propriété d'un dossier ont changé. Actualisez l'aperçu avant d'appliquer.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Confirmez les suppressions définitives listées avant de continuer.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "Un fichier a changé depuis l'aperçu. Actualisez l'aperçu.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "La destination de la corbeille est indisponible. Rétablissez l'accès et réessayez.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "Un dossier en conflit contient un film qui désigne un autre titre. Placez chaque film dans son propre dossier, puis actualisez l'aperçu.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "Ce titre est divisé en parties ; garder un seul fichier supprimerait les autres. Utilisez plutôt « Tout adopter ».",
  "pendingImports.conflict.select": "Sélectionner le conflit",
  "pendingImports.conflict.adoptAll": "Tout adopter",
  "pendingImports.conflict.keepOne": "En garder un",
  "pendingImports.conflict.title": "Résoudre les conflits de dossiers",
  "pendingImports.conflict.policy": "Politique des médias",
  "pendingImports.conflict.leftovers": "Fichiers restants",
  "pendingImports.conflict.preserveAll": "Conserver tous les fichiers",
  "pendingImports.conflict.mediaOnly":
    "Conserver uniquement les fichiers multimédias",
  "pendingImports.conflict.preview": "Actualiser l'aperçu",
  "pendingImports.conflict.sampled":
    "Ceci est un échantillon. Les totaux incluent toute la sélection.",
  "pendingImports.conflict.titleColumn": "Titre",
  "pendingImports.conflict.primary": "Fichier principal",
  "pendingImports.conflict.moveBytes": "À déplacer",
  "pendingImports.conflict.recycleBytes": "À mettre à la corbeille",
  "pendingImports.conflict.leftoverFiles": "Fichiers restants",
  "pendingImports.conflict.renamedFiles": "{{count}} renommés",
  "pendingImports.conflict.filesBytes": "{{count}} fichiers · {{bytes}}",
  "pendingImports.conflict.apply": "Appliquer la résolution",
  "pendingImports.conflict.permanentTitle":
    "Supprimer définitivement les fichiers ?",
  "pendingImports.conflict.permanentDescription":
    "Aucune corbeille n'est configurée. Les {{count}} fichiers prévisualisés ({{bytes}}) seront supprimés définitivement. Cette action est irréversible.",
  "pendingImports.conflict.permanentConfirm": "Supprimer définitivement",
  "pendingImports.conflict.previewFailed":
    "Impossible de prévisualiser ces conflits. Réessayez.",
  "pendingImports.conflict.applyFailed":
    "Impossible de démarrer la résolution des conflits. Actualisez l'aperçu et réessayez.",
  "pendingImports.conflict.progress":
    "{{settled}} conflits réglés sur {{total}} ; {{failed}} en échec.",
  "pendingImports.conflict.completed":
    "Résolution terminée : {{settled}} réglés sur {{total}} ; {{failed}} en échec.",
  "pendingImports.conflict.progressUnavailable":
    "La progression est temporairement indisponible. La tâche en arrière-plan peut continuer ; consultez l'Activité.",
  "pendingImports.conflict.operation": "Voir l'opération {{id}}",
  "pendingImports.conflict.selectPage":
    "Sélectionner les conflits de cette page",
  "pendingImports.conflict.selected": "{{count}} sélectionnés",
  "pendingImports.conflict.selectedConflicts":
    "{{count}} sont des conflits de dossiers",
  "pendingImports.conflict.resolveSelected": "Résoudre la sélection",
  "move.operationType.FOLDER_CONSOLIDATION": "Regroupement de dossiers",
  "move.operationType.FOLDER_KEEP_ONE": "Garder un dossier",
  "settings.copyVerificationTitle": "Vérification de copie",
  "settings.copyVerificationScope":
    "S'applique aux importations depuis le client de téléchargement et aux déplacements de bibliothèque et de racine. Rapide est la valeur par défaut. Choisissez Complète lorsque vous quittez un disque que vous prévoyez d'effacer.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Le média n’a pas pu être vérifié et ne peut donc pas remplacer un fichier existant de la bibliothèque.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "Cette liste de lecture ou ce fichier complémentaire nécessite une vérification, car il peut dépendre d’autres fichiers.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Le média n’a pas pu être lu. Vérifiez l’accès à la source et réessayez.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "La structure du média est incorrecte. Vérifiez le fichier source avant de l’importer.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "Le média est chiffré et n’a pas pu être vérifié.",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "Ce fichier est marqué comme défectueux pour le titre ; il n'a donc pas été importé.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "Les fichiers défectueux du titre n'ont pas pu être vérifiés ; l'importation attend donc un examen.",

  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer ne peut pas se connecter à la passerelle de métadonnées car l’horloge de votre système présente un décalage de plus de 5 minutes. Synchronisez l’horloge de votre système et redémarrez Scryer.",
  "initialAuth.title": "Configurer l’accès à Scryer",
  "initialAuth.description":
    "Avant de continuer, choisissez si cette instance exige une connexion.",
  "initialAuth.choose": "Comment accéder à Scryer ?",
  "initialAuth.passwordMode": "Exiger un mot de passe administrateur",
  "initialAuth.noAuthMode": "Continuer sans authentification",
  "initialAuth.environment":
    "La configuration de démarrage limite le mode d’authentification disponible.",
  "initialAuth.admin":
    "Définissez le mot de passe du compte admin. Utilisez au moins {{minLength}} caractères.",
  "initialAuth.password": "Nouveau mot de passe",
  "initialAuth.confirm": "Confirmer le mot de passe",
  "initialAuth.mismatch": "Les mots de passe ne correspondent pas.",
  "initialAuth.acknowledge":
    "Je comprends que toute personne autorisée à accéder à cette instance sans authentification pourra agir comme administrateur. Les restrictions réseau existantes restent applicables.",
  "initialAuth.networkHeading": "Qui peut accéder à Scryer ?",
  "initialAuth.networkLocal": "Uniquement cet ordinateur",
  "initialAuth.networkLocalBody": "Accessible sur localhost.",
  "initialAuth.networkOther":
    "D'autres ordinateurs peuvent communiquer avec Scryer",
  "initialAuth.networkOtherBody":
    "D'autres appareils de votre réseau peuvent accéder à Scryer. Prend effet après un redémarrage.",
  "initialAuth.networkContainer":
    "L'accès réseau dépend des ports publiés par votre conteneur.",
  "initialAuth.networkEnvironment":
    "Cette installation fixe l'adresse de Scryer avec SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Sans authentification, toute personne de votre réseau pouvant accéder à Scryer obtient un accès administrateur complet, et l'accès non authentifié depuis d'autres ordinateurs est obsolète. Si d'autres ordinateurs doivent utiliser Scryer, choisissez plutôt « Exiger un mot de passe administrateur ».",
  "initialAuth.restartTitle": "Redémarrer Scryer",
  "initialAuth.restartBody":
    "La configuration est enregistrée. D'autres ordinateurs pourront accéder à Scryer après son redémarrage.",
  "initialAuth.restartNow": "Redémarrer maintenant",
  "initialAuth.restartLater": "Redémarrer plus tard",
  "initialAuth.restarting": "Redémarrage de Scryer…",
  "initialAuth.restartUnreachable":
    "Scryer ne répond plus depuis 45 secondes. Vérifiez la sortie du serveur, puis rechargez cette page.",
  "initialAuth.code": "Code de configuration",
  "initialAuth.codeHelp":
    "Le code à usage unique figure dans la console du serveur ou la sortie du conteneur ou du service. Sur l’application de bureau, ouvrez logs/console.log dans le dossier de données de Scryer. Redémarrer Scryer remplace ce code.",
  "initialAuth.continue": "Enregistrer le mot de passe et continuer",
  "initialAuth.continueWithout":
    "Confirmer l’absence d’authentification et continuer",
  "initialAuth.saving": "Enregistrement…",
  "initialAuth.loadFailed":
    "Impossible de charger l’état de la configuration d’authentification. Réessayez pour continuer.",
  "initialAuth.retry": "Réessayer",
  "initialAuth.saveFailed":
    "Impossible d’enregistrer la configuration d’authentification.",
  "initialAuth.required":
    "Terminez la configuration d’authentification avant de continuer.",
  "initialAuth.alreadyCompleted":
    "La configuration d’authentification est déjà terminée. Actualisez pour continuer.",
  "initialAuth.replaceRequired":
    "Connectez-vous avec le mot de passe administrateur temporaire et remplacez-le.",
  "initialAuth.invalidCode":
    "Saisissez le code de configuration affiché dans la console du serveur ou, sur l’application de bureau, dans logs/console.log du dossier de données de Scryer.",
  "initialAuth.rateLimited":
    "Trop de codes incorrects. Patientez une minute, puis réessayez.",
  "initialAuth.modeConflict":
    "Ce choix est incompatible avec la configuration de démarrage ou le mot de passe fourni.",
  "initialAuth.acknowledgeRequired":
    "Confirmez que vous souhaitez continuer sans authentification.",
  "initialAuth.sessionExpired":
    "Cette session temporaire a expiré. Reconnectez-vous pour continuer.",
  "initialAuth.replacementTitle": "Choisir un nouveau mot de passe",
  "initialAuth.replacementDescription":
    "Vous avez utilisé un mot de passe administrateur temporaire. Remplacez-le par un mot de passe différent que vous seul connaissez.",
  "initialAuth.showPasswords": "Afficher les mots de passe",
  "initialAuth.signOut": "Se déconnecter",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "Le compte externe n'a pas pu être lié.",
  "error.reason.CATALOG_TAG_INVALID": "L'étiquette du titre n'est pas valide.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Saisissez une adresse IP, comme 127.0.0.1 ou 192.168.1.20, sans port.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "SCRYER_BIND définit l'adresse de Scryer sur cette installation ; elle ne peut donc pas être modifiée ici.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Choisissez une adresse ou la valeur par défaut, pas les deux.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer utilise déjà ce paramètre réseau ; aucun redémarrage n'est donc nécessaire.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer ne peut pas se redémarrer lui-même ici. Redémarrez-le de la même manière que vous l'avez démarré.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "Le catalogue des profils de délai n'est pas valide.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "La politique des proxys de confiance n'est pas valide.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "Le profil de partage n'est pas valide.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "Le descripteur du plugin est incompatible avec ce SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "Le descripteur du plugin demande des autorisations d'hôte non valides.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "Les clés d'API ne sont pas prises en charge pour les connexions WebSocket.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Une preuve du client web Scryer est requise pour l'accès WebSocket non authentifié.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "Un nom d'hôte autorisé n'est pas valide. Saisissez jusqu'à 64 noms d'hôte sans schéma, port ni chemin.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "Cette liste omet le nom d'hôte utilisé par cette page ; l'enregistrer bloquerait donc l'accès à cette page. Ajoutez d'abord ce nom.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Ajoutez un proxy de confiance avant de ne faire confiance aux adresses transférées que depuis des proxys de confiance.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Scryer a été atteint via un nom d'hôte qui ne figure pas dans sa liste de noms d'hôte autorisés.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "L'URL de l'artefact pointe vers une destination privée ou autrement interdite.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "L'hôte de l'artefact n'a pas pu être résolu.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "La catégorie de l'indexeur ne correspond pas au sujet de la release.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Les sous-titres scene sont encore en préparation",
  "importHistory.skipReason.ALREADY_IMPORTED": "Déjà importé",
  "importHistory.skipReason.DUPLICATE_FILE": "Fichier en double",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Bloqué par une règle post-téléchargement",
  "importHistory.skipReason.POLICY_MISMATCH":
    "Ne correspond pas à la politique d'importation",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "L'identité du titre n'a pas pu être déterminée",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "L'épisode n'a pas pu être identifié",
  "importHistory.skipReason.NO_VIDEO_FILES": "Aucun fichier vidéo trouvé",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "Le téléchargement contient des exécutables indésirables",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS":
    "Le téléchargement est toujours en cours",
  "importHistory.skipReason.SOURCE_CHANGED":
    "La source a changé après l'inspection",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "La source est temporairement indisponible",
  "importHistory.skipReason.DISK_FULL": "Espace disque insuffisant",
  "importHistory.skipReason.PERMISSION_DENIED": "Autorisation refusée",
  "importHistory.skipReason.PASSWORD_REQUIRED":
    "Mot de passe de l'archive requis",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Extracteur d'archives requis",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "L'extraction de l'archive a expiré",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "L'extraction de l'archive est bloquée jusqu'à une nouvelle tentative",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "Le dossier du titre nécessite votre attention",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "Le fournisseur de la liste a demandé moins de requêtes.",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "Le fournisseur de la liste est injoignable.",
  "error.reason.LIST_SOURCE_FAILED":
    "Le fournisseur n'a pas renvoyé de liste lisible.",
  "error.fallback.accountSecurityVerificationFailed":
    "La vérification de sécurité du compte a échoué.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "L'application connectée n'a pas pu être révoquée.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Les applications connectées n'ont pas pu être chargées.",
  "error.fallback.connectionFailed": "Échec de la connexion",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Connexion réussie, mais la découverte Prowlarr n'a pas pu démarrer",
  "error.fallback.connectionTestFailed": "Échec du test de connexion",
  "error.fallback.embyConnectTestFailed": "Échec du test Emby Connect",
  "error.fallback.failedToCompleteSetup":
    "Impossible de terminer la configuration",
  "error.fallback.failedToCreateLibrary": "Impossible de créer la bibliothèque",
  "error.fallback.failedToFinalizeImport":
    "Impossible de finaliser l'importation",
  "error.fallback.failedToLoadImportActivity":
    "Impossible de charger l'activité d'importation.",
  "error.fallback.failedToLoadImportProgress":
    "Impossible de charger la progression de l'importation",
  "error.fallback.failedToLoadPreview": "Impossible de charger l'aperçu",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Impossible de charger l'état de la découverte Prowlarr",
  "error.fallback.failedToLoadQueue":
    "Impossible de charger la file d'attente.",
  "error.fallback.failedToLoadWarmupProgress":
    "Impossible de charger la progression du préchauffage",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Impossible de relancer la découverte Prowlarr",
  "error.fallback.failedToSave": "Échec de l'enregistrement",
  "error.fallback.failedToUpdateFacetVisibility":
    "Impossible de mettre à jour les types de médias affichés.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Impossible de mettre à jour la préférence Sponsor.",
  "error.fallback.importFailed": "Échec de l'importation",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "Le résultat de la création est incertain. Rechargez les applications OAuth avant de réessayer.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "Cette requête OAuth a un client ou une URI de redirection non valide.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Impossible d'autoriser cette intégration.",
  "error.fallback.unableToCancelImport": "Impossible d'annuler l'importation.",
  "error.fallback.unableToCreateAPIKey": "Impossible de créer la clé d'API.",
  "error.fallback.unableToDeleteOAuthApplication":
    "Impossible de supprimer l'application OAuth.",
  "error.fallback.unableToLoadAPIKeys": "Impossible de charger les clés d'API.",
  "error.fallback.unableToLoadOAuthApplications":
    "Impossible de charger les applications OAuth.",
  "error.fallback.unableToRevokeAPIKey": "Impossible de révoquer la clé d'API.",
  "error.fallback.unableToSaveOAuthApplication":
    "Impossible d'enregistrer l'application OAuth.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Une autre recherche est en cours. Attendez qu'elle se termine ou annulez-la avant de lancer cette recherche.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "La boucle de redirection de l'artefact de téléchargement a été épuisée.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "L'artefact de téléchargement a dépassé la limite de redirections.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "La redirection de l'artefact de téléchargement a bouclé.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Les redirections d'artefact de téléchargement doivent utiliser des URL HTTP(S) ou magnet.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "Le téléchargement d'artefact n'est pas pris en charge : aucun résolveur d'artefact d'indexeur n'est branché.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "La recherche automatique nécessite un titre.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "La recherche automatique nécessite un titre et ne peut pas sélectionner un élément recherché.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "La limite de bande passante doit être supérieure ou égale à zéro.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "La soumission canonique d'un téléchargement nécessite un identifiant de téléchargement.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED":
    "L'identifiant du client est requis.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Le test de connexion n'est pas pris en charge pour ce type de client de téléchargement.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "L'emplacement de redirection de l'artefact de téléchargement n'était pas valide.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "La redirection de l'artefact de téléchargement ne comportait pas d'emplacement.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "La release n'a aucun artefact de téléchargement à récupérer.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "L'URL de téléchargement a été résolue, mais le résultat n'était ni un NZB, ni une URI magnet, ni un fichier torrent.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "L'URL de l'artefact de téléchargement n'est pas valide.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "Le client de téléchargement n'a pas d'URL de base valide.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "JSON de configuration du client de téléchargement non valide.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "La configuration du client de téléchargement est introuvable.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd nécessite une clé API ou un nom d'utilisateur et un mot de passe.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "Le client de téléchargement est désactivé.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Impossible de calculer l'URL de base à partir de la configuration : l'hôte est requis.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "L'élément du client de téléchargement est introuvable.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "Le client de téléchargement est introuvable.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "Aucun client de téléchargement n'est configuré pour ce type.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "Ce type de client de téléchargement n'est pas pris en charge.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Le client de téléchargement est absent ou désactivé.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "Au moins un champ de configuration du client de téléchargement doit être fourni.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "L'URL ne doit pas contenir d'identifiants intégrés.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "L'URL doit inclure un hôte.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "URL non valide.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "L'URL doit utiliser http ou https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "Le téléchargeur HTTP nécessite un chemin absolu pour le répertoire de téléchargement.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "Le répertoire de téléchargement n'est pas un répertoire.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "Le répertoire de téléchargement n'est pas accessible en écriture.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "Le téléchargeur HTTP a besoin d'un répertoire de téléchargement.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "Le répertoire de téléchargement est inaccessible.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "Un téléchargement ne peut pas être mis en pause.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "Un téléchargement ne peut pas être repris.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "L'URL de téléchargement passée par le proxy ne correspond pas à l'origine de l'indexeur attribué.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "Le proxy attribué au client de téléchargement est désactivé.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "Le proxy de téléchargement est introuvable.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "Le client de téléchargement sélectionné n'est plus éligible. Actualisez le routage et réessayez.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "La source du téléchargement doit être une URL NZB.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Une indication de source est requise pour mettre un téléchargement en file.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "La soumission du téléchargement est introuvable.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID":
    "Valeur d'épisode non valide.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Les redirections d'artefact de téléchargement doivent utiliser des URL HTTP(S).",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "Ce téléchargement a déjà été soumis au téléchargeur HTTP.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "Le téléchargement HTTP est introuvable.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "La file du téléchargeur HTTP n'est pas accessible en écriture.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "La file du téléchargeur HTTP ne peut pas être inspectée.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "Un paramètre du téléchargeur HTTP est hors de sa plage autorisée.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Type de recherche par identifiant non pris en charge.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "Une source d'artefact d'indexeur est requise.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "L'URL de base de l'indexeur n'est pas valide.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "L'actualisation des capacités de l'indexeur nécessite son URL de base.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "L'actualisation des capacités de l'indexeur n'a pas reçu son proxy attribué ; refus de l'envoyer directement.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Les paramètres de l'indexeur ne sont pas valides.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "La configuration de l'indexeur est introuvable.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Curseur d'erreurs d'indexeur non valide.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "La correspondance de l'indexeur a changé ; actualisez le routage et réessayez.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "L'indexeur est introuvable.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "Ce fournisseur d'indexeur n'est pas pris en charge.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "Le proxy est désactivé pour cet indexeur.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "Le proxy de l'indexeur est introuvable.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "L'indexeur a résolu un autre élément ; refus de soumettre.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "L'indexeur a résolu une autre page ; refus de soumettre.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "Le routage des indexeurs est indisponible.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "Les paramètres de l'indexeur ont changé pendant la validation ; rechargez et réessayez.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "Au moins un champ de configuration de l'indexeur doit être fourni.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "Un magnet nécessite le protocole torrent.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "Le lancement d'une recherche de cycle de vie nécessite une intention de reçu acceptée.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "Le lancement d'une recherche de cycle de vie nécessite un identifiant d'exécution de tâche préalloué.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Le titre correspondant est introuvable.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "Les épisodes correspondants sont en pause ou déjà en téléchargement. Reprenez l'acquisition en pause ou attendez la fin du téléchargement.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "Aucun client de téléchargement compatible et activé n'est autorisé par le routage.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "L'ID de tâche NZBGet n'est pas valide.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "Le paramètre KeepHistory de NZBGet vaut 0 ; les téléchargements terminés sont donc supprimés avant que Scryer puisse les importer. Réglez KeepHistory sur au moins 1 dans NZBGet.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet ne prend pas en charge cette signature de requête.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "L'ID de file d'attente NZBGet n'est pas valide.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "Cette version de NZBGet est trop ancienne. Scryer nécessite NZBGet 12.0 ou une version plus récente.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "L'artefact NZB résolu dépasse la limite de taille.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "La charge utile NZB téléchargée est un fichier ; seuls les NZB bruts, gzip, zlib ou zstd peuvent être préparés.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "La charge utile NZB compressée n'a pas pu être décompressée.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "La charge utile NZB téléchargée ne ressemblait pas à du XML.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "L'élément racine de la charge utile NZB téléchargée doit être <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "Le décodage du texte XML du NZB a échoué.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "La charge utile NZB téléchargée contient du contenu hors de son élément racine.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "La charge utile NZB téléchargée n'était pas du XML valide : fin de fichier inattendue.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "Le nom de sortie n'est pas un simple nom de fichier.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "L'identifiant de la tâche et le mot de passe de remplacement sont requis.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "L'acquisition est en pause pour du contenu couvert par cette release. Reprenez-la avant de lancer une recherche.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "L'acquisition a été mise en pause pendant que cette recherche attendait. Reprenez-la avant de lancer une recherche.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr a rejeté les identifiants configurés.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "La configuration de Prowlarr n'est pas valide.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Les configurations parentes Prowlarr servent uniquement à la gestion ; recherchez via les indexeurs enfants synchronisés.",
  "httpRelease.refusal.detailsUnavailable":
    "Les détails de cette release ne sont plus disponibles. Relancez la recherche pour la récupérer.",
  "httpRelease.refusal.live":
    "Cette release est un direct, qui ne peut pas être téléchargé.",
  "httpRelease.refusal.upcoming": "Cette release n’a pas encore été publiée.",
  "httpRelease.refusal.removed":
    "Cette release a été retirée par son fournisseur.",
  "httpRelease.refusal.unsupportedTransport":
    "Cette release n’est pas proposée sous une forme que le téléchargeur HTTP peut récupérer.",
  "httpRelease.refusal.separateTracks":
    "Cette release n’est proposée qu’en pistes audio et vidéo séparées, qui ne peuvent pas être combinées.",
  "httpRelease.refusal.noMediaResource":
    "Cette release ne contient aucun fichier média à télécharger.",
  "httpRelease.refusal.noSubtitleResource":
    "Aucun sous-titre dans une langue souhaitée n’est proposé pour cette release.",
  "httpRelease.refusal.noAudioResource":
    "Aucune ressource multimédia ne satisfait les langues audio requises.",
  "httpRelease.refusal.unsupportedAuth":
    "Cette ressource nécessite une connexion auprès du fournisseur que le téléchargeur HTTP ne peut pas fournir.",
  "httpRelease.refusal.unknownContainer":
    "Le contenu téléchargé n'a pas pu être identifié comme un conteneur vidéo pris en charge. Le fichier partiel a été conservé.",
  "httpRelease.refusal.destinationExists":
    "La destination existe déjà. Les fichiers existants n'ont pas été modifiés.",
  "httpRelease.refusal.publicationFailed":
    "Le téléchargement n'a pas pu être publié en toute sécurité sur ce système de fichiers. Le fichier partiel a été conservé.",
  "httpRelease.refusal.recoveryUnverified":
    "La sortie existante n'a pas pu être vérifiée par rapport à ce téléchargement. Elle a été conservée pour inspection.",
  "palette.title": "Palette de couleurs",
  "palette.description":
    "Choisissez une apparence pour votre compte sur tous vos appareils.",
  "palette.scryerDefault": "Scryer par défaut",
  "palette.slate": "Ardoise",
  "palette.ocean": "Océan",
  "palette.forest": "Forêt",
  "palette.plum": "Prune",
  "palette.ember": "Braise",
  "palette.graphite": "Graphite",
  "palette.papyrus": "Papyrus",
  "palette.choose": "Choisir une palette de couleurs",
  "palette.saveFailed":
    "Impossible d'enregistrer votre apparence. Votre sélection précédente a été restaurée.",
  "titleDelete.refusal.selection": "Sélectionnez des titres sans doublons.",
  "titleDelete.refusal.busy": "Une suppression est déjà en cours.",
  "titleDelete.refusal.preview":
    "Actualisez et confirmez l’aperçu de suppression.",
  "titleDelete.refusal.confirmation":
    "Saisissez DELETE pour confirmer la suppression.",
  "titleDelete.refusal.boundary":
    "Le dossier du titre doit être dans une racine de bibliothèque, sans être la racine elle-même.",
  "titleDelete.refusal.ownership":
    "L’appartenance du dossier n’a pas pu être vérifiée. Les fichiers ont été conservés.",
  "titleDelete.refusal.layout":
    "Le dossier ou son contenu ne peut pas être supprimé sans risque comme un seul titre.",
  "titleDelete.refusal.unavailable":
    "Une racine de bibliothèque est indisponible. Rétablissez l’accès et actualisez l’aperçu.",
  "titleDelete.refusal.outsideRoots":
    "Le chemin du fichier est en dehors de toutes les racines de bibliothèque configurées. Corrigez les racines de bibliothèque ou le dossier du titre et actualisez l’aperçu.",
  "queue.attention.downloadPasswordRetry":
    "Une nouvelle tentative de mot de passe du téléchargement attend sa réconciliation. Supprimez ce téléchargement si le client n’a plus la tâche.",
  "titleDelete.refusal.recycle":
    "Le titre a été supprimé, mais certaines entrées de la corbeille n’ont pas pu être purgées.",
  "titleDelete.refusal.retry":
    "Le nettoyage du catalogue a échoué. Obtenez un nouvel aperçu avant de réessayer.",
  "settings.downloadClientHttpDownloadDir": "Dossier de téléchargement",
  "settings.downloadClientHttpDownloadDirHelp":
    "Emplacement des fichiers terminés et de leurs parties, tel que Scryer le voit. Scryer y conserve la file de ce téléchargeur dans un dossier .scryer-http.",
  "settings.downloadClientHttpMaxConcurrentDownloads":
    "Téléchargements simultanés",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "Nombre de releases téléchargées en même temps (1 à 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Connexions par hôte",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "Nombre de téléchargements pouvant lire le même serveur en même temps (1 à 8).",
  "settings.downloadClientHttpBandwidthLimit":
    "Limite de bande passante (Kio/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Limite le téléchargement vers cette machine, partagée par tous les téléchargements de ce client. Vide ou 0 signifie illimitée.",
  "settings.downloadClientTorboxApiKey": "Jeton d'API",
  "settings.downloadClientTorboxApiKeyHelp": "Le jeton d'API du compte TorBox.",
  "settings.downloadClientTorboxCachedOnly": "En cache uniquement",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Refuser les téléchargements que TorBox n'a pas déjà en cache.",
  "httpRelease.refusal.filePathInvalid":
    "Un fichier de ce téléchargement a un chemin qui ne peut pas être enregistré dans son dossier de téléchargement.",
  "httpRelease.refusal.tooManyFiles":
    "Ce téléchargement contient plus de fichiers qu'un téléchargement ne peut en contenir.",
  "httpRelease.refusal.linkKeyInvalid":
    "Un fichier de ce téléchargement n'a pas de référence de lien utilisable.",
  "httpRelease.refusal.linkSourceUnavailable":
    "Un fichier de ce téléchargement nécessite un lien que ce téléchargeur ne peut pas obtenir.",
  "httpRelease.refusal.linkRefused":
    "Le serveur a refusé à plusieurs reprises les liens de téléchargement d'un fichier.",
  "httpRelease.refusal.linkUnavailable":
    "Aucun lien de téléchargement n'est devenu disponible pour un fichier.",
  "httpRelease.refusal.diskFull":
    "Le disque a manqué d'espace pendant le téléchargement d'un fichier.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox a refusé le jeton d'API.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "L'abonnement TorBox n'inclut pas cette fonctionnalité.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "Le compte TorBox a atteint sa limite de téléchargements actifs.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "Le compte TorBox est en période d'attente et n'accepte pas encore de nouveaux téléchargements.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "Le compte TorBox a atteint sa limite mensuelle de téléchargement.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "La limite horaire de nouveaux téléchargements TorBox est atteinte.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "Ce téléchargement dépasse la taille autorisée par l'abonnement TorBox.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox n'a pas ce téléchargement en cache, et ce client n'accepte que les téléchargements en cache.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox n'a pas pu lire le torrent.",
  "error.reason.TORBOX_INVALID_NZB": "Le NZB n'a pas pu être lu.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "Ce téléchargement est déjà dans le compte TorBox.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox ne détient pas cet élément.",
  "error.reason.TORBOX_LINK_OFFLINE":
    "Le lien de téléchargement TorBox est hors ligne.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox limite la fréquence à laquelle il accepte des requêtes.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox est indisponible.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox a signalé un fichier de ce téléchargement comme infecté.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox ne propose un fichier de ce téléchargement que sous forme d'archive zip.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "Ce téléchargement TorBox ne contient aucun fichier vidéo.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox indique que ce téléchargement a échoué.",
  "error.reason.TORBOX_ITEM_MISSING":
    "TorBox ne détient plus ce téléchargement.",
  "error.reason.TORBOX_STALLED": "Ce téléchargement est bloqué sur TorBox.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "Les noms de fichiers de ce téléchargement TorBox ne peuvent pas être enregistrés sur ce système.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "Cette release n'a ni lien magnet, ni fichier torrent, ni NZB à envoyer à TorBox.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox ne prend pas en charge cette action pour ce téléchargement.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "Ce client TorBox n'a pas ce téléchargement.",
  "error.reason.TORBOX_TOKEN_REQUIRED":
    "Le client TorBox n'a pas de jeton d'API.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "Le compte TorBox contient plus d’éléments que Scryer n’en vérifie pour un nouveau téléchargement. Supprimez des éléments dans TorBox.",
  "settings.publicUrlTitle": "URL publique",
  "settings.publicUrlHelp":
    "L’adresse que les personnes et les services utilisent pour joindre Scryer, par exemple https://scryer.example.com. La liaison de comptes et OAuth appliquent un changement immédiatement ; les passkeys, après le redémarrage de Scryer.",
  "settings.publicUrlLabel": "URL publique",
  "settings.publicUrlEnvironmentLocked":
    "Définie par SCRYER_PUBLIC_URL. Modifiez la variable d’environnement pour la changer.",
  "settings.publicUrlInvalid":
    "L’URL publique configurée n’est pas valide et n’est pas utilisée : {{error}}",
  "settings.publicUrlError.invalid_url":
    "Saisissez une URL http ou https absolue, par exemple https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "L’URL publique doit désigner un seul hôte, pas un caractère générique.",
  "settings.publicUrlError.credentials":
    "L’URL publique ne doit pas contenir de nom d’utilisateur ni de mot de passe.",
  "settings.publicUrlError.query_or_fragment":
    "L’URL publique ne doit pas contenir de chaîne de requête ni de fragment.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer est servi à la racine, l’URL publique ne doit donc pas contenir de chemin.",
  "settings.publicUrlError.path_mismatch":
    "Le chemin de l’URL publique doit être vide ou correspondre au chemin de base de Scryer.",
  "settings.publicUrlError.environment_locked":
    "L’URL publique est définie par SCRYER_PUBLIC_URL et ne peut pas être modifiée ici.",
  "settings.publicUrlError.save_and_reset":
    "Enregistrez une URL publique ou effacez-la, pas les deux.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "Ce changement empêche les passkeys enregistrées de fonctionner. Confirmez-le pour enregistrer.",
  "settings.publicUrlPasskeyRestart":
    "Les clés d’accès prennent en compte un changement d’URL publique après le redémarrage de Scryer.",
  "settings.publicUrlClear": "Effacer l’URL publique",
  "settings.publicUrlSaved": "URL publique enregistrée.",
  "settings.publicUrlLoadError": "Impossible de charger l’URL publique.",
  "settings.publicUrlSaveError": "Impossible d’enregistrer l’URL publique.",
  "settings.publicUrlEffectiveValues": "Valeurs effectives",
  "settings.publicUrlColumnSetting": "Paramètre",
  "settings.publicUrlColumnValue": "Valeur",
  "settings.publicUrlColumnSource": "Source",
  "settings.publicUrlEffective": "URL publique",
  "settings.publicUrlBasePath": "Chemin de base",
  "settings.publicUrlBindAddress": "Adresse d’écoute",
  "settings.publicUrlBindPending": "Adresse d'écoute après le redémarrage",
  "settings.networkGroupTitle": "Réseau",
  "settings.networkTitle": "Qui peut accéder à Scryer",
  "settings.networkHelp":
    "Choisissez si seul cet ordinateur ou d'autres ordinateurs de votre réseau peuvent ouvrir Scryer. Les modifications prennent effet après le redémarrage de Scryer.",
  "settings.networkAdvanced": "Avancé",
  "settings.networkCustom": "Une adresse précise sur cet ordinateur",
  "settings.networkCustomLabel": "Adresse IP",
  "settings.networkCustomHelp":
    "Saisissez une adresse IP appartenant à cet ordinateur, par exemple son adresse sur votre réseau. Scryer conserve son port actuel.",
  "settings.networkPinnedEnvironment":
    "Ces contrôles sont désactivés, car SCRYER_BIND dans la configuration de lancement de Scryer remplace ce paramètre. Les exécutions de développement lancées avec cargo xtask serve le définissent automatiquement. Modifiez l'adresse dans votre configuration de lancement et redémarrez Scryer, ou retirez le remplacement pour la gérer ici.",
  "settings.networkPinnedContainer":
    "L'accès réseau est déterminé par les ports que publie votre conteneur ; il ne peut donc pas être modifié ici.",
  "settings.networkClear": "Utiliser la valeur par défaut",
  "settings.networkSaved": "Accès réseau enregistré.",
  "settings.networkLoadError": "Impossible de charger l'accès réseau.",
  "settings.networkSaveError": "Impossible d'enregistrer l'accès réseau.",
  "settings.networkPendingSource": "Après le redémarrage",
  "settings.networkRestartPending":
    "Scryer écoutera sur {{address}} après son redémarrage.",
  "settings.networkRestartNow": "Redémarrer maintenant",
  "settings.networkRestarting": "Redémarrage de Scryer…",
  "settings.networkRestartUnreachable":
    "Scryer ne répond plus depuis 45 secondes. Si vous avez modifié qui peut y accéder, ouvrez-le à sa nouvelle adresse ({{address}}) ou consultez la sortie du serveur.",
  "settings.networkRestartFailed": "Impossible de redémarrer Scryer.",
  "settings.networkFallbackTitle":
    "Scryer écoute sur {{address}} au lieu de l'adresse configurée.",
  "settings.networkFallback.unbindable":
    "Scryer n'a pas pu utiliser {{address}} ; il est donc resté accessible uniquement depuis cet ordinateur. Vérifiez que l'adresse appartient à cet ordinateur, puis choisissez de nouveau.",
  "settings.networkFallback.storedInvalid":
    "L'adresse réseau enregistrée n'est pas valide ; Scryer a donc utilisé sa valeur par défaut. Choisissez de nouveau pour la remplacer.",
  "settings.networkFallback.storedUnreadable":
    "L'adresse réseau enregistrée n'a pas pu être lue ; Scryer a donc utilisé sa valeur par défaut. Choisissez de nouveau pour la remplacer.",
  "settings.publicUrlTrustedProxies": "Proxys de confiance",
  "settings.publicUrlPasskeyRpId":
    "ID de la partie de confiance des clés d’accès",
  "settings.publicUrlPasskeyRpOrigin": "Origine des clés d’accès",
  "settings.publicUrlNotSet": "Non défini",
  "settings.publicUrlSourceEnvironment": "Environnement",
  "settings.publicUrlSourceSettings": "Paramètres enregistrés",
  "settings.publicUrlSourceDefault": "Par défaut",
  "settings.publicUrlSourcePublicUrl": "URL publique",
  "settings.publicUrlPasskeyWarningTitle":
    "Les clés d’accès existantes cesseront de fonctionner",
  "settings.publicUrlPasskeyWarningChanged":
    "Des passkeys sont enregistrées pour {{rpId}}. Après le prochain redémarrage, les passkeys passent à {{nextRpId}} et aucune passkey existante ne permettra plus de se connecter.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Des passkeys sont enregistrées pour {{rpId}}. Cette URL publique ne peut pas porter de passkeys (il faut un nom de domaine https, ou localhost) : après le prochain redémarrage, les passkeys sont désactivées et aucune passkey existante ne permettra plus de se connecter.",
  "settings.publicUrlPasskeyWarningCounts":
    "{{users}} utilisateurs ont des passkeys. {{passkeyOnly}} d’entre eux n’ont pas d’application d’authentification comme second facteur et seront bloqués : ils ne pourront plus se connecter tant que leurs facteurs ne seront pas réinitialisés.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer n’a pas pu compter les passkeys enregistrées ; partez du principe que certains utilisateurs seront bloqués.",
  "settings.publicUrlPasskeyWarningRecovery":
    "Pour rétablir l’accès, un administrateur qui peut encore se connecter peut ouvrir {{users}} et utiliser {{reset}} pour chaque utilisateur bloqué ; ou rétablissez l’URL publique et redémarrez Scryer ; ou démarrez Scryer avec SCRYER_RECOVERY_ADMIN_PASSWORD pour vous connecter en tant qu’administrateur de récupération.",
  "settings.publicUrlPasskeyWarningConfirm": "Enregistrer quand même",
  "settings.pluginSettings": "Paramètres du plugin",
  "settings.pluginSettingsLoadFailed":
    "Impossible de charger les paramètres du plugin.",
  "settings.pluginSettingsLoading": "Chargement des paramètres du plugin…",
  "settings.additionalArchivePasswords": "Mots de passe supplémentaires",
  "settings.additionalArchivePasswordsHelp":
    "Un mot de passe par ligne. Essayés uniquement lorsqu'une archive nécessite un mot de passe.",
  "settings.pluginSecretSaved":
    "Une valeur est enregistrée. Saisissez une valeur de remplacement ou effacez-la.",
  "settings.showEnteredPasswords": "Afficher les mots de passe saisis",
  "settings.hideEnteredPasswords": "Masquer les mots de passe saisis",
  "settings.pluginSettingsSaveFailed":
    "Impossible d'enregistrer les paramètres du plugin.",
  "settings.regoValidationUnavailable":
    "Validation indisponible. Vérifiez votre connexion et réessayez d'enregistrer.",
  "settings.regoValidationFailed":
    "La validation de la règle a échoué. Afficher les erreurs.",
  "settings.regoFileAvailability":
    "Disponible uniquement lors du calcul du score d'un fichier importé disposant d'informations multimédias. Pendant les recherches de releases, input.file vaut null ; vérifiez-le avant de lire ses champs.",
  "settings.regoExtraAvailability":
    "Attributs fournis par l'indexeur. Les clés varient selon l'indexeur et ne sont pas suggérées.",
  "settings.regoSnippetLabel": "Extrait",
  "settings.regoHelper.blockScore":
    "Renvoie la pénalité de blocage standard (-10000). D'autres entrées de score peuvent toujours compenser cette pénalité.",
  "settings.regoHelper.sizeGib":
    "Convertit un nombre d'octets en gibioctets (Gio).",
  "settings.regoHelper.langMatches":
    "Compare un code de langue avec un autre code ou un alias de langue pris en charge.",
  "settings.regoHelper.normalizeSource":
    "Normalise un libellé de source, par exemple webdl en WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Normalise un libellé de codec, par exemple x265 en H.265.",
  "settings.regoHelper.lower": "Convertit une chaîne en minuscules.",
  "settings.regoHelper.upper": "Convertit une chaîne en majuscules.",
  "settings.regoHelper.count":
    "Compte les éléments d'un tableau, d'un ensemble ou d'un objet, ou les caractères d'une chaîne.",
  "settings.regoHelper.objectGet":
    "Lit une clé d'objet et renvoie la valeur par défaut si elle est absente. Utilisez un fait d'entrée nommé dans les règles de demande et de cycle de vie.",
  "settings.regoHelper.startsWith":
    "Indique si une chaîne commence par un préfixe.",
  "settings.regoSnippet.scoreEntry":
    "Ajouter un ajustement de score nommé lorsqu'une condition sur la release est remplie.",
  "settings.regoSnippet.tagScore":
    "Ajouter un ajustement de score pour une étiquette de titre. Remplacez les espaces réservés de l'étiquette et du score.",
  "settings.regoSnippet.nullableField":
    "Vérifier la présence d'un groupe de release avant de comparer son nom en minuscules.",
  "settings.regoSnippet.denyRequest":
    "Refuser une demande lorsque son fait de contenu pour adultes est vrai.",
  "settings.regoSnippet.manualRequest":
    "Exiger une vérification manuelle lorsque le nombre d'approbations récentes atteint un seuil.",
  "settings.regoHelper.daysSince":
    "Nombre de jours entiers entre un horodatage RFC3339 et le moment de l'évaluation. Règles de cycle de vie uniquement.",
  "settings.regoSnippet.unmonitorTagged":
    "Arrêter la surveillance d'un sujet qui porte une étiquette.",
  "settings.regoSnippet.tagAfterDays":
    "Étiqueter un sujet ajouté il y a plus d'un certain nombre de jours.",
  "settings.regoSnippet.setProfile":
    "Déplacer les titres volumineux vers un profil de qualité nommé.",
  "settings.trustedProxiesTitle":
    "Proxys de confiance pour la limitation de débit",
  "settings.trustedProxiesHelp":
    "Ne faire confiance à X-Forwarded-For que depuis ces adresses de proxy lors de l'identification des clients pour la limitation de débit. Cela ne modifie ni les règles de connexion, ni l'accès local, ni les exemptions de limitation de débit. Les modifications s'appliquent immédiatement.",
  "settings.trustedProxiesAddresses":
    "Adresses IPv4, IPv6 ou CIDR (une par ligne ou séparées par des virgules)",
  "settings.trustedProxiesEmptyHelp":
    "Enregistrer une liste vide ne fait confiance à aucun proxy. Les paramètres enregistrés remplacent SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Source : paramètres enregistrés",
  "settings.trustedProxiesEnvironmentSource":
    "Source : environnement (par défaut, aucun proxy de confiance)",
  "settings.trustedProxiesReset":
    "Utiliser l'environnement/la valeur par défaut",
  "settings.trustedProxiesSaved":
    "Politique des proxys de confiance appliquée.",
  "settings.trustedProxiesLoadError":
    "Impossible de charger les paramètres des proxys de confiance.",
  "settings.trustedProxiesSaveError":
    "Impossible d'enregistrer les paramètres des proxys de confiance.",
  "mediaInfo.discIntactImport":
    "L'image disque est importée en un seul fichier. Associez explicitement chaque titre créé à un épisode.",
  "mediaInfo.discReviewRequired": "L'analyse du disque doit être vérifiée",
  "mediaInfo.discImportMovie": "Importer le film",
  "mediaInfo.discSkip": "Ignorer (non attribué)",
  "mediaInfo.discAutomaticChoice": "Titre le plus long automatiquement",
  "mediaInfo.discNoTitles":
    "Aucun titre de disque pris en charge n'a été trouvé. La source restera en place.",
  "scoring.mandatoryRejection": "Exigence obligatoire non satisfaite",
  "scoring.finalScoreRejection": "Score final refusé",
  "settings.refFnBlockScore":
    "Renvoie -10000 comme pénalité que les autres scores peuvent compenser",
  "settings.refFnSizeGib":
    "Convertit des octets en Gio (ex. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Compare des codes ISO 639-3 en tenant compte des alias (ex. scryer.lang_matches("jpn", "ja") est vrai)',
  "settings.refFnNormalizeSource":
    "Normalise les noms de source (ex. « webdl » devient « WEB-DL »)",
  "settings.refFnNormalizeCodec":
    "Normalise les noms de codec (ex. « h264 » devient « H.264 »)",
  "settings.refSectionSandbox": "Bac à sable et restrictions",
  "settings.refSandboxIntro":
    "Toutes les règles utilisateur s'exécutent dans un évaluateur Rego isolé avec les restrictions suivantes :",
  "settings.refSandboxNoIO":
    "Aucun accès au réseau ni au système de fichiers — les règles ne peuvent pas faire de requêtes HTTP, lire des fichiers ni effectuer d'E/S. Les fonctions intégrées OPA standard comme http.send ne sont pas disponibles.",
  "settings.refSandboxPkgIsolation":
    "Isolation des packages — chaque règle est automatiquement placée dans son propre package et ne peut pas modifier une autre règle. Une règle qui n'est pas une règle de base peut lire la sortie d'une autre règle via data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Entrée en lecture seule — les règles peuvent seulement lire le document input. Elles ne peuvent pas modifier l'état de l'application ni conserver de données entre deux évaluations.",
  "settings.refSandboxOutputRestricted":
    "Sortie limitée à score_entry — seule la map score_entry est extraite de chaque règle. Toutes les autres définitions ou affectations sont ignorées.",
  "settings.refSandboxIntegerOnly":
    "Deltas de score entiers uniquement — les valeurs de score_entry doivent être des entiers dans la plage i32. Les nombres à virgule sont rejetés lors de la validation (utilisez round() ou ceil() pour les convertir).",
  "settings.refSandboxValidation":
    "Validation avant enregistrement — les règles sont compilées et testées à blanc sur une entrée synthétique avant de pouvoir être enregistrées. Les règles non valides sont rejetées.",
  "settings.refSandboxErrorIsolation":
    "Isolation des erreurs — si une règle échoue à l'exécution, toutes les autres continuent d'être évaluées normalement. Pendant le scoring, l'échec est journalisé et la règle contribue 0. Lors de la vérification d'importation après téléchargement, un échec de votre règle met l'importation en attente d'examen.",
  "settings.refSectionOutput": "Format de sortie des règles",
  "settings.refOutputIntro":
    "Les règles doivent définir une règle score_entry qui renvoie une map de clés texte (codes de score) vers des valeurs entières (deltas de points). Les valeurs positives favorisent la release, les valeurs négatives la pénalisent, et scryer.block_score() ajoute une pénalité récupérable de -10000. L'éligibilité est décidée après toutes les contributions ; les exigences obligatoires du profil restent bloquantes. Les règles basées sur le fichier n'ont naturellement aucun effet avant le téléchargement, car input.file vaut null jusqu'à l'évaluation après téléchargement.",
  "label.ready": "Prêt",
  "label.moreInfo": "Plus d'informations",
  "label.search": "Rechercher",
  "label.autoSearch": "Recherche automatique",
  "label.interactiveSearch": "Recherche interactive",
  "label.interactive": "Interactif",
  "label.searching": "Recherche en cours",
  "help.autoSearchTooltip":
    "Recherche automatique et mise en file d'attente de la dernière version correspondante pour cet élément.",
  "help.interactiveSearchTooltip":
    "Lancer une recherche maintenant et ouvrir le sélecteur de versions pour choisir quoi mettre en file d'attente.",
  "series.searchSeason": "Rechercher un pack de saison",
  "help.seasonSearchTooltip":
    "Rechercher sur les indexeurs un pack de saison pour cette saison.",
  "series.interactiveSearchSeason": "Rechercher la saison",
  "help.seasonInteractiveSearchTooltip":
    "Rechercher maintenant toute cette saison et choisir la release à mettre en file d'attente.",
  "label.refresh": "Actualiser",
  "label.refreshing": "Actualisation…",
  "label.retry": "Réessayer",
  "label.save": "Enregistrer",
  "label.saving": "Enregistrement…",
  "label.loading": "Chargement…",
  "label.moveUp": "Monter",
  "label.moveDown": "Descendre",
  "label.update": "Mettre à jour",
  "label.name": "Nom",
  "label.load": "Charger",
  "label.edit": "Modifier",
  "label.delete": "Supprimer",
  "label.account": "Compte",
  "label.actions": "Actions",
  "label.advanced": "Avancé",
  "label.custom": "Personnalisé",
  "label.create": "Créer",
  "label.cancel": "Annuler",
  "folderBrowser.selectPath": "Sélectionner un chemin",
  "folderBrowser.go": "Aller",
  "folderBrowser.descriptionFileOrFolder":
    "Parcourez les chemins sur l'hôte Scryer et sélectionnez un fichier ou un dossier.",
  "folderBrowser.descriptionFile":
    "Parcourez les chemins sur l'hôte Scryer et sélectionnez un fichier.",
  "folderBrowser.descriptionFolder":
    "Parcourez les chemins sur l'hôte Scryer et sélectionnez un dossier.",
  "folderBrowser.loading": "Chargement des dossiers",
  "folderBrowser.emptyFilesAndFolders": "Aucun fichier ni sous-répertoire",
  "folderBrowser.emptyFolders": "Aucun sous-répertoire",
  "folderBrowser.error": "Impossible de parcourir le chemin.",
  "folderBrowser.browseRoot": "Parcourir /",
  "folderBrowser.selectFolder": "Sélectionner le dossier",
  "folderBrowser.newFolder": "Nouveau dossier",
  "folderBrowser.newFolderName": "Nom du dossier",
  "folderBrowser.create": "Créer",
  "folderBrowser.newFolderFailed": "Impossible de créer le dossier.",
  "label.discard": "Abandonner les modifications",
  "error.passwordLengthRequirement":
    "Le mot de passe ne respecte pas la longueur requise par la configuration.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "La réauthentification par mot de passe n'est pas disponible pour ce compte.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Le mot de passe est requis.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Le compte Plex est déjà lié ou invité.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Les invitations Plex nécessitent de sélectionner un utilisateur Plex dans le sélecteur.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Les invitations Plex nécessitent un jeton Plex enregistré afin que Scryer puisse déterminer l'identifiant immuable de l'utilisateur.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "La détection du serveur Plex est requise avant d'utiliser Plex pour l'authentification.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "Le répertoire de sauvegarde préparé contient une entrée non prise en charge.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "La connexion recovery-admin est gérée par l'environnement.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "L'utilisateur administrateur de récupération est géré en externe et ne peut pas être réparé pour la connexion locale.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "La release candidate a expiré ; relancez la recherche.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Le jeton de release candidate a une portée d'ensemble d'épisodes vide.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Type de jeton de release candidate non valide.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Il manque l'identifiant de portée de collection au jeton de release candidate.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Il manque l'identifiant de portée d'épisode au jeton de release candidate.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Il manque l'identifiant de portée d'ensemble d'épisodes au jeton de release candidate.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Il manque l'identifiant de portée de film de série au jeton de release candidate.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Le jeton de release candidate nécessite un indice de source.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Le jeton de release candidate nécessite un titre source.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "La portée du jeton de release candidate ne correspond pas à la requête.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Le sujet du jeton de release candidate ne correspond pas à l'acteur.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "Le titre du jeton de release candidate ne correspond pas à la requête.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Le jeton de release candidate a une portée inconnue.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "La release indique moins de seeders que le minimum de cet indexeur.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "Le facteur de vérification de connexion demandé n'est pas disponible.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "Le nom d'utilisateur recovery-admin est réservé à la récupération de l'instance.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Les jetons d'authentification restreints ne peuvent pas porter de capacités d'acteur.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME entre en conflit avec un nom d'utilisateur existant ; utilisez son orthographe exacte enregistrée.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME doit désigner un administrateur local non réservé.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "Le compte initial sélectionné doit déjà être un administrateur local complet activé ; utilisez la récupération en cas de blocage.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "L'utilisateur Emby sélectionné est introuvable sur le serveur configuré.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "L'utilisateur Jellyfin sélectionné est introuvable sur le serveur configuré.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "L'utilisateur Plex sélectionné est introuvable sur le compte configuré.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "La durée de session doit être comprise entre 1 et 365 jours.",
  "error.reason.SECURITY_TOKEN_INVALID": "Jeton non valide.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Le sujet du jeton n'existe plus.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "Sujet du jeton inconnu.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP est déjà activé.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "Le défi TOTP a expiré ou n'existe pas. Reconnectez-vous.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "Le défi d'inscription TOTP a expiré.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "Le nom d'utilisateur est requis.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "Cet utilisateur existe déjà.",
  "error.reason.SECURITY_USER_NOT_FOUND": "L'utilisateur est introuvable.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Modifiez votre propre mot de passe depuis votre profil, pas depuis la gestion des utilisateurs.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID":
    "Hachage de mot de passe v2 non valide.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "La connexion de l'identité externe vérifiée ne correspond pas à la connexion demandée.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "Le fournisseur de l'identité externe vérifiée ne correspond pas au fournisseur demandé.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "Vous n'avez pas l'autorisation d'effectuer cette action.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Le téléchargement terminé est introuvable.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "Le client de téléchargement est associé à un proxy désactivé.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "L'identifiant de l'élément du client de téléchargement est requis.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Ce client de téléchargement utilise un proxy qui n'existe plus. Choisissez-lui un autre proxy.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "Vous n'avez pas accès à cette bibliothèque.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Opération de maintenance en cours.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG n'a renvoyé aucune métadonnée pour ce film.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "Une identité de titre est requise.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE":
    "Les identifiants de titre doivent être positifs.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "L'intervalle d'interrogation de l'acquisition doit être d'au moins 1 seconde.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Les seuils d'acquisition ne peuvent pas être négatifs.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "L'intervalle de parcours de l'acquisition doit être d'au moins 1 seconde.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Les paramètres propres aux anime nécessitent une bibliothèque d'anime.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Les paramètres propres aux anime nécessitent la portée anime.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Saisissez un nom de dossier.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "Ce nom est réservé et ne peut pas être utilisé pour un dossier.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    'Les noms de dossier ne peuvent pas contenir / \\ : * ? " < > | ni de caractères de contrôle.',
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Les noms de dossier ne peuvent pas se terminer par un point.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Les noms de dossier ne peuvent pas commencer par un point, sinon le dossier serait masqué.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "Ce nom est trop long pour ce lecteur.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "Ce lecteur n'accepte pas ce nom. Essayez un nom plus simple.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Choisissez un chemin de dossier absolu.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "Le dossier courant n'existe plus ou est inaccessible.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "Le chemin courant est un fichier, pas un dossier.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "Un fichier ou un dossier portant ce nom existe déjà ici. Certains lecteurs ne distinguent pas les majuscules des minuscules.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer n'est pas autorisé à créer des dossiers ici. Vérifiez les permissions du dossier pour l'utilisateur sous lequel Scryer s'exécute (PUID et PGID dans Docker).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "Ce lecteur est en lecture seule. Si Scryer s'exécute dans Docker, vérifiez que le volume n'est pas monté en lecture seule (:ro).",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "Le lecteur est plein ou son quota de stockage est épuisé.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "Ce dossier contient déjà autant de sous-dossiers que son lecteur le permet.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "Cet emplacement ne permet pas de créer des dossiers.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "Le lecteur ou le partage réseau ne répond pas. Vérifiez qu'il est connecté et monté.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer n'a pas pu créer le dossier. Le journal du serveur contient les détails.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Les entrées de filtre du catalogue ne peuvent pas être vides.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Choisissez une note minimale comprise entre 0 et 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Choisissez des étiquettes de catalogue valides.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "L'année minimale ne peut pas dépasser l'année maximale.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED":
    "Saisissez une clé de configuration.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Saisissez un nombre fini valide.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Fournissez exactement une valeur de configuration.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "La valeur de configuration est hors de sa plage autorisée.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Choisissez la tâche personnalisée à exécuter.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "Un identifiant de tâche personnalisée ne peut être utilisé qu'avec une tâche personnalisée.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Choisissez un type de média pris en charge.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Les entrées de filtre de découverte ne peuvent pas être vides.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Choisissez un nombre valide de résultats par section.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Choisissez une section de découverte à ouvrir.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Choisissez une note minimale comprise entre 0 et 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Choisissez une surface de découverte prise en charge.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "L'année minimale ne peut pas dépasser l'année maximale.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "Le client de téléchargement est introuvable.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "Le client de téléchargement sélectionné utilise un autre type de fournisseur.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "L'identifiant du téléchargement n'est pas valide.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Choisissez un type d'événement d'historique de titre pris en charge.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Chaque requête doit avoir une clé d'idempotence unique.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "Une clé d'idempotence est requise.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "La bibliothèque sélectionnée a un autre type de média.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Chaque racine source ne peut être associée qu'une seule fois.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "La correspondance a un type de média incompatible.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Associez chaque racine source avant de continuer.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Connectez une source ou ajoutez une correspondance.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Reconnectez-vous pour détecter la racine source avant de l'associer.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "La correspondance de source nécessite une clé et un type de source.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "La correspondance ne correspond pas à la source connectée.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "La correspondance fait référence à une source qui n'a pas été sélectionnée.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Choisissez une seule source Prowlarr.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Choisissez une racine appartenant à la bibliothèque sélectionnée.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Attendez la fin de la détection des sources avant de continuer.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Connectez au moins une source Arr ou Prowlarr.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Saisissez l'URL de base de l'instance Arr.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Choisissez entre 1 et 100 erreurs d'indexeur.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Connectez-vous avec une session interactive pour continuer.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Choisissez une seule politique d'épisodes pour une liste de séries ou d'anime.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Choisissez des exclusions canoniques valides.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Choisissez la liste à exclure.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Choisissez un type de média pour ce filtre de liste.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Choisissez une langue originale prise en charge.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Seules les listes publiques peuvent être suivies ici.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Réduisez le nombre de filtres de note minimale.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Choisissez une note minimale dans l'échelle de la source.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Choisissez une échelle pour le filtre de note.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Choisissez une source de notes prise en charge.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Saisissez une valeur pour le filtre de note.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Choisissez un chemin de destination ou une racine, pas les deux.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Choisissez soit des titres, soit une racine de bibliothèque.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Choisissez des exigences MFA cohérentes pour cette méthode de connexion.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Choisissez une exigence MFA pour la connexion Jellyfin.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "La règle de cycle de vie est introuvable.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Saisissez une date de métadonnées valide.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Saisissez un identifiant de métadonnées valide.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "Le canal de notification est introuvable.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Choisissez un protocole de proxy pris en charge.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Choisissez un fournisseur de proxy pris en charge.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "Le délai d'expiration de la requête doit être positif.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Saisissez un identifiant de profil de qualité.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Saisissez un nom de profil de qualité.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Saisissez au moins 1 pour le nombre minimal d'épisodes manquants pour un pack.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Saisissez un pourcentage de 0 à 100 pour les packs multisaisons.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Ajoutez au moins un niveau de qualité.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Saisissez une valeur de profil de qualité valide.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Les données supplémentaires de la release doivent être un objet JSON.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Choisissez à la fois une saison et un épisode.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "Une recherche de film de série ne peut pas inclure de saison ni d'épisode.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "Cette recherche porte sur un titre, pas sur du texte libre. Lancez plutôt une recherche en texte libre sous forme de recherche interactive.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Choisissez un titre pour lequel rechercher des releases.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Choisissez une durée de bail ou un bail illimité, pas les deux.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Utilisez les options du titre pour modifier les étiquettes réservées.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "La restauration n'est disponible qu'avant la fin de la configuration.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "La restauration n'est pas disponible pour cette installation.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Inspectez de nouveau l'archive de restauration avant de continuer.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "L'archive de restauration envoyée n'est pas valide.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "L'envoi de restauration est introuvable. Inspectez de nouveau l'archive.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED":
    "Choisissez un dossier racine.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Choisissez un sujet pour les exclusions d'épisodes ou de saisons.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Choisissez une règle enregistrée ou un filtre non enregistré, pas les deux.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Choisissez une règle enregistrée ou fournissez un brouillon avec son action.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Choisissez des titres ou une bibliothèque, pas les deux.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Choisissez des titres ou une bibliothèque à prévisualiser.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Saisissez la source de la règle pour prévisualiser ce filtre.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Sélectionnez des titres lorsque vous sélectionnez des sujets, sans sélection de bibliothèque.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Confirmez l'exécution du script shell intégré.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "Le script est introuvable.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "Le chemin du script doit être absolu.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED":
    "Saisissez le chemin d'un fichier de script.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Remplissez les champs requis pour cette planification.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Créez un nouveau script pour utiliser un autre déclencheur.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Choisissez un type de script de post-traitement pris en charge.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Prévisualisez et confirmez les fichiers de sous-titres avant de les supprimer.",
  "error.reason.INTERFACE_TAG_NOT_FOUND":
    "L'étiquette du titre est introuvable.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID": "Saisissez un horodatage valide.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "Cette installation n'est pas éligible à la mise à niveau demandée.",
  "error.libraryScanAlreadyRunning":
    "Une analyse de bibliothèque est déjà en cours.",
  "error.externalImportSessionGone":
    "Cette session d'importation a expiré. Reconnectez-vous pour continuer.",
  "error.tagAlreadyExists": "Une étiquette portant ce nom existe déjà.",
  "error.ruleTargetsPerson":
    "La gestion des autorisations est requise pour utiliser les champs du demandeur dans une règle.",
  "error.rulePackUpToDate": "Ce pack de règles est déjà à jour.",
  "error.lifecycleArmCountMismatch":
    "Le nombre de candidats a changé. Vérifiez et confirmez de nouveau le nombre actuel.",
  "error.mfaStepUpRequired":
    "La vérification des paramètres a expiré. Saisissez un code d'authentificateur pour continuer.",
  "error.reauthenticationRequired": "Vérifiez votre identité pour continuer.",
  "error.rateLimited": "Trop de requêtes. Réessayez dans un instant.",
  "error.authenticationRequired": "Connectez-vous pour continuer.",
  "error.internal": "Erreur interne du serveur",
  "error.internalReference":
    "Erreur interne du serveur. Identifiant de référence : {{id}}",
  "error.disconnected": "Déconnecté",
  "label.clear": "Effacer",
  "label.add": "Ajouter",
  "label.remove": "Retirer",
  "label.yes": "Oui",
  "label.no": "Non",
  "label.filter": "Filtre",
  "label.filterOptions": "Filtrer les options",
  "label.noMatchingOptions": "Aucune option correspondante",
  "label.filters": "Filtres",
  "label.enabled": "Activé",
  "label.disabled": "Désactivé",
  "label.createEnabled": "Créer activée",
  "label.createDisabled": "Créer désactivée",
  "unit.seconds": "secondes",
  "label.enable": "Activer",
  "label.disable": "Désactiver",
  "label.version": "Version",
  "label.type": "Type",
  "label.title": "Titre",
  "label.status": "État",
  "label.duration": "Durée",
  "label.output": "Sortie",
  "label.testConnection": "Tester la connexion",
  "external.openOn": "Ouvrir sur {{site}}",
  "label.unknown": "Inconnu",
  "label.multiEpisodePack": "Pack multi-épisodes",
  "label.multiEpisodePackHint":
    "Cette release couvre plus que l'épisode que vous avez recherché.",
  "label.unchanged": "Inchangé",
  "label.deleting": "Suppression…",
  "label.default": "par défaut",
  "label.language": "Langue",
  "label.movies": "Films",
  "label.series": "Séries",
  "label.anime": "Anime",
  "label.unknownType": "type inconnu",
  "label.yearUnknown": "année inconnue",
  "label.noArt": "pas d'illustration",
  "label.none": "Aucun",
  "color.magenta": "Magenta",
  "color.crab": "Crabe",
  "nav.dashboard": "Tableau de bord",
  "nav.movies": "Films",
  "nav.series": "Séries",
  "nav.anime": "Animé",
  "nav.discovery": "Découverte",
  "nav.activity": "Activité",
  "nav.calendar": "Calendrier",
  "nav.settings": "Paramètres",
  "nav.library": "Bibliothèque",
  "nav.catalog": "Catalogue",
  "nav.import": "Importer",
  "nav.requests": "Demandes",
  "requests.empty": "Aucune demande en attente pour ce filtre.",
  "requests.emptyMine": "Aucune demande pour ce filtre.",
  "requests.mode.admin": "File d'attente",
  "requests.mode.mine": "Les miennes",
  "requests.approve": "Approuver",
  "requests.approveTitle": "Approuver la demande",
  "requests.approvedQualityProfile": "Profil de qualité approuvé",
  "requests.approvedMonitorType": "Surveillance approuvée",
  "requests.dismiss": "Ignorer",
  "requests.reopen": "Rouvrir",
  "requests.requesterFilter.label": "Demandeur",
  "requests.requesterFilter.all": "Tous les demandeurs",
  "status.requestReopened": "Demande rouverte pour {{name}}.",
  "requests.modify": "Modifier",
  "requests.modifyTitle": "Modifier la demande",
  "requests.saveChanges": "Enregistrer les modifications",
  "requests.cancelRequest": "Annuler la demande",
  "requests.requesters": "Demandeurs",
  "requests.requestedQualityProfile": "Profil de qualité demandé",
  "nav.logs": "Journaux",
  "nav.serviceLogs": "Journaux du service",
  "nav.auditLogs": "Journaux d'audit",
  "nav.users": "Utilisateurs",
  "nav.securityAccess": "Sécurité et accès",
  "nav.mobileTitle": "Navigation Scryer",
  "nav.mobileDescription": "Navigation principale de Scryer",
  "nav.mobileTrigger": "Ouvrir la navigation",
  "nav.group.overview": "Vue d’ensemble",
  "nav.group.catalogs": "Catalogues",
  "nav.group.discover": "Découvrir",
  "nav.group.requests": "Demandes",
  "nav.group.automation": "Automatisation",
  "nav.group.integrations": "Intégrations",
  "nav.group.system": "Système",
  "nav.group.more": "Plus",

  "dashboard.commandDescription": "Vue d’ensemble des opérations",
  "dashboard.greetingMorning": "Bonjour, {{name}}",
  "dashboard.greetingAfternoon": "Bon après-midi, {{name}}",
  "dashboard.greetingEvening": "Bonsoir, {{name}}",
  "dashboard.attentionCount": "{{count}} éléments nécessitent votre attention",
  "dashboard.attentionCountOne": "1 élément nécessite votre attention",
  "dashboard.allClear": "Tout fonctionne normalement.",
  "dashboard.sourceRequests": "demandes",
  "dashboard.sourceImports": "importations",
  "dashboard.sourcePlugins": "plugins",
  "dashboard.sourceIndexers": "indexeurs",
  "dashboard.pluginUpdateCount": "{{count}} mises à jour de plugins",
  "dashboard.pluginUpdateCountOne": "1 mise à jour de plugin",
  "dashboard.pluginBreaking": "Rupture",
  "dashboard.pluginUpdateAll": "Tout mettre à jour",
  "dashboard.pluginManage": "Gérer",
  "dashboard.statLibrary": "Bibliothèque",
  "dashboard.statWindow": "24 h",
  "dashboard.metricMovies": "films",
  "dashboard.metricSeries": "séries",
  "dashboard.metricAnime": "animes",
  "dashboard.metricQueued": "en file",
  "dashboard.metricUpgrades": "améliorations",
  "dashboard.metricImported": "importés",
  "dashboard.metricFailed": "échecs",
  "dashboard.deltaHint": "Évolution par rapport aux 24 heures précédentes",
  "dashboard.manualImports": "Imports manuels",
  "dashboard.recentlyImported": "Importés récemment",
  "dashboard.storage": "Stockage",
  "dashboard.activeQueue": "File active",
  "dashboard.viewAll": "Tout",
  "dashboard.approveRequest": "Approuver {{name}}",
  "dashboard.dismissRequest": "Rejeter {{name}}",
  "dashboard.upgradeBadge": "Amélioration",
  "dashboard.newImportBadge": "Nouvelle importation",
  "dashboard.emptyRequests": "Aucune demande en attente.",
  "dashboard.emptyImports": "Aucun import ne nécessite d’action.",
  "dashboard.emptyImported": "Rien n’a encore été importé.",
  "dashboard.emptyIndexers": "Aucun indexeur configuré.",
  "dashboard.emptyClients": "Aucun client de téléchargement configuré.",
  "dashboard.emptyStorage": "Aucun dossier racine configuré.",
  "dashboard.emptyQueue": "Aucun téléchargement en cours.",
  "dashboard.columnIndexer": "Indexeur",
  "dashboard.columnSearch": "Recherches",
  "dashboard.columnGrab": "Captures",
  "dashboard.columnFail": "Échecs",
  "dashboard.columnQuota": "Quota",
  "dashboard.columnStatus": "État",
  "dashboard.columnClient": "Client",
  "dashboard.columnActive": "Actifs",
  "dashboard.columnQueue": "File",
  "dashboard.healthCount": "{{healthy}}/{{total}} en bon état",
  "dashboard.erroringCount": "{{count}} en erreur",
  "dashboard.erroringCountOne": "1 en erreur",
  "dashboard.downCount": "{{count}} hors service",
  "dashboard.downCountOne": "1 hors service",
  "dashboard.unmetered": "Sans quota",
  "dashboard.statusOk": "OK",
  "dashboard.statusError": "Erreur",
  "dashboard.rootCount": "{{count}} racines",
  "dashboard.rootCountOne": "1 racine",
  "dashboard.storageFree": "{{size}} libres",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop indique le disque principal du Mac pour ce dossier. L'espace libre réel peut être différent.",
  "dashboard.storageUnavailable": "Utilisation indisponible",
  "dashboard.storageUsage": "{{used}}/{{total}} Tio",
  "dashboard.storageLibrarySize": "{{size}} dans cette bibliothèque",
  "dashboard.storageRootSize": "{{size}} ici",
  "dashboard.storageRingHint":
    "Ce dossier occupe {{folder}} % du disque. Le disque est plein à {{disk}} %.",
  "dashboard.tagLow": "FAIBLE",
  "dashboard.tagCrit": "CRIT",
  "dashboard.queueCount": "{{count}} actifs",
  "dashboard.queueCountOne": "1 actif",
  "dashboard.columnType": "Type",
  "dashboard.requestedBy": "Demandé par {{names}}",
  "dashboard.panel.stats": "En un coup d'œil",
  "dashboard.panel.statsDescription":
    "Taille de la bibliothèque et récupérations et importations des dernières 24 heures.",
  "dashboard.panel.requestsDescription":
    "Demandes en attente d'approbation, les plus anciennes en premier.",
  "dashboard.panel.manualImportsDescription":
    "Téléchargements qui n'ont pas pu être importés automatiquement.",
  "dashboard.panel.recentlyImportedDescription":
    "Les derniers titres et épisodes ajoutés à la bibliothèque.",
  "dashboard.panel.indexersDescription":
    "État des indexeurs, recherches, récupérations et quota d'API.",
  "dashboard.panel.downloadClientsDescription":
    "État des clients de téléchargement et activité en direct.",
  "dashboard.panel.storageDescription":
    "Espace utilisé sur chaque dossier racine.",
  "dashboard.panel.activeQueueDescription":
    "Ce qui est en cours de téléchargement et le temps restant.",
  "dashboard.recycleBin": "Suppression en attente",
  "dashboard.panel.recycleBinDescription":
    "Fichiers de la corbeille dont la suppression définitive est prévue dans les 72 prochaines heures, y compris les éléments en retard.",
  "dashboard.recycleBinEmpty":
    "Aucun élément de la corbeille n'est à supprimer dans les 72 prochaines heures.",
  "dashboard.recycleBinWindow": "72 prochaines heures",
  "dashboard.recycleBinDueNow": "Échéance atteinte",
  "dashboard.recycleBinDueIn": "Dans {{hours}} h",
  "dashboard.lifecycleUpcoming": "Actions de cycle de vie à venir",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Actions que les règles de cycle de vie activées vont bientôt effectuer, les plus proches en premier. Ajoutez ce panneau plusieurs fois pour suivre des actions différentes.",
  "dashboard.lifecycleUpcomingEmpty":
    "Aucune règle de cycle de vie activée n'a d'action à venir.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "Aucune règle de cycle de vie activée n'a l'une de ces actions à venir.",
  "dashboard.lifecycleUpcomingOff":
    "Les règles de cycle de vie sont désactivées pour cette instance ; aucune action n'est donc à venir.",
  "dashboard.lifecycleUpcomingPaused": "Actions en pause",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Choisissez les actions que suit ce panneau et son nom.",
  "dashboard.lifecycleUpcomingName": "Nom du panneau",
  "dashboard.lifecycleUpcomingAllActions": "Toutes les actions",
  "dashboard.layout.edit": "Modifier le tableau de bord",
  "dashboard.layout.editing": "Modification du tableau de bord",
  "dashboard.layout.editHint":
    "Faites glisser les panneaux pour les déplacer et faites glisser un bord ou un coin pour les redimensionner.",
  "dashboard.layout.editHintStacked":
    "Faites glisser les panneaux pour les réorganiser.",
  "dashboard.layout.panels": "Panneaux",
  "dashboard.layout.reset": "Rétablir la disposition par défaut",
  "dashboard.layout.resetConfirmTitle": "Réinitialiser le tableau de bord ?",
  "dashboard.layout.resetConfirmDescription":
    "Chaque taille d'écran revient à la disposition par défaut. Votre disposition enregistrée est supprimée.",
  "dashboard.layout.unsavedTitle":
    "Modifications du tableau de bord non enregistrées",
  "dashboard.layout.unsavedDescription":
    "Vous avez réorganisé le tableau de bord sans enregistrer. Quitter et abandonner ces modifications ?",
  "dashboard.layout.trayTitle": "Panneaux du tableau de bord",
  "dashboard.layout.trayDescription":
    "Faites glisser un panneau sur le tableau de bord ou ajoutez-le à la fin.",
  "dashboard.layout.placed": "Sur le tableau de bord",
  "dashboard.layout.addPanel": "Ajouter {{name}}",
  "dashboard.layout.dragPanel": "Faire glisser {{name}} sur le tableau de bord",
  "dashboard.layout.movePanel": "Déplacer {{name}}",
  "dashboard.layout.removePanel": "Retirer {{name}}",
  "dashboard.layout.configurePanel": "Configurer {{name}}",
  "dashboard.layout.applyPanelSettings": "Appliquer",
  "dashboard.layout.empty":
    "Aucun panneau sur le tableau de bord. Ouvrez Panneaux pour en ajouter.",
  "dashboard.layout.saved": "Disposition du tableau de bord enregistrée.",
  "dashboard.layout.saveFailed":
    "La disposition du tableau de bord n'a pas pu être enregistrée.",
  "dashboard.layout.resetDone":
    "Tableau de bord rétabli à la disposition par défaut.",
  "dashboard.layout.resetFailed":
    "La disposition du tableau de bord n'a pas pu être réinitialisée.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "Cette disposition utilise un nombre de colonnes que le serveur n'accepte pas.",
  "dashboard.layout.refusal.tooManyPanels":
    "Cette disposition comporte plus de panneaux que le serveur n'en autorise.",
  "dashboard.layout.refusal.panelIdInvalid":
    "Cette disposition désigne un panneau que le serveur ne reconnaît pas.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "Cette disposition place deux fois le même panneau.",
  "dashboard.layout.refusal.outsideGrid":
    "Un panneau de cette disposition se trouve hors de la grille.",
  "dashboard.layout.refusal.sizeInvalid":
    "Un panneau de cette disposition n'a ni largeur ni hauteur.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "Un panneau de cette disposition a des paramètres que le serveur ne peut pas enregistrer.",
  "discovery.failedToLoad": "Impossible de charger la découverte",
  "discovery.featured": "À la une",
  "discovery.add": "Ajouter",
  "discovery.request": "Demander",
  "discovery.requested": "Demandé",
  "discovery.openFilters": "Ouvrir les filtres",
  "discovery.closeFilters": "Fermer les filtres",
  "discovery.filters": "Filtres",
  "discovery.contentType": "Type de contenu",
  "discovery.type.movies": "Films",
  "discovery.type.series": "Séries",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Genres",
  "discovery.selectGenres": "Sélectionner des genres…",
  "discovery.tags": "Étiquettes",
  "discovery.selectTags": "Sélectionner des étiquettes…",
  "discovery.emptyTitle": "Aucun élément de découverte pour l'instant",
  "discovery.emptyDescription":
    "Les flux de découverte apparaîtront ici dès que la synchronisation aura des données.",
  "discovery.clearAll": "Tout effacer",
  "discovery.releaseYear": "Année de sortie",
  "discovery.studio": "Studio",
  "discovery.section.newOnStreaming": "Nouveautés en streaming",
  "discovery.section.newOnPhysical": "Nouveautés en Blu-ray",
  "discovery.section.allTimeFavorites": "Favoris de tous les temps",
  "discovery.section.rightNow": "En ce moment",
  "discovery.section.fromYourTaste": "Selon vos goûts",
  "settings.profile": "Profil",
  "settings.general": "Général",
  "settings.backups": "Sauvegardes",
  "settings.enableFormLogin": "Activer la connexion",
  "settings.securityLoginSettings": "Paramètres de connexion",
  "settings.securityPasswordMinLength": "Longueur minimale du mot de passe",
  "settings.securitySessionDuration": "Connexion valable pendant",
  "settings.securitySessionDurationInvalid":
    "La durée de session doit être un nombre entier de 1 à 365 jours.",
  "settings.securityPasswordMinLengthInvalid":
    "La longueur minimale du mot de passe doit être d'au moins {{min}}.",
  "settings.openMediaServers": "Ouvrir Serveurs multimédias",
  "settings.securitySkipLocalIps": "Ignorer pour les IP locales",
  "settings.securitySkipLocalIpsHelp":
    "Lorsque cette option est activée, les appelants provenant de 10.0.0.0/8, 172.16.0.0/12 ou 192.168.0.0/16 peuvent accéder à Scryer sans se connecter.",
  "settings.securityMcpEnabled": "Autoriser le serveur MCP",
  "settings.securityMcpEnabledHelp":
    "Permet aux agents de programmation d'utiliser les compétences de Scryer via MCP sur /mcp avec une clé d'API. Lorsque cette option est désactivée, toutes les requêtes MCP sont refusées ; les clés d'API continuent de fonctionner avec l'API GraphQL.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED est défini et détermine si le serveur MCP répond. Le choix enregistré s'applique une fois la variable retirée.",
  "settings.securityLocalTrust": "Confiance du réseau local",
  "settings.securityLocalTrustHelp":
    "« Mode administrateur ouvert » et « Ignorer pour les IP locales » font confiance à une requête en fonction de l'adresse dont elle provient. Ces paramètres restreignent cette confiance.",
  "settings.securityLocalTrustProxyWarning":
    "Dangereux derrière un proxy inverse qui ne transmet pas les adresses des clients. Chaque requête arrive alors depuis l'adresse locale du proxy et contourne la connexion.",
  "settings.securityAuthlessProxyWarning":
    "Sans connexion, Scryer accepte tout appelant provenant d'une adresse locale. Derrière un proxy inverse qui ne transmet pas les adresses des clients, chaque visiteur arrive depuis l'adresse locale du proxy et obtient un accès complet.",
  "settings.securityRestrictLocalTrustToProxies":
    "Ne faire confiance aux adresses transmises que depuis les proxys de confiance",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "Lorsque cette option est activée, un proxy de confiance listé n'est considéré comme local que s'il transmet une adresse de client locale, et les en-têtes de transfert provenant de tout autre appelant ne sont pas pris en compte. Les appelants locaux qui se connectent directement restent considérés comme locaux. Nécessite au moins un proxy de confiance.",
  "settings.securityLocalTrustAllowedHosts": "Noms d'hôtes autorisés",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Les requêtes approuvées en fonction de leur adresse doivent indiquer une adresse IP, localhost, l'hôte de l'URL publique ou l'un de ces noms d'hôtes. Cela bloque le DNS rebinding. Un nom par ligne ; laissez vide pour désactiver la vérification.",
  "settings.securityMfaConfigStepUp":
    "Exiger une vérification MFA supplémentaire pour les modifications de configuration",
  "settings.securityMfaConfigStepUpHelp":
    "Lorsque cette option est activée, les modifications de la configuration système et des types nécessitent une vérification MFA récente.",
  "settings.securityMfaPasswordLogin":
    "Exiger la MFA pour la connexion par mot de passe",
  "settings.securityMfaPasswordLoginHelp":
    "Lorsque cette option est activée, la connexion avec un nom d'utilisateur et un mot de passe Scryer nécessite un code à usage unique. Les clés d'accès ne changent pas.",
  "settings.securityTotpJellyfinLogin":
    "Exiger la MFA pour la connexion Jellyfin",
  "settings.securityTotpJellyfinLoginHelp":
    "Lorsque cette option est activée, la connexion par transmission du mot de passe Jellyfin nécessite la clé d'accès Scryer ou le facteur d'authentificateur enregistré de l'utilisateur.",
  "settings.securitySavedPreference": "Préférence enregistrée",
  "settings.securityEffectiveMode": "Mode d'exécution effectif",
  "settings.securityOverrideTitle": "Remplacement par le déploiement actif",
  "settings.securityOverrideDescription":
    "La configuration de l'environnement remplace actuellement la préférence enregistrée. Modifiez la configuration du déploiement et redémarrez Scryer pour obtenir un autre mode d'exécution.",
  "settings.securityOverrideReason": "Source du remplacement : {{override}}",
  "settings.securityModeEnabled": "Connexion par formulaire activée",
  "settings.securityModeDisabled": "Mode administrateur ouvert",
  "settings.securityConfirmTitle": "Activer la connexion par formulaire ?",
  "settings.securityConfirmDescription":
    "Saisissez votre mot de passe avant que Scryer n'exige la connexion.",
  "settings.securityConfirmPassword": "Mot de passe",
  "settings.securityConfirmAction": "Activer",
  "settings.securitySetAdminPasswordTitle":
    "Définir le mot de passe administrateur",
  "settings.securitySetAdminPasswordDescription":
    "Votre compte n'a pas encore de mot de passe. Choisissez-en un maintenant et Scryer activera la connexion avec celui-ci.",
  "settings.securitySetAdminPasswordAction":
    "Définir le mot de passe et activer",
  "settings.securitySetAdminPasswordMinLength":
    "Au moins {{count}} caractères.",
  "settings.securityPasswordTooShort":
    "Le mot de passe doit comporter au moins {{count}} caractères.",
  "settings.securityDisableConfirmTitle":
    "Désactiver la connexion par formulaire ?",
  "settings.securityDisableConfirmDescription":
    "Scryer reviendra en mode administrateur ouvert après le rechargement.",
  "settings.securityDisableConfirmAction": "Désactiver",
  "settings.securityCredentialsInvalid": "Mot de passe non valide.",
  "settings.securityCredentialsInsufficient":
    "Ce compte ne peut pas gérer les paramètres.",
  "settings.mfaStepUpTitle":
    "Vérifiez votre identité pour ouvrir les paramètres",
  "settings.securityAccessControl": "Contrôle d'accès",
  "profile.apiKeyMfaTitle": "Vérifiez votre identité pour créer une clé d'API",
  "profile.apiKeyMfaDescription":
    "Saisissez un code d'authentificateur ou de récupération pour continuer la création de votre clé d'API.",
  "profile.apiKeyMfaCode": "Code d'authentificateur ou de récupération",
  "settings.mfaStepUpDescription":
    "Saisissez un code d'authentificateur avant de consulter ou de modifier les paramètres de configuration.",
  "settings.mfaStepUpSubmit": "Continuer",
  "settings.mfaStepUpVerifying": "Vérification…",
  "settings.mfaStepUpVerified": "Accès aux paramètres vérifié.",
  "settings.mfaStepUpFailed": "Impossible de vérifier ce code. Réessayez.",
  "settings.mfaStepUpRequiredAgain":
    "La vérification des paramètres a expiré. Saisissez un nouveau code d'authentificateur pour continuer.",
  "settings.mfaStepUpPolicyLoadFailed":
    "L'état de la vérification des paramètres n'a pas pu être chargé",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Réessayez avant de consulter ou de modifier les paramètres de configuration.",
  "settings.mfaStepUpPolicyRetry": "Réessayer",
  "settings.securityEnabledSuccess": "Connexion par formulaire activée.",
  "settings.securityDisabledSuccess":
    "Connexion par formulaire désactivée. Rechargement en mode administrateur ouvert…",
  "settings.securityPreferenceSaved": "Préférence de sécurité enregistrée.",
  "settings.securityLoadFailed":
    "Échec du chargement des paramètres de sécurité.",
  "settings.securitySaveFailed":
    "Échec de l'enregistrement des paramètres de sécurité.",
  "settings.externalAuthLoginEnabled": "Connexion activée",
  "settings.mediaServerLoginRequiresFormLogin":
    "Activez la connexion par formulaire avant d'activer la connexion via le serveur multimédia.",
  "settings.openSecuritySettings": "Ouvrir les paramètres de sécurité",
  "settings.externalAuthLinkingEnabled": "Liaison activée",
  "settings.externalAccountInvites": "Invitations de comptes externes",
  "settings.externalAccountInviteRequired":
    "Choisissez un utilisateur et un compte de serveur multimédia.",
  "settings.externalAccountInviteCreated":
    "Invitation de compte externe créée.",
  "settings.externalAccountInviteFailed":
    "Impossible de créer l'invitation de compte externe.",
  "settings.mediaServerUser": "Utilisateur du serveur multimédia",
  "settings.mediaServerUserSearchPlaceholder":
    "Rechercher des utilisateurs du serveur multimédia",
  "settings.mediaServerUserSearchFailed":
    "La recherche d'utilisateurs du serveur multimédia a échoué.",
  "settings.mediaServerUserPickerEmpty":
    "Aucun utilisateur de serveur multimédia trouvé.",
  "settings.mediaServerUserPickerServerEmpty":
    "Aucun utilisateur trouvé sur ce serveur.",
  "settings.previousExternalAccountInvites": "Invitations précédentes",
  "settings.noExternalAccountInvites":
    "Aucune invitation de compte externe pour l'instant.",
  "settings.externalAccountInviteStatusDisabled": "Désactivée",
  "settings.externalAccountInviteStatusLoggedIn": "Connecté",
  "settings.externalAccountInviteStatusPending": "En attente",
  "settings.externalAccountInviteStatusActive": "Actif",
  "settings.externalAccountInviteProviderUser": "Utilisateur du fournisseur",
  "settings.externalAccountInviteCreatedAt": "Créée",
  "settings.externalAccountInviteLastLogin": "Dernière connexion",
  "settings.provider": "Fournisseur",
  "settings.createInvite": "Créer une invitation",
  "settings.users": "Utilisateurs",
  "settings.indexers": "Indexeurs",
  "settings.indexerSearch": "Recherche d'indexeurs",
  "settings.indexerClients": "Gestion des clients",
  "indexerClients.endpoints": "Points de terminaison",
  "indexerClients.existing": "Clients d'indexeur",
  "indexerClients.none": "Aucun client d'indexeur pour l'instant.",
  "indexerClients.key": "Clé",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "Renouveler la clé de {{name}} ?",
  "indexerClients.revokeConfirmTitle": "Révoquer la clé de {{name}} ?",
  "indexerClients.mfaTitle":
    "Vérifiez votre identité pour modifier les clients d'indexeur",
  "indexerClients.mfaDescription":
    "Saisissez un code d'authentificateur ou de récupération pour continuer à modifier les clients d'indexeur.",
  "indexerClients.secretOnce":
    "Enregistrez cette clé maintenant. Elle ne sera plus affichée.",
  "indexerClients.apiKey": "Clé d'API",
  "indexerClients.keyActive": "Clé active",
  "indexerClients.keyRevoked": "Clé révoquée",
  "indexerClients.lastUsed": "Dernière utilisation",
  "indexerClients.never": "Jamais",
  "indexerClients.outcome.caps": "Réponse de capacités préparée",
  "indexerClients.outcome.search": "Réponse de recherche préparée",
  "indexerClients.outcome.partial": "Réponse de recherche partielle préparée",
  "indexerClients.outcome.artifact": "Téléchargement récupéré",
  "indexerClients.outcome.refused": "Requête refusée",
  "indexerClients.outcome.unavailable": "Requête temporairement indisponible",
  "indexerClients.outcome.failed": "Échec de la requête",
  "indexerClients.outcome.unknown": "Résultat indisponible",
  "indexerClients.edit": "Modifier le client",
  "indexerClients.rotate": "Renouveler la clé",
  "indexerClients.revoke": "Révoquer la clé",
  "indexerClients.create": "Créer un client",
  "indexerClients.name": "Nom du client",
  "indexerClients.protocols": "Protocoles autorisés",
  "indexerClients.grants": "Indexeurs accordés",
  "indexerClients.allCategories":
    "Autoriser toutes les catégories sur cet indexeur",
  "indexerClients.grantAll": "Accorder tous les indexeurs",
  "indexerClients.grantIndexer": "Indexeur",
  "indexerClients.granted": "Accordé",
  "indexerClients.grantAllCategories": "Toutes les catégories",
  "indexerClients.enableRequiresKey":
    "Renouvelez la clé avant d'activer ce client.",
  "indexerClients.error.enableRequiresKey":
    "La clé de ce client a été révoquée. Renouvelez la clé avant de l'activer.",
  "indexerClients.categories": "Catégories autorisées",
  "indexerClients.noCategories":
    "Aucune catégorie sélectionnée : cet indexeur ne renverra aucun résultat au client.",
  "indexerClients.save": "Enregistrer le client",
  "indexerClients.keyChangeWarning":
    "La clé actuelle et ses liens de récupération cesseront de fonctionner immédiatement. Mettez à jour l'outil avec une nouvelle clé pour rétablir l'accès.",
  "indexerClients.error.session":
    "Connectez-vous avec votre compte pour gérer les clients d'indexeur. Ignorer la connexion pour les IP locales ne couvre pas les clés client.",
  "indexerClients.error.permissions":
    "Toutes les autorisations de l'application sont requises pour gérer les clients d'indexeur.",
  "indexerClients.error.key":
    "La clé client n'est pas valide, a été révoquée ou est désactivée.",
  "indexerClients.error.unavailable":
    "La gestion des clients d'indexeur n'est pas disponible.",
  "indexerClients.error.missing":
    "Ce client n'existe plus. Actualisez la liste des clients.",
  "indexerClients.error.changed":
    "Ce client a changé. Actualisez la liste des clients et rouvrez-le avant d'enregistrer.",
  "indexerClients.error.name":
    "Saisissez un nom de client de 1 à 120 octets, sans caractères de contrôle.",
  "indexerClients.error.grant":
    "Sélectionnez des indexeurs existants, une seule fois chacun, avec des restrictions de catégories valides.",
  "indexerClients.error.revision":
    "La capacité de révisions de ce client est épuisée.",
  "settings.pluginBeta": "Bêta",
  "settings.pluginDeprecated": "Obsolète",
  "settings.pluginBlocked": "Bloqué",
  "settings.pluginBlockedNotRunning": "Non exécuté",
  "settings.pluginSource": "Source",
  "settings.pluginDocs": "Documentation",
  "settings.pluginInstallManually": "Installer manuellement",
  "settings.pluginManualUploadTitle": "Envoi d'un fichier local",
  "settings.pluginManualUploadHelp":
    "Envoyez une version locale d'un plugin pour itérer rapidement. Scryer accepte les fichiers .wasm bruts et les paquets .wasm.zst.",
  "settings.pluginManualUploadSelect": "Choisir un fichier de plugin",
  "settings.pluginManualUploadInstall": "Examiner et installer le fichier",
  "settings.pluginManualUploadNoFile": "Aucun fichier de plugin sélectionné.",
  "settings.pluginManualUploadFormats": "Formats acceptés : .wasm et .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Un plugin envoyé manuellement doit être un fichier .wasm ou .wasm.zst.",
  "settings.pluginManualUploadConfirmTitle":
    "Installer le fichier de plugin local ?",
  "settings.pluginManualUploadConfirmDescription":
    "Vous êtes sur le point d'exécuter dans Scryer du code de plugin local non vérifié. N'installez que des fichiers que vous avez compilés vous-même ou auxquels vous faites explicitement confiance.",
  "settings.pluginManualUploadConfirmCheckbox":
    "Je comprends que ce plugin exécutera du code personnalisé avec les permissions déclarées dans son manifeste.",
  "settings.pluginManualUploadConfirmAction": "Installer le plugin local",
  "settings.pluginManualRepoTitle": "Installation depuis un dépôt GitHub",
  "settings.pluginManualRepoHelp":
    "Installez un plugin non vérifié directement depuis un dépôt GitHub de plugins qui publie le format de catalogue de plugins Scryer.",
  "settings.pluginManualRepoUrl": "Dépôt GitHub du plugin",
  "settings.pluginInspectManual": "Inspecter le dépôt",
  "settings.proxies": "Proxys",
  "settings.proxyUsername": "Nom d'utilisateur",
  "settings.proxyPassword": "Mot de passe",
  "settings.proxyCredentialsStored": "Identifiants enregistrés",
  "settings.proxyCredentialUnchanged": "Inchangé",
  "settings.proxyClearCredentials": "Effacer les identifiants enregistrés",
  "settings.proxyCredentialsHelp":
    "Les identifiants sont stockés chiffrés et ne sont plus jamais affichés. Laissez les deux champs vides si le proxy n'en a pas besoin.",
  "settings.proxyCredentialsStoredHelp":
    "Des identifiants sont enregistrés pour ce proxy. Laissez les champs vides pour les conserver ou saisissez de nouvelles valeurs pour les remplacer.",
  "settings.proxyRemoteDns": "Résoudre le DNS sur le proxy",
  "settings.proxyRemoteDnsHelp":
    "Résoudre le DNS sur le proxy correspond au comportement socks5h : c'est le proxy qui résout les noms d'hôte de destination, pas cette machine.",
  "settings.proxiesHelp":
    "Les proxys transportent le trafic des indexeurs et des clients de téléchargement auxquels ils sont affectés. Un solveur répond aux défis du navigateur, un proxy standard est un saut HTTP ou SOCKS, et un tunnel établit son propre transport.",
  "settings.proxyFamilySolver": "Solveur",
  "settings.proxyFamilyStandard": "Standard",
  "settings.proxyFamilyTunnel": "Tunnel",
  "settings.proxyFamilyOther": "Autres",
  "settings.proxyHealth": "État",
  "settings.proxyLastError": "Dernière erreur",
  "settings.proxyHealthHealthy": "Sain",
  "settings.proxyHealthUnhealthy": "En échec",
  "settings.proxyEmpty": "Aucun proxy configuré.",
  "settings.proxyTest": "Tester",
  "settings.proxyTestTitle": "Tester {{name}}",
  "settings.proxyTestUrl": "URL de test",
  "settings.proxyTestDescription":
    "Récupère cette URL via le proxy enregistré et affiche l'IP publique indiquée par le point de terminaison.",
  "settings.proxyTestSolverDescription":
    "Demande au solveur de récupérer cette URL et affiche son IP sortante. Cela vérifie la récupération, mais pas la résolution des défis ni l'itinéraire utilisé par le reste du trafic de Scryer.",
  "settings.proxyTestRunning": "Test de la connexion sortante…",
  "settings.proxyTestExitIp": "IP de sortie du proxy",
  "settings.proxyTestSolverIp": "IP de sortie du solveur",
  "settings.proxyTestNoIp": "La réponse ne contenait aucune IP reconnaissable.",
  "settings.proxyTimeout": "Délai d'attente",
  "settings.proxyCreateNew": "Connecter un proxy",
  "settings.proxyCreate": "Créer le proxy",
  "settings.proxyUpdate": "Mettre à jour le proxy",
  "settings.proxyDeleteConfirmDescription": "Supprimer le proxy {{name}} ?",
  "settings.proxyValidation": "Le nom et l'URL de base sont obligatoires.",
  "settings.proxyEndpoint": "Point de connexion",
  "settings.proxyEndpointHelp":
    "ssh://hôte:port. Le port 22 est utilisé si vous l'omettez.",
  "settings.proxyAssignment": "Proxy",
  "settings.proxyDirect": "Direct (sans proxy)",
  "settings.proxyMissing": "Proxy introuvable",
  "settings.proxyMissingHelp": "Le proxy affecté est introuvable.",
  "settings.proxyDisabledHelp": "Le proxy affecté est désactivé.",
  "settings.proxyDisabledSuffix": "(désactivé)",
  "settings.proxyClearPassword": "Effacer le mot de passe enregistré",
  "settings.proxyTunnelAuthHelp":
    "SSH nécessite un nom d’utilisateur et une clé privée Ed25519 ou ML-DSA. L’authentification par mot de passe n’est pas prise en charge.",
  "settings.proxyPrivateKey": "Clé privée",
  "settings.proxyPrivateKeyHelp":
    "les clés privées Ed25519 et ML-DSA (ssh-mldsa44-ed25519) sont prises en charge ; générez-en une avec `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 ou plus récent) ou `ssh-keygen -t ed25519` et collez ici la clé privée OpenSSH",
  "settings.proxyPrivateKeyStored": "Clé privée définie",
  "settings.proxyPrivateKeyUnchanged":
    "Une clé privée est enregistrée. Collez-en une nouvelle pour la remplacer.",
  "settings.proxyClearPrivateKey": "Effacer la clé privée enregistrée",
  "settings.proxyPrivateKeyPassphrase": "Phrase secrète de la clé",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Nécessaire uniquement si la clé privée est protégée par une phrase secrète.",
  "settings.proxyHostKey": "Clé d'hôte",
  "settings.proxyHostKeyPinnedAt": "Épinglée le {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Pas encore épinglée. La première connexion réussie épingle la clé d'hôte du serveur.",
  "settings.proxyHostKeyReset": "Réinitialiser la clé d'hôte",
  "settings.proxyHostKeyResetDescription":
    "Oublier la clé d'hôte épinglée. La prochaine connexion fera confiance à celle que le serveur propose et l'épinglera : ne le faites que si vous savez que la clé du serveur a réellement changé.",
  "settings.proxyValidationTunnelUsername":
    "Un tunnel nécessite un nom d'utilisateur.",
  "settings.proxyValidationTunnelAuth":
    "Un tunnel SSH nécessite une clé privée Ed25519 ou ML-DSA.",
  "settings.downloadClientProxyHelp":
    "N'importe quel type de proxy peut être affecté. Un solveur de défis n'a aucun effet sur un client natif, dont les requêtes ne sont pas émises par un plugin.",
  "status.proxyCreated": "Proxy créé.",
  "status.proxyUpdated": "Proxy mis à jour.",
  "status.proxyDeleted": "Proxy {{name}} supprimé.",
  "status.proxyTestPassed": "Test du proxy réussi.",
  "status.proxyTestFailed": "Échec du test du proxy.",
  "status.editingProxy": "Modification du proxy {{name}}.",
  "status.proxyHostKeyReset":
    "Clé d'hôte réinitialisée pour {{name}}. La prochaine connexion l'épinglera de nouveau.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://hôte:port. Le port 51820 est utilisé si vous l'omettez.",
  "settings.proxyPrivateKeyHelpWireguard":
    "Les clés WireGuard font 32 octets en base64, exactement comme `wg genkey` les affiche (44 caractères se terminant par `=`)",
  "settings.proxyPeerPublicKey": "Clé publique du pair",
  "settings.proxyPeerPublicKeyHelp":
    "La ligne `PublicKey` de la section `[Peer]` du serveur. Une clé publique est publique : elle est donc affichée en entier.",
  "settings.proxyPresharedKey": "Clé prépartagée",
  "settings.proxyPresharedKeyHelp":
    "Facultatif. La ligne `PresharedKey`, si le serveur en utilise une.",
  "settings.proxyPresharedKeyStored": "Clé prépartagée définie",
  "settings.proxyPresharedKeyUnchanged":
    "Une clé prépartagée est enregistrée. Collez-en une nouvelle pour la remplacer.",
  "settings.proxyClearPresharedKey": "Effacer la clé prépartagée enregistrée",
  "settings.proxyTunnelAddresses": "Adresses",
  "settings.proxyTunnelAddressesHelp":
    "La ligne `Address` de la section `[Interface]`, par exemple 10.6.0.2/32. Une par ligne, ou séparées par des virgules.",
  "settings.proxyTunnelDnsServers": "Serveurs DNS",
  "settings.proxyTunnelDnsServersHelp":
    "Résolveurs facultatifs joignables par le tunnel, un par ligne ou séparés par des virgules. Sans eux, les destinations doivent être adressées par IP.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Facultatif, entre {{min}} et {{max}}. Laissez vide pour la valeur par défaut de {{default}}.",
  "settings.proxyTunnelKeepalive": "Maintien de connexion",
  "settings.proxyTunnelKeepaliveHelp":
    "Facultatif, en secondes. Laissez vide pour la valeur par défaut de {{default}}, ou mettez 0 pour désactiver le keepalive.",
  "settings.proxyTunnelPublicKey": "Clé publique de ce tunnel",
  "settings.proxyTunnelPublicKeyHelp":
    "Collez ceci dans la section `[Peer]` du serveur comme ligne `PublicKey`.",
  "settings.proxyTunnelPublicKeyPending":
    "Enregistrée une fois la clé privée stockée.",
  "settings.proxyTunnelPublicKeyCopy": "Copier",
  "settings.proxyImportConfig": "Importer une configuration WireGuard",
  "settings.proxyImportConfigHelp":
    "Collez la configuration complète fournie par votre fournisseur VPN, ou choisissez le fichier .conf : les champs ci-dessous seront remplis à partir de celle-ci. Chaque champ accepte aussi une seule ligne collée.",
  "settings.proxyImportConfigApply": "Remplir le formulaire",
  "settings.proxyImportConfigFile": "Choisir un fichier",
  "status.proxyImportConfigFilled":
    "Formulaire rempli à partir de la configuration WireGuard.",
  "status.proxyImportConfigUnreadable":
    "Cela ne ressemble pas à une configuration WireGuard.",
  "status.proxyImportConfigFirstPeer":
    "Elle contient {{count}} pairs ; seul le premier a été importé.",
  "status.proxyImportConfigIgnored":
    "{{keys}} ignoré, car un proxy tunnel ne l'utilise pas.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard nécessite une clé privée.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard nécessite la clé publique du pair.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard nécessite au moins une adresse d'interface, par exemple 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} ne ressemble pas à une clé WireGuard : elles font 32 octets en base64, exactement comme `wg genkey` les affiche (44 caractères se terminant par `=`).",
  "settings.proxyValidationWireguardMtu":
    "La MTU du tunnel doit être comprise entre {{min}} et {{max}}.",
  "settings.proxyValidationWireguardKeepalive":
    "Le keepalive est un nombre entier de secondes ; 0 le désactive.",
  "status.proxyTunnelPublicKeyCopied": "Clé publique copiée.",
  "settings.qualityProfiles": "Profils de qualité",
  "settings.downloadClients": "Clients de téléchargement",
  "settings.mediaServers": "Serveurs multimédias",
  "settings.downloadClientRouting": "Routage des clients de téléchargement",
  "settings.moviesSettings": "Paramètres des films",
  "settings.seriesSettings": "Paramètres des séries",
  "settings.animeSettings": "Paramètres des anime",
  "facetSettings.general": "Général",
  "facetSettings.quality": "Qualité",
  "facetSettings.renaming": "Renommage",
  "facetSettings.routing": "Routage",
  "facetSettings.scoringPersona": "Persona de scoring",
  "facetSettings.scoringPersonaOverrideLabel":
    "Remplacement de la persona de scoring",
  "facetSettings.scoringPersonaUseDefault": "Utiliser le profil par défaut",
  "facetSettings.scoringBehavior": "Comportement de scoring",
  "facetSettings.scoringBehaviorHint":
    "Mode de notation des versions lors de la recherche. Déterminé par la persona. Modifiez le profil de qualité pour un contrôle précis.",
  "persona.trait.balanced.source":
    "Source : préférences standard (BluRay > WEB-DL > WEB-Rip)",
  "persona.trait.balanced.audio": "Audio : pondération de codec équilibrée",
  "persona.trait.balanced.x265": "x265 : pénalisé sous 4K",
  "persona.trait.balanced.size":
    "Taille de fichier : les fichiers surdimensionnés sont pénalisés",
  "persona.trait.balanced.remux": "Remux : non prioritaire par défaut",
  "persona.trait.balanced.hdr": "HDR : Dolby Vision et HDR10 récompensés",
  "persona.trait.audiophile.source": "Source : BluRay fortement préféré",
  "persona.trait.audiophile.audio":
    "Audio : codecs sans perte fortement pondérés (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265 : fortement pénalisé sous 4K",
  "persona.trait.audiophile.size":
    "Taille de fichier : fichiers volumineux préférés",
  "persona.trait.audiophile.remux": "Remux : très fort bonus",
  "persona.trait.audiophile.hdr": "HDR : Dolby Vision fortement récompensé",
  "persona.trait.efficient.source": "Source : WEB-DL et WEB-Rip préférés",
  "persona.trait.efficient.audio":
    "Audio : codecs avec perte acceptables (DDP préféré)",
  "persona.trait.efficient.x265": "x265 : récompensé à toutes les résolutions",
  "persona.trait.efficient.size":
    "Taille de fichier : encodes compacts préférés, fichiers surdimensionnés fortement pénalisés",
  "persona.trait.efficient.remux": "Remux : non prioritaire",
  "persona.trait.efficient.hdr": "HDR : standard",
  "persona.trait.compatible.source": "Source : WEB-DL préféré",
  "persona.trait.compatible.audio":
    "Audio : DDP et AAC prioritaires pour une large compatibilité",
  "persona.trait.compatible.x265": "x265 : H.264 préféré au H.265",
  "persona.trait.compatible.size":
    "Taille de fichier : les fichiers surdimensionnés sont pénalisés",
  "persona.trait.compatible.remux": "Remux : non prioritaire",
  "persona.trait.compatible.hdr":
    "HDR : Dolby Vision pénalisé (risque de compatibilité)",
  "settings.moviesLibrarySettings": "Paramètres des médias films",
  "settings.seriesLibrarySettings": "Paramètres des médias séries",
  "libraryFilter.all": "Toutes les bibliothèques",
  "libraryFilter.selectedCount": "{{count}} bibliothèques",
  "settings.librariesLabel": "Bibliothèques",
  "settings.libraryNameLabel": "Nom de la bibliothèque",
  "settings.libraryNamePlaceholder": "Enfants",
  "settings.libraryNewButton": "Nouvelle bibliothèque",
  "settings.librarySaveAndScanButton": "Enregistrer et analyser",
  "settings.librarySaveOnlyButton": "Enregistrer uniquement",
  "settings.libraryDeleteButton": "Supprimer la bibliothèque",
  "settings.libraryDeleteConfirm":
    "Supprimer {{name}} ? Les fichiers multimédias sur le disque ne seront pas supprimés.",
  "settings.libraryRemoveRootsTitle": "Retirer des dossiers racines",
  "settings.libraryRemoveRootsConfirm":
    "Retirer {{paths}} retire aussi du catalogue tous les titres qui s'y trouvent. Les fichiers multimédias sur le disque ne seront pas supprimés.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} titres)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} titre)",
  "settings.libraryRootsRemovedTitles":
    "Bibliothèque enregistrée. Titres retirés du catalogue : {{count}}.",
  "settings.libraryEmpty": "Aucune bibliothèque disponible.",
  "settings.libraryCreated": "Bibliothèque créée.",
  "settings.librarySaved": "Bibliothèque enregistrée.",
  "settings.libraryDeleted": "Bibliothèque supprimée.",
  "settings.librarySaveFailed": "Impossible d'enregistrer la bibliothèque.",
  "settings.libraryDeleteFailed": "Impossible de supprimer la bibliothèque.",
  "settings.libraryDeleteQueued":
    "Suppression de la bibliothèque. Elle reste listée jusqu'à ce que ses titres soient retirés.",
  "settings.libraryDeleteProgressClearing":
    "Effacement des enregistrements de titres : {{processed}} sur {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Retrait des titres : {{processed}} sur {{total}}",
  "settings.librarySettingsLoadFailed":
    "Impossible de charger les paramètres de la bibliothèque.",
  "settings.libraryRequiredAudioLabel": "Audio requis",
  "settings.libraryEffectiveAudio": "Effectif : {{value}}",
  "settings.libraryEffectiveValue": "Effectif : {{value}}",
  "settings.searchLanguages": "Langues de recherche des releases",
  "settings.searchLanguagesHelp":
    "Noms de release à rechercher également, dans l'ordre. Les recherches automatiques s'y rabattent ; les recherches interactives les essaient tous.",
  "settings.searchAliases": "Noms de release personnalisés",
  "settings.searchAliasesHelp": "Séparez les noms par des points-virgules",
  "settings.libraryMetadataLanguageLabel": "Langue des métadonnées",
  "settings.libraryEffectiveMetadataLanguage": "Effectif : {{value}}",
  "settings.librarySeasonFoldersLabel": "Dossiers de saison",
  "settings.libraryEffectiveSeasonFolders": "Effectif : {{value}}",
  "settings.libraryInheritGlobal": "Hériter de la valeur globale par défaut",
  "settings.useSeasonFoldersLabel": "Utiliser des dossiers de saison",
  "settings.useSeasonFoldersHelp":
    "Placer les fichiers d'épisodes dans leur dossier de saison ou de spéciaux.",
  "settings.libraryQualityProfileLabel": "Profil de qualité",
  "settings.libraryRequestQualityProfilesLabel": "Profils pour les demandes",
  "settings.libraryRequestQualityProfilesHelp":
    "Laissez vide pour que les demandes utilisent le profil de qualité de la bibliothèque.",
  "settings.libraryInheritFacet":
    "Hériter de la valeur par défaut du catalogue",
  "settings.libraryCustomRouting": "Routage personnalisé de la bibliothèque",
  "settings.libraryEffectiveProfile": "Effectif : {{value}}",
  "settings.libraryScoringPersonaLabel": "Persona de scoring",
  "settings.libraryEffectivePersona": "Effective : {{value}}",
  "settings.rootFoldersLabel": "Dossiers racine",
  "settings.rootFoldersEmpty":
    "Aucun dossier racine configuré. Ajoutez au moins un chemin.",
  "settings.rootFoldersHelp":
    "Les dossiers racine sont les répertoires principaux où les médias sont stockés. Le dossier étoilé est celui par défaut pour les nouveaux titres.",
  "settings.rootFolderAdd": "Ajouter un dossier racine",
  "settings.rootFolderEdit": "Modifier le dossier racine",
  "settings.rootFolderConflict":
    "Ce dossier racine est déjà utilisé par {{libraries}}.",
  "settings.rootFolderSetDefault": "Définir par défaut",
  "settings.rootFolderInvalid": "Non valide",
  "settings.rootFolderInvalidTooltip":
    "Scryer n'a pas pu parcourir ce dossier racine depuis l'hôte.",
  "settings.rootFolderValidationUnavailable":
    "La validation des dossiers racines est temporairement indisponible. Les chemins enregistrés n'ont pas été marqués comme non valides.",
  "settings.unsavedLibraryChangesTitle":
    "Modifications de bibliothèque non enregistrées",
  "settings.unsavedLibraryChangesConfirm":
    "Abandonner vos modifications de bibliothèque non enregistrées et quitter cette page ?",
  "settings.libraryScanTitle": "Analyse de la bibliothèque",
  "settings.libraryScanButton": "Analyser la bibliothèque",
  "settings.libraryScanRunning": "Analyse de la bibliothèque en cours…",
  "settings.libraryScanSummary":
    "{{imported}} importé(s), {{skipped}} ignoré(s), {{unmatched}} non apparié(s).",
  "settings.libraryScanFailed": "L'analyse de la bibliothèque a échoué.",
  "settings.libraryScanCancel": "Annuler",
  "settings.libraryScanRunInBackground": "Exécuter en arrière-plan",
  "settings.libraryScanCancelFailed":
    "Échec de l'annulation de l'analyse de la bibliothèque.",
  "settings.libraryScanCanceledSummary":
    "Analyse de la bibliothèque annulée. {{imported}} importé, {{skipped}} ignoré, {{unmatched}} sans correspondance.",
  "settings.libraryScanToastTitle": "Analyse de la bibliothèque {{facet}}",
  "settings.libraryScanDiscovering": "Découverte des titres…",
  "settings.libraryScanProgressPending": "En attente de découverte…",
  "settings.libraryScanProgressCalculatingTotal": "Calcul du total…",
  "settings.libraryScanProgressScannedCount": "{{count}} analysés",
  "settings.libraryScanTitleMatch": "Correspondance des titres",
  "settings.libraryScanFilesScanned": "Analyse des médias",
  "settings.libraryScanNoTitleMatchNeeded":
    "Aucune correspondance de titre requise",
  "settings.libraryScanNoFilesToScan": "Aucune analyse des médias requise",
  "settings.libraryScanAlreadyRunning":
    "L'analyse de la bibliothèque {{facet}} est déjà en cours.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "{{count}} titres trouvés · analyse des médias…",
  "settings.libraryScanDoneSubtitle": "Analyse terminée · {{count}} titres",
  "settings.libraryScanIssuesSubtitle":
    "Terminée avec des problèmes · {{count}} titres",
  "settings.libraryScanFailedSubtitle": "Échec de l'analyse",
  "settings.libraryScanCanceledSubtitle": "Analyse annulée",
  "settings.libraryScanBadgeDone": "Terminé",
  "settings.libraryScanBadgeReview": "À vérifier",
  "settings.libraryScanBadgeFailed": "Échec",
  "settings.libraryScanBadgeCanceled": "Annulé",
  "settings.libraryScanViewTitles": "Voir {{count}} titres",
  "settings.libraryScanReviewUnmatched": "Vérifier {{count}} non associés",
  "jobs.title": "Emplois",
  "jobs.schedule": "Planification",
  "jobs.never": "Jamais",
  "jobs.runSummaryCompleted": "Complété",
  "jobs.runSummaryRunning": "En cours",
  "jobs.recentRuns": "Exécutions récentes",
  "jobs.loadingRecentRuns": "Chargement des exécutions récentes…",
  "jobs.noRunsYet": "Aucune exécution n’a encore été enregistrée.",
  "jobs.healthCheckIssues": "Problèmes de vérification d’état",
  "jobs.fullHashBackfillFailures": "Fichiers impossibles à hacher",
  "jobs.fullHashBackfillFailuresMore": "…et {{count}} autres non listés",
  "jobs.nextRunPrefix": "Prochaine exécution : {{value}}",
  "jobs.nothingToDo": "Rien à faire, vérifié {{value}}",
  "jobs.startedAt": "Démarré {{value}}",
  "jobs.completedAt": "Complété {{value}}",
  "jobs.failedToTrigger": "Impossible de lancer la tâche",
  "jobs.column.name": "Nom",
  "jobs.column.schedule": "Planification",
  "jobs.column.nextRun": "Prochaine exécution",
  "jobs.column.lastRun": "Dernière exécution",
  "jobs.column.status": "État",
  "jobs.action.run": "Exécuter",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "Cette planification n'est plus valide ; le script ne s'exécutera donc pas selon elle. Modifiez le script pour choisir une nouvelle planification.",
  "jobs.scheduleReason.unknown":
    "Cette planification ne peut pas être évaluée ; le script ne s'exécutera donc pas selon elle.",
  "jobs.action.runNow": "Exécuter maintenant",
  "jobs.cancelSearchRequested":
    "Annulation demandée. L'étape de recherche en cours se terminera avant l'arrêt des suivantes.",
  "jobs.cancelSearchNotRunning": "Cette recherche n'est plus en cours.",
  "jobs.cancelSearchFailed": "Impossible d'annuler la recherche.",
  "jobs.action.runArtworkNow": "Exécuter maintenant (ignorer la planification)",
  "jobs.status.idle": "Inactif",
  "jobs.status.queued": "En file d’attente",
  "jobs.status.discovering": "Découverte",
  "jobs.status.running": "En cours",
  "jobs.status.completed": "Complété",
  "jobs.status.warning": "Avertissement",
  "jobs.status.failed": "Échoué",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} espace(s) de travail de téléchargement contiennent {{bytes}} octets d'archives extraites",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} téléchargement(s) n'ont pas pu être extraits à chaque tentative ; relancez leur importation pour réessayer",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "{{unmarked}} élément(s) des dossiers .scry-ex des racines de bibliothèque n'ont pas été créés par Scryer et sont laissés en place",
  "jobs.triggerSource.manual": "Manuel",
  "jobs.triggerSource.scheduledStartup": "Démarrage planifié",
  "jobs.triggerSource.scheduledInterval": "Intervalle planifié",
  "jobs.triggerSource.scheduledDaily": "Planifié quotidiennement",
  "jobs.triggerSource.systemInternal": "Interne au système",
  "jobs.builtin.title": "Planification des tâches",
  "jobs.custom.title": "Vos tâches",
  "jobs.custom.description":
    "Scripts que vous exécutez selon une planification ou à la demande.",
  "jobs.custom.add": "Ajouter une tâche",
  "jobs.custom.addTitle": "Ajouter une tâche",
  "jobs.custom.editTitle": "Modifier la tâche",
  "jobs.custom.editorDescription":
    "Écrivez un script ou indiquez-en un sur le disque, puis choisissez quand il s'exécute.",
  "jobs.custom.empty":
    "Aucune tâche pour l'instant. Ajoutez un script pour l'exécuter selon une planification.",
  "jobs.custom.edit": "Modifier la tâche",
  "jobs.custom.enable": "Activer la tâche",
  "jobs.custom.disable": "Désactiver la tâche",
  "jobs.custom.disabled": "Désactivée",
  "jobs.custom.delete": "Supprimer la tâche",
  "jobs.custom.capturedOutput": "Sortie capturée",
  "jobs.custom.noOutput":
    "Aucune exécution avec sortie capturée pour l'instant.",
  "jobs.custom.started": "Démarrée",
  "jobs.custom.duration": "Durée",
  "jobs.custom.exitCode": "Code de sortie",
  "deletePreview.counting": "Compter les fichiers à supprimer...",
  "deletePreview.error": "Impossible de préparer l'aperçu de suppression.",
  "deletePreview.folderUnknown":
    "Scryer ne peut pas déterminer quel dossier contient les fichiers de ce titre ; il ne supprimera donc rien du disque.",
  "deletePreview.removeFromCatalogOnly": "Retirer du catalogue uniquement",
  "deletePreview.files": "Fichiers",
  "deletePreview.media": "Médias",
  "deletePreview.subtitles": "Sous-titres",
  "deletePreview.images": "Images",
  "deletePreview.other": "Autre",
  "deletePreview.folders": "Dossiers",
  "deletePreview.samplePaths": "Exemples de chemins",
  "deletePreview.confirmPrompt":
    "Tapez DELETE pour confirmer cette suppression.",
  "deletePreview.linkedFilm.heading":
    "Ce fichier de film est partagé avec {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "un autre titre",
  "deletePreview.linkedFilm.thisNameOnly": "Retirer uniquement ce nom",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} garde son nom, et le fichier reste sur le disque.",
  "deletePreview.linkedFilm.bothNames": "Retirer les deux noms",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Retire aussi le fichier du film de {{names}}, qui reste dans la bibliothèque. Le fichier quitte le disque.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Supprime aussi le fichier de film de {{names}}. Les deux titres restent.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · fichiers: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Vous ne pouvez pas retirer le nom de l'autre titre, seul le nom de ce titre peut donc être retiré.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} titres hors de cette sélection",
  "title.filmLink.linked":
    "Les deux titres partagent un même fichier sur le disque.",
  "title.filmLink.broken":
    "Ces titres ne partagent plus un même fichier sur le disque.",
  "title.filmLink.none": "Chaque titre a son propre fichier sur le disque.",
  "title.filmLink.link": "Partager un fichier",
  "title.filmLink.unlink": "Arrêter le partage",
  "title.filmLink.linkedStatus":
    "Les deux titres partagent désormais un même fichier.",
  "title.filmLink.unlinkedStatus":
    "Les deux titres ne partagent plus de fichier. Les deux noms sont conservés.",
  "title.filmLink.addRefused":
    "Le film a été ajouté, mais son fichier n'a pas été partagé : {{reason}}",
  "title.filmLink.addHeading": "Partager un fichier déjà présent sur le disque",
  "title.filmLink.addNone": "Ne pas partager de fichier",
  "title.filmLink.addShareWith":
    "Partager le fichier que {{name}} possède déjà",
  "title.filmLink.addShareHint":
    "Un seul fichier sur le disque sert les deux titres.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "Ce film n'est pas celui que désigne le film de série.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "L'un de ces titres est déjà associé à une autre entrée pour ce film.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Les deux titres ont déjà leur propre fichier.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "Un titre possède plusieurs fichiers pour ce film ; on ne sait donc pas lequel partager.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "Les deux titres se trouvent sur des volumes différents, où un même fichier ne peut pas être partagé.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "Le disque contenant ces titres ne peut pas partager un même fichier entre deux noms.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "Le fichier partagé n'a pas pu être confirmé ; il a donc été retiré.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Un autre fichier porte déjà le nom que prendrait le fichier partagé.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED":
    "Le fichier n'a pas pu être partagé.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "Le fichier a été partagé sur le disque, mais son enregistrement n'a pas pu être sauvegardé. Le nouveau nom a été laissé en place.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "Le profil de qualité de l'autre titre n'a pas accepté ce fichier ; il a donc conservé le sien.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "Le type de média de l'autre titre est désactivé ; son fichier a donc été laissé tel quel.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "Un titre a été déplacé vers un autre volume ; les deux ne partagent donc plus de fichier.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "Les deux noms ne contiennent plus le même fichier.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Choisissez de retirer ce nom uniquement ou les deux noms.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Retirer les deux noms nécessite aussi la permission de gérer l'autre titre.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "Le premier nom a été retiré, mais le fichier de l'autre titre a été conservé.",
  "settings.movieSettingsSaved": "Paramètres des films enregistrés.",
  "settings.seriesSettingsSaved": "Paramètres des séries enregistrés.",
  "settings.qualityProfileSection": "Profil de qualité",
  "settings.qualityProfileGlobalLabel": "Profil de qualité par défaut (global)",
  "settings.qualityProfileNameRequired":
    "Le nom du profil de qualité est requis.",
  "settings.qualityProfileNameDuplicate":
    "Les noms des profils de qualité doivent être uniques.",
  "settings.qualityProfileGlobalHelp":
    "Utilisé lorsqu'une catégorie ne le remplace pas.",
  "settings.qualityProfileOverrideLabel": "Remplacement qualité {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Remplacements de profil de qualité par catégorie",
  "settings.qualityProfileOverrideHelp":
    "Utilisez « hériter » pour utiliser le profil global par défaut pour cette catégorie de contenu.",
  "settings.qualityProfileInheritLabel": "Hériter du global",
  "settings.qualityProfileInheritNamed": "Hériter du global ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "Le catalogue de profils de qualité n'est pas un JSON valide.",
  "settings.qualityProfileUnknown":
    "ID de profil de qualité inconnu « {{id}} ».",
  "settings.qualitySettingsSaved": "Paramètres de qualité enregistrés.",
  "settings.audioLanguagePreferences": "Préférences de langue audio",
  "settings.audioLanguagePreferencesInfo":
    "Classe les publications par langue audio sans en rejeter aucune. Contrairement aux langues requises, une publication sans ces langues est prise faute de mieux, puis remplacée dès qu’une meilleure apparaît.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Valeurs propres à cette bibliothèque. Une liste vide ou le choix d’hériter utilise la valeur par défaut du catalogue.",
  "settings.audioPreferredLanguages": "Langues préférées",
  "settings.audioPreferredLanguagesHint":
    "Par ordre de préférence. Une publication avec la première langue est classée devant une publication qui n’a que la deuxième, et ainsi de suite. Un fichier sans aucune d’elles reste une cible d’amélioration.",
  "settings.audioPreferredMoveUp": "Monter {{language}}",
  "settings.audioPreferredMoveDown": "Descendre {{language}}",
  "settings.audioOptionalLanguages": "Langues facultatives",
  "settings.audioOptionalLanguagesHint":
    "Appréciées sans être nécessaires. À qualité égale, la publication qui contient le plus de ces langues l’emporte.",
  "settings.audioOptionalKeepSearching":
    "Continuer à chercher les langues facultatives",
  "settings.audioOptionalKeepSearchingHint":
    "Activé, un fichier auquel il manque des langues facultatives reste une cible d’amélioration. Désactivé, de telles publications le remplacent encore si elles sont trouvées, mais aucune n’est recherchée.",
  "settings.downloadClientRoutingSaved":
    "Routage des clients de téléchargement enregistré.",
  "settings.downloadClientRoutingSavedFor":
    "Routage du client de téléchargement enregistré pour « {{name}} ».",
  "settings.delayProfiles": "Profils de délai",
  "settings.acquisition": "Acquisition",
  "settings.acquisitionSaved": "Paramètres d'acquisition enregistrés.",
  "settings.acquisitionIntro":
    "RSS est la voie d'acquisition permanente : chaque élément recherché est activement recherché une fois par indexeur, puis surveillé via RSS. Le rattrapage actif est cadencé et fini.",
  "settings.acquisitionEnabled": "Activer l'acquisition automatique",
  "settings.acquisitionEnabledHelp":
    "Exécute la boucle d'acquisition en arrière-plan : balayages de recherche de convergence et correspondance RSS.",
  "qualityProfile.minUpgradeScoreDelta":
    "Delta de score minimal au même palier",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "Une release du même palier de qualité doit dépasser le score du fichier actuel d'au moins cette valeur.",
  "qualityProfile.minMissingEpisodesForPack":
    "Minimum d'épisodes manquants pour un pack",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "Un pack de saison n'est recherché que si au moins ce nombre d'épisodes de la saison manque. Par défaut 2. À 1, une recherche automatique pour un seul épisode manquant peut aussi prendre un pack, ce qui peut télécharger des épisodes déjà présents.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Minimum d'épisodes manquants pour un pack multi-saisons (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "Un pack multi-saisons n'est envisagé que si plus de ce pourcentage des épisodes de la série manque. Par défaut 30. À 0, n'importe quel épisode manquant suffit ; à 100, les packs multi-saisons ne sont jamais pris.",
  "settings.acquisitionConvergence": "Convergence et cadence",
  "settings.acquisitionPollIntervalSeconds":
    "Intervalle d'interrogation (secondes)",
  "settings.acquisitionPollIntervalSecondsHelp":
    "Fréquence à laquelle les clients de téléchargement sont vérifiés pour détecter les téléchargements échoués.",
  "settings.acquisitionWalkIntervalSeconds":
    "Intervalle de parcours de recherche (secondes)",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "Fréquence à laquelle la bibliothèque est vérifiée pour les médias manquants ou améliorables et un lot de titres est recherché. L'ajout d'un titre, la modification d'un profil de qualité et les changements similaires lancent un parcours immédiatement. Un parcours ne s'exécute jamais plus souvent que l'intervalle d'interrogation.",
  "settings.acquisitionWalkIntensity": "Intensité du parcours de recherche",
  "settings.acquisitionWalkIntensityHelp":
    "Part de la machine que le parcours de recherche peut utiliser. Normal passe de lui-même en Discret dès que plus de 10 000 éléments sont manquants ou sous leur cutoff, afin qu'une grande bibliothèque reste en arrière-plan. Soutenu ne change jamais.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Discret : environ un dixième du temps, un titre à la fois",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normal : environ un cinquième du temps, deux titres à la fois",
  "settings.acquisitionWalkIntensity.EAGER":
    "Soutenu : environ la moitié du temps, quatre titres à la fois",
  "settings.acquisitionMaxScopesPerCycle":
    "Nombre max d'éléments évalués par cycle",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Plafond d'évaluation par cycle de rattrapage. Les limites des indexeurs — pas cette valeur — déterminent le débit réel des requêtes.",
  "settings.acquisitionReconvergeDays": "Reconvergence après (jours)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 le désactive (recommandé) : les éléments convergés sont surveillés via RSS. À n'activer qu'en dernier recours si un flux s'avère incomplet.",
  "settings.movieAvailability": "Disponibilité des films",
  "settings.libraryMovieAvailabilityDescription":
    "Remplacer les paramètres de disponibilité du type Films pour cette bibliothèque. Chaque film peut toujours définir sa propre disponibilité minimale.",
  "settings.movieAvailabilityFacetDescription":
    "Moment où la recherche automatique commence à chercher un film. Chaque bibliothèque de films peut remplacer ces paramètres, et chaque film peut définir sa propre disponibilité minimale.",
  "settings.movieDefaultAvailability": "Disponibilité minimale par défaut",
  "settings.movieDefaultAvailabilityHelp":
    "S'applique à tous les films qui ne définissent pas leur propre disponibilité minimale.",
  "settings.movieReleaseMarket": "Marché de sortie",
  "settings.movieReleaseMarketHelp":
    "Code pays ISO-3166 à deux lettres utilisé pour choisir les dates de sortie en salles, numérique et physique.",
  "settings.movieAvailabilityDelay": "Décalage de disponibilité (jours)",
  "settings.movieAvailabilityDelayHelp":
    "Les valeurs négatives permettent une acquisition anticipée ; les valeurs positives la retardent. Zéro commence à la date de sortie.",
  "settings.movieAvailabilityStatus.available": "Disponible",
  "settings.movieAvailabilityStatus.waiting": "En attente",
  "settings.movieAvailabilityStatus.unknown": "Inconnue",
  "settings.movieAvailability.known": "Date connue",
  "settings.movieAvailability.estimated": "Date estimée",
  "settings.movieAvailability.reason.available":
    "Le seuil sélectionné est atteint.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Les dates de sortie ne sont pas encore connues.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Actualisation des dates pour le marché sélectionné.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "La date de sortie en salles est inconnue.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "La date de sortie numérique ou physique est inconnue.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "La date connue de sortie vidéo n'a pas pu être lue.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Estimée à partir de la première sortie numérique ou physique, tous marchés confondus.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Estimée 90 jours après la première sortie en salles, tous marchés confondus.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Estimée à partir de la première sortie en salles, tous marchés confondus.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Estimée à partir de la première sortie vidéo, tous marchés confondus.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "En attente de la date de sortie.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "La date de sortie effective est hors limites.",
  "settings.delayProfileExisting": "Profils de délai existants",
  "settings.delayProfileNone":
    "Aucun profil de délai configuré. Les versions seront récupérées immédiatement.",
  "settings.delayProfileCreate": "Créer un profil",
  "settings.delayProfileCreateNew": "Créer un profil de délai",
  "settings.delayProfileEdit": "Modifier le profil",
  "settings.delayProfileConfirmDiscardTitle":
    "Abandonner les modifications du profil de délai en cours ?",
  "settings.delayProfileConfirmDiscardDescription":
    "Vos modifications du profil de délai en cours seront perdues.",
  "settings.delayProfileDeleteConfirm": "Supprimer ce profil de délai ?",
  "settings.delayProfileNameLabel": "Nom",
  "settings.delayProfileNamePlaceholder": "ex. Attendre une meilleure qualité",
  "settings.delayProfileNameRequired": "Le nom du profil de délai est requis.",
  "settings.delayProfileUsenetDelay": "Délai Usenet (minutes)",
  "settings.delayProfileUsenetDelayHelp":
    "Durée de rétention des versions Usenet avant récupération. 0 = récupérer immédiatement.",
  "settings.delayProfileTorrentDelay": "Délai Torrent (minutes)",
  "settings.delayProfileTorrentDelayHelp":
    "Durée de rétention des versions torrent avant récupération. 0 = récupérer immédiatement.",
  "settings.delayProfileProtocolModeLabel": "Mode de protocole",
  "settings.delayProfileProtocolModeHelp":
    "Les délais sont mesurés depuis la publication par votre indexeur. Le protocole préféré départage des versions équivalentes et contrôle l'éligibilité au contournement.",
  "settings.delayProfileProtocolMode.preferUsenet": "Préférer Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "Préférer Torrent",
  "settings.delayProfileProtocolMode.onlyUsenet": "Usenet uniquement",
  "settings.delayProfileProtocolMode.onlyTorrent": "Torrent uniquement",
  "settings.delayProfileMinAge": "Âge minimum (minutes)",
  "settings.delayProfileMinAgeHelp":
    "Usenet uniquement. Barrière stricte — les versions plus récentes sont retenues quel que soit le score. Empêche de récupérer des NZB incomplets. 0 = désactivé.",
  "settings.delayProfileBypassLabel": "Seuil de contournement par score",
  "settings.delayProfileBypassPlaceholder":
    "Laisser vide pour ne jamais contourner",
  "settings.delayProfileBypassHelp":
    "Si une version du protocole préféré atteint ou dépasse ce seuil de score, la récupérer immédiatement quel que soit le délai.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Contourner le délai pour la meilleure qualité",
  "settings.delayProfileBypassHighestQualityHelp":
    "Récupérer immédiatement la version éligible de la meilleure qualité si elle utilise le protocole préféré.",
  "settings.delayProfileFacetsLabel": "S'applique à",
  "settings.delayProfileFacetsHelp":
    "Types de contenu auxquels ce profil s'applique. Laissez tout décoché pour tous les types.",
  "settings.delayProfileLibrariesLabel": "Bibliothèques",
  "settings.delayProfileLibrariesHelp":
    "Bibliothèques auxquelles ce profil s'applique. Laissez-les toutes sélectionnées pour l'appliquer à chaque bibliothèque. La suppression de la dernière bibliothèque d'un profil désactive ce profil.",
  "settings.delayProfileUnknownLibrary": "Bibliothèque inconnue",
  "settings.delayProfileAllFacets": "Tous",
  "settings.delayProfileTagsLabel": "Étiquettes",
  "settings.delayProfileTagsPlaceholder":
    "Étiquettes séparées par des virgules (vide = profil par défaut)",
  "settings.delayProfileTagsHelp":
    "Filtrer les titres par étiquette. Vide signifie que ce profil est le profil par défaut.",
  "settings.delayProfilePriorityLabel": "Priorité",
  "settings.delayProfilePriorityHelp":
    "Un numéro plus bas = priorité plus haute. Le premier profil correspondant l'emporte.",
  "settings.delayProfileEnabledLabel": "Activé",
  "settings.delayProfilesSaved": "Profils de délai enregistrés.",
  "settings.delayProfileSaveError":
    "Échec de l'enregistrement des profils de délai.",
  "settings.seedingProfiles": "Profils de partage",
  "settings.seedingProfileExisting": "Profils de partage existants",
  "settings.seedingProfileNone":
    "Aucun profil de partage configuré. Les torrents sont récupérés sans objectifs de partage Scryer et suivent les limites propres à votre client de téléchargement.",
  "settings.seedingProfileCreate": "Créer un profil",
  "settings.seedingProfileCreateNew": "Créer un profil de partage",
  "settings.seedingProfileEdit": "Modifier le profil",
  "settings.seedingProfileConfirmDiscardTitle":
    "Abandonner les modifications du profil de partage en cours ?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Vos modifications du profil de partage en cours seront perdues.",
  "settings.seedingProfileDeleteConfirm": "Supprimer ce profil de partage ?",
  "settings.seedingProfileNameLabel": "Nom",
  "settings.seedingProfileNamePlaceholder": "p. ex. Tracker privé — ratio 1.0",
  "settings.seedingProfileGoalPlaceholder":
    "Laissez vide pour utiliser la limite propre au client",
  "settings.seedingProfileRatioLabel": "Ratio",
  "settings.seedingProfileRatioHelp":
    "Arrêter le partage une fois ce ratio atteint. Saisissez 0.00 pour aucune obligation de partage ; les minimums de tracker respectés peuvent l'augmenter. Vide : la limite propre au client de téléchargement s'applique.",
  "settings.seedingProfileNameRequired": "Saisissez un nom pour ce profil.",
  "settings.seedingProfileRatioInvalid":
    "Saisissez un nombre supérieur ou égal à zéro, ou laissez vide.",
  "settings.seedingProfileDurationInvalid":
    "Saisissez une durée comme 90m, 36h, 1d 12h ou 2w, ou laissez vide.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Saisissez un nombre entier supérieur ou égal à 0, ou laissez vide.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Durée comme 90m, 36h, 1d 12h ou 2w. Un nombre seul est exprimé en minutes.",
  "settings.seedingProfileSeedTimeLabel": "Durée de partage",
  "settings.seedingProfileMinimumSeedersLabel": "Nombre minimal de seeders",
  "settings.seedingProfileMinimumSeedersHelp":
    "Les releases d'un indexeur utilisant ce profil doivent avoir au moins ce nombre de seeders pour être récupérées. Laissez vide pour utiliser la valeur par défaut du système ; saisissez 0 pour désactiver la vérification.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Les indexeurs qui n'indiquent pas de nombre de seeders sont toujours éligibles.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "Un profil attribué uniquement via une entrée de routage de client de téléchargement n'applique pas son minimum : la vérification a lieu avant le choix d'un client ; elle consulte donc le profil de l'indexeur, puis un profil importé de Prowlarr, puis le profil par défaut.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "Un champ vide hérite du paramètre Nombre minimal de seeders par défaut, et non d'une valeur importée de Prowlarr — attribuer ce profil à un indexeur géré par Prowlarr remplace ce minimum importé.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Laissez vide pour utiliser la valeur par défaut du système",
  "settings.seedingProfileMinimumSeedersOffBadge":
    "Vérification des seeders désactivée",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} seeders",
  "settings.seedingMinimumSeedersFloorLabel":
    "Nombre minimal de seeders par défaut",
  "settings.seedingMinimumSeedersFloorHelp":
    "Appliqué lorsqu'aucun profil de partage ne couvre l'indexeur d'où provient une release. Saisissez 0 pour autoriser partout les releases sans seeders.",
  "settings.seedingMinimumSeedersFloorSaved":
    "Nombre minimal de seeders par défaut enregistré.",
  "settings.seedingProfileSeedTimeHelp":
    "Arrêter le partage une fois que le torrent a été partagé pendant cette durée. Vide : la limite propre au client de téléchargement s'applique.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission n'a pas de limite de durée totale de partage ; ce réglage y correspond donc à sa limite d'inactivité.",
  "settings.seedingProfileBehaviorColumn": "Comportement",
  "settings.seedingProfileSeasonPackSummary": "Packs de saison : {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Ignore les minimums de tracker",
  "settings.seedingProfileNoneAvailable":
    "Aucun profil pour l'instant — créez-en un dans Paramètres → Profils de partage",
  "settings.seedingProfileSeasonPackAdvanced":
    "Remplacements pour les packs de saison (avancé)",
  "settings.seedingProfileSeasonPackModeLabel": "Objectifs des packs de saison",
  "settings.seedingProfileSeasonPackModeHelp":
    "Hériter utilise aussi les objectifs ci-dessus pour les packs de saison. Remplacer applique à la place les objectifs propres aux packs de saison.",
  "settings.seedingProfileSeasonPackInherit": "Hériter",
  "settings.seedingProfileSeasonPackOverride": "Remplacer",
  "settings.seedingProfileSeasonPackRatioLabel": "Ratio des packs de saison",
  "settings.seedingProfileSeasonPackSeedTimeLabel":
    "Durée de partage des packs de saison",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Utilisé uniquement en mode remplacement. Un ratio de 0.00 n'impose aucune obligation de partage ; les minimums de tracker respectés peuvent l'augmenter. Un champ vide confie cet objectif au client de téléchargement.",
  "settings.seedingProfileHonorTrackerMinimumsLabel":
    "Respecter les minimums de tracker",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Relever les objectifs retenus au ratio et à la durée de partage minimaux déclarés par une release, afin que les trackers privés n'enregistrent pas de hit and run.",
  "settings.seedingProfilePostImportTrackingLabel": "Après l'importation",
  "settings.seedingProfilePostImportTrackingHelp":
    "Indique si Scryer continue de gérer le torrent une fois les fichiers importés.",
  "settings.seedingProfilePostImportTrackingPark":
    "Continuer à gérer jusqu'à ce que les objectifs soient atteints",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Confier au client de téléchargement",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Confié",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "Après l'importation, Scryer cesse de gérer ce torrent : l'entrée reste dans le client, n'est jamais retirée automatiquement et quitte la file d'attente. Les objectifs de partage et l'action à l'atteinte de l'objectif ne s'appliquent plus — les limites propres à votre client prennent le relais. Les fichiers sont toujours importés par lien physique ou par copie pendant le partage du torrent.",
  "settings.seedingProfileGoalMetActionLabel": "Lorsque l'objectif est atteint",
  "settings.seedingProfileGoalMetActionHelp":
    "Ce qu'il advient du torrent une fois son objectif de partage atteint.",
  "settings.seedingProfileGoalMetRemoveEntry": "Retirer l'entrée",
  "settings.seedingProfileGoalMetStopSeeding": "Arrêter le partage",
  "settings.seedingProfileGoalMetKeep": "Continuer le partage",
  "settings.seedingProfileNeverRemoveLabel": "Ne jamais retirer",
  "settings.seedingProfileNeverRemoveHelp":
    "Bloque tout retrait automatique des torrents récupérés avec ce profil, même une fois l'objectif atteint. Vous devez les retirer vous-même.",
  "settings.seedingProfileNeverRemoveBadge": "Jamais retiré",
  "settings.seedingProfileDefaultTitle": "Profil de partage par défaut",
  "settings.seedingProfileDefaultLabel":
    "S'applique lorsque rien de plus précis ne correspond",
  "settings.seedingProfileDefaultHelp":
    "Utilisé pour les récupérations de torrents lorsque ni l'indexeur ni l'entrée de routage du client de téléchargement ne désignent de profil.",
  "settings.seedingProfileDefaultNone":
    "Aucun profil par défaut — utiliser les limites propres au client",
  "settings.seedingProfileDefaultBadge": "Par défaut",
  "settings.seedingProfileMissing": "Profil « {{id}} » manquant",
  "settings.seedingProfileSaved": "Profil de partage enregistré.",
  "settings.seedingProfileSaveError":
    "Impossible d'enregistrer le profil de partage.",
  "settings.seedingProfileDeleted": "Profil de partage supprimé.",
  "settings.seedingProfileDeleteError":
    "Impossible de supprimer le profil de partage.",
  "settings.seedingProfileDefaultSaved":
    "Profil de partage par défaut enregistré.",
  "settings.seedingProfileProwlarrManaged": "Géré par Prowlarr",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Géré par Prowlarr · minimum {{count}} seeders",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Géré par Prowlarr · minimum 1 seeder",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Géré par Prowlarr · vérification des seeders désactivée",
  "settings.seedingProfileInherit": "Hériter de la valeur par défaut",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Hériter de la valeur par défaut · minimum Prowlarr {{count}} seeders",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Hériter de la valeur par défaut · minimum Prowlarr 1 seeder",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Hériter de la valeur par défaut · vérification des seeders Prowlarr désactivée",
  "settings.seedingProfileRoutingInherit":
    "Hériter de la valeur globale par défaut",
  "settings.seedingProfileColumn": "Profil de partage",
  "settings.seedingProfileIndexerLabel": "Profil de partage pour {{name}}",
  "settings.seedingProfileRoutingLabel": "Profil de partage pour {{name}}",
  "settings.seedingProfileNotApplicable": "Indexeurs torrent uniquement",
  "status.indexerSeedingProfileSaving": "Enregistrement du profil de partage…",
  "status.indexerSeedingProfileSaved":
    "Profil de partage enregistré pour « {{name}} ».",
  "settings.mediaServersSection": "Connexions aux serveurs multimédias",
  "settings.mediaServerCreate": "Enregistrer le serveur multimédia",
  "settings.mediaServerCreateNew": "Connecter un nouveau serveur multimédia",
  "settings.mediaServerUpdate": "Mettre à jour le serveur multimédia",
  "settings.mediaServerConfirmDiscardTitle":
    "Abandonner les modifications du serveur multimédia en cours ?",
  "settings.mediaServerConfirmDiscardDescription":
    "Vos modifications du serveur multimédia en cours seront perdues.",
  "settings.mediaServerAuthCapabilities": "Autorisations",
  "settings.mediaServerAutoAddEnabled":
    "Ajouter automatiquement les nouveaux utilisateurs vérifiés",
  "settings.mediaServerRefreshOffer":
    "Actualiser la bibliothèque de ce serveur lorsque Scryer importe, renomme, supprime ou déplace des médias",
  "settings.mediaServerRefreshOfferHelp":
    "Abonne cette connexion, dans Notifications, à : {{events}}. Vous pouvez la modifier ou la retirer à cet endroit.",
  "settings.mediaServerRefreshPluginMissing":
    "L'actualisation de la bibliothèque après les importations nécessite le plugin de notification de ce serveur, qui n'est pas installé. Pour l'installer, ouvrez",
  "settings.mediaServerPathMappings": "Correspondances de chemins",
  "settings.mediaServerPathMappingsHelp":
    "Chaque règle est enregistrée sous la forme chemin du serveur => chemin Scryer.",
  "settings.mediaServerValidation": "Le nom et l'URL de base sont requis.",
  "settings.noMediaServersFound":
    "Aucune connexion à un serveur multimédia trouvée.",
  "settings.capabilities": "Capacités",
  "settings.credentials": "Identifiants",
  "settings.watchHistory": "Historique de visionnage",
  "settings.watchHistoryNotRead": "Pas encore lu",
  "settings.watchHistoryLastFullRead": "Dernière lecture complète {{time}}",
  "settings.watchHistoryIncomplete": "Dernière lecture incomplète",
  "settings.watchHistoryIncompleteHelp":
    "Les règles de cycle de vie considèrent l'historique de visionnage comme inconnu tant que chaque serveur multimédia activé n'a pas été lu entièrement. Motif : {{reason}}",
  "settings.watchHistorySignalCount":
    "{{count}} éléments vus provenant de {{accounts}} comptes liés",
  "settings.watchHistoryDisabled": "Non lu tant que désactivé",
  "settings.watchHistoryStale": "Obsolète",
  "settings.watchHistoryStaleHelp":
    "Les règles de cycle de vie considèrent l'historique de visionnage comme inconnu tant que chaque serveur multimédia activé n'a pas été lu entièrement récemment.",
  "settings.watchSyncReason.credentialMissing":
    "Aucune clé d'API n'est enregistrée pour cette connexion.",
  "settings.watchSyncReason.providerUnsupported":
    "Ce type de serveur multimédia ne prend pas en charge la lecture de l'historique de visionnage.",
  "settings.watchSyncReason.baseUrlInvalid":
    "L'URL de base de la connexion n'est pas une adresse utilisable.",
  "settings.watchSyncReason.plexServerNotSelected":
    "Aucun serveur Plex n'est sélectionné pour cette connexion.",
  "settings.watchSyncReason.plexServerUnreachable":
    "Le serveur Plex sélectionné ne figure pas sur le compte ou n'indique aucune adresse pour le joindre.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "Un compte Plex lié a un identifiant que le serveur ne peut pas rechercher.",
  "settings.watchSyncReason.participantIdMissing":
    "Un compte lié n'a pas d'identifiant d'utilisateur de serveur multimédia.",
  "settings.watchSyncReason.accessDenied":
    "Le serveur multimédia a refusé l'accès.",
  "settings.watchSyncReason.requestRejected":
    "Le serveur multimédia a refusé la requête.",
  "settings.watchSyncReason.requestFailed":
    "Le serveur multimédia n'a pas pu être joint.",
  "settings.watchSyncReason.responseUnreadable":
    "Le serveur multimédia a envoyé une réponse que Scryer n'a pas pu lire.",
  "settings.watchSyncReason.itemsUnreadable":
    "Certains éléments vus n'ont pas pu être lus.",
  "settings.watchSyncReason.pagingNotHonoured":
    "Le serveur multimédia n'a pas renvoyé son historique de visionnage page par page comme demandé.",
  "settings.watchSyncReason.filterNotHonoured":
    "Le serveur multimédia a renvoyé des éléments non vus alors que des éléments vus étaient demandés.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Certains films vus n'ont pas pu être associés à un titre de la bibliothèque.",
  "settings.watchSyncReason.unplacedFavorites":
    "Certains favoris n'ont pas pu être associés aux médias de la bibliothèque ; les favoris de ce compte ne sont donc pas considérés comme connus.",
  "settings.watchSyncReason.storeFailed":
    "Scryer n'a pas pu enregistrer l'historique de visionnage lu.",
  "settings.watchSyncReason.sourceUnavailable":
    "La lecture de l'historique de visionnage n'est pas disponible dans cette build.",
  "settings.apiKeyConfigured": "Clé d'API enregistrée",
  "settings.apiKeyMissing": "Clé d'API manquante",
  "settings.plexServerSelected": "Serveur Plex sélectionné",
  "settings.plexServerMissing": "Serveur Plex non sélectionné",
  "settings.discoverPlexServers":
    "Se connecter avec Plex pour trouver des serveurs",
  "settings.plexServer": "Serveur Plex",
  "settings.plexServerDiscoveryEmpty":
    "Plex n'a renvoyé aucun serveur accessible.",
  "settings.plexServerDiscoveryRequired":
    "Connectez-vous avec Plex et sélectionnez un serveur avant d'activer la connexion, la liaison ou l'ajout automatique Plex.",
  "settings.setupViaApiKey": "Configurer avec une clé d'API",
  "settings.loginAsAdmin": "Se connecter en tant qu'administrateur",
  "settings.clearSavedApiKey": "Effacer la clé d'API enregistrée",
  "settings.adminUsername": "Nom d'utilisateur administrateur",
  "settings.adminPassword": "Mot de passe administrateur",
  "settings.downloadClientCreate": "Enregistrer le client de téléchargement",
  "settings.downloadClientCreateNew": "Connecter un client de téléchargement",
  "settings.downloadClientUpdate": "Mettre à jour le client de téléchargement",
  "settings.downloadClientConfirmDiscardTitle":
    "Abandonner les modifications du client de téléchargement en cours ?",
  "settings.downloadClientConfirmDiscardDescription":
    "Vos modifications du client de téléchargement en cours seront perdues.",
  "settings.downloadClientUseSsl": "Utiliser SSL",
  "settings.downloadClientUrlBase": "URL de base",
  "settings.downloadClientUrlPreview": "URL de base calculée",
  "settings.downloadClientCategory": "Catégorie",
  "settings.downloadClientRecentPriority": "Priorité de la file récente",
  "settings.downloadClientOlderPriority": "Priorité de la file ancienne",
  "settings.downloadClientPriorityForce": "Forcer",
  "settings.downloadClientPriorityVeryHigh": "Très haute",
  "settings.downloadClientPriorityHigh": "Haute",
  "settings.downloadClientPriorityNormal": "Normale",
  "settings.downloadClientPriorityLow": "Basse",
  "settings.downloadClientPriorityVeryLow": "Très basse",
  "settings.downloadClientPriority": "Priorité",
  "settings.downloadClientRemoveCompleted": "Supprimer les terminés",
  "settings.downloadClientRemoveFailed": "Supprimer les échoués",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "« Supprimer les échoués » s'applique aux téléchargements qui ont échoué dans le client. Un torrent dont Scryer a refusé l'import est toujours nettoyé comme un torrent importé : il partage jusqu'à son objectif, puis le client le supprime.",
  "settings.downloadClientUseSslInfo":
    "Utiliser SSL/TLS lors de la connexion à ce client de téléchargement.",
  "settings.downloadClientRemotePathMappings":
    "Correspondances de chemins distants",
  "settings.downloadClientRemotePathMappingsHelp":
    "Associe les chemins signalés par le client de téléchargement dans son conteneur ou son hôte à des chemins locaux que Scryer peut lire. Saisissez une règle par ligne au format REMOTE => LOCAL.",
  "settings.downloadClientFilesystemPathMapping":
    "Correspondance des chemins du système de fichiers (avancé)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Les correspondances de chemins distants sont rarement nécessaires. Utilisez-les uniquement lorsque Scryer et ce client de téléchargement voient le même dossier de téléchargement à des chemins différents du système de fichiers.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Chemin distant",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Chemin indiqué par le client de téléchargement.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Chemin local",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Chemin que Scryer doit utiliser sur cette machine.",
  "settings.downloadClientRemotePathMappingsAdd": "Ajouter une correspondance",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "Aucune correspondance de chemin configurée pour le moment. N'en ajoutez une que si Scryer ne peut pas lire le chemin indiqué par le client de téléchargement.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Exemple",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Le chemin distant est obligatoire lorsqu'une ligne de correspondance est présente.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Le chemin local est obligatoire lorsqu'une ligne de correspondance est présente.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Le chemin local doit être un chemin absolu.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Le chemin distant fait doublon avec une autre correspondance de ce client.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd prend en charge une clé d'API ou un nom d'utilisateur et un mot de passe. Pour Decypharr, il s'agit généralement de l'hôte :8282, de la base d'URL /sabnzbd, du nom d'utilisateur = l'URL de votre Arr et du mot de passe = le jeton de votre Arr.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "Pour NzbDav, faites pointer les téléchargements terminés compatibles SAB vers le chemin monté des liens symboliques des téléchargements terminés, vérifiez que Scryer peut lire ce montage localement, et ajoutez des correspondances de chemins distants si NzbDav indique un chemin visible différent.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For Decypharr-backed qBittorrent, use your Arr URL as the username and your Arr token as the password.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Completed-download import only works from paths Scryer can read locally. Mount Decypharr or NzbDav output paths into Scryer and add remote path mappings when the reported paths differ.",
  "settings.downloadClientNamePlaceholder": "Mon client de téléchargement",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "ex. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "séries",
  "settings.downloadClientStatus": "Statut",
  "settings.downloadClientLastError": "Erreur",
  "settings.downloadClientLastSeen": "Vu {{time}}",
  "settings.downloadClientNoActivity": "Aucune activité",
  "settings.downloadClientRoutingScope":
    "Métadonnées du client de téléchargement pour {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Activé globalement",
  "settings.downloadClientRoutingEnabled": "Activé",
  "settings.noDownloadClientsFound": "Aucun client de téléchargement trouvé.",
  "settings.indexerRoutingScope": "Métadonnées de l'indexeur pour {{scope}}",
  "settings.indexerRoutingCategories": "Catégories",
  "settings.indexerRoutingGloballyEnabled": "Activé globalement",
  "settings.indexerRoutingEnabled": "Activé",
  "settings.indexerRoutingCategoriesPlaceholder": "Sélectionner des catégories",
  "settings.indexerRoutingNoIndexers": "Aucun indexeur trouvé.",
  "settings.indexerRoutingCustomCategories": "Codes personnalisés",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "Identifiant numérique issu des caps de l'indexeur",
  "settings.indexerRoutingCustomCategoryAdd": "Ajouter",
  "settings.indexerRoutingIndexerCategories": "Aussi sur cet indexeur",
  "settings.indexerCategorySeries": "Séries",
  "settings.indexerCategoryMovies": "Films",
  "settings.indexerCategoryOther": "Autre",
  "settings.indexerCategoryForeign": "Étranger",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Sport",
  "settings.indexerCategoryAnime": "Animé",
  "settings.indexerCategoryDocumentary": "Documentaire",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Divers",
  "indexerCategory.labelCategory": "Catégorie",
  "settings.downloadClientValidation": "Le nom et l'hôte sont requis.",
  "settings.downloadClientBaseUrlRequired":
    "Un hôte et un port valides sont requis.",
  "settings.folderTemplateLabel": "Modèle de dossier",
  "settings.folderTemplatePlaceholder": "Espace réservé",
  "settings.folderTemplateRequired": "Le modèle de dossier est requis.",
  "settings.seasonFolderTemplateLabel": "Modèle de dossier de saison",
  "settings.seasonFolderTemplatePlaceholder": "Saison {season}",
  "settings.seasonFolderTemplateRequired":
    "Le modèle de dossier de saison est requis.",
  "settings.specialsFolderTemplateLabel": "Modèle de dossier des spéciaux",
  "settings.specialsFolderTemplatePlaceholder": "Spéciaux",
  "settings.specialsFolderTemplateRequired":
    "Le modèle de dossier des spéciaux est requis.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Le modèle de dossier de saison doit inclure {season}.",
  "settings.seasonFolderValidationUnknownToken":
    "Les modèles de dossier de saison prennent en charge {season} ainsi que les jetons de titre, d'année et d'identifiant externe. Jeton non valide : {{token}}",
  "settings.folderRenameSectionTitle": "Renommage des dossiers",
  "settings.renameTemplateLabel": "Modèle de renommage",
  "settings.renameTemplateNoExtensionTitle": "Enregistrer sans {ext} ?",
  "settings.renameTemplateNoExtensionDescription":
    "Ce modèle de renommage ne contient pas de jeton {ext}. Scryer ajoutera l'extension de chaque fichier à la fin du nom.",
  "settings.renameTemplateNoExtensionConfirm": "Enregistrer quand même",
  "settings.renameTemplatePlaceholder": "Espace réservé",
  "settings.renameTemplateRequired": "Le modèle de renommage est requis.",
  "settings.renameCollisionPolicyLabel": "Politique de collision",
  "settings.renameCollisionPolicySkip": "Ignorer",
  "settings.renameCollisionPolicyError": "Erreur",
  "settings.renameCollisionPolicyReplaceIfBetter": "Remplacer si meilleur",
  "settings.renameMissingMetadataPolicyLabel":
    "Politique de métadonnées manquantes",
  "settings.renameMissingMetadataPolicyFallbackTitle": "Revenir au titre",
  "settings.renameMissingMetadataPolicySkip": "Ignorer",
  "settings.renameSectionTitle": "Renommage des fichiers",
  "settings.renameReferenceTitle": "Référence",
  "settings.renameReferenceTokens": "Jetons",
  "settings.renameReferenceFunctions": "Fonctions",
  "settings.renameReferenceFiles": "Fichiers",
  "settings.renameReferenceFolders": "Dossiers",
  "settings.renameLiteralBracesLabel": "Accolades littérales",
  "settings.renameFunctionTruncateTitle": "Longueur",
  "settings.renameFunctionOptionalGroupTitle": "Groupe facultatif",
  "settings.renameOptionalGroupDescription":
    "N'afficher le groupe que lorsque son jeton de garde a une valeur. Les groupes facultatifs ne peuvent pas être imbriqués.",
  "settings.renameFunctionWhitespaceTitle": "Espaces",
  "settings.renameFunctionWhitespaceDescription":
    "Utilisez un filtre d'espaces pour choisir le séparateur du texte des jetons.",
  "settings.renameFunctionPaddingTitle": "Remplissage des nombres",
  "settings.renameFunctionChainTitle": "Enchaînement",
  "settings.renameFunctionBracesTitle": "Accolades",
  "settings.renameTruncateFilterLabel":
    "Limiter un jeton aux N premiers caractères.",
  "settings.renameNumberPaddingLabel":
    "Compléter les jetons numériques à N chiffres.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Remplacer les espaces par des tirets bas.",
  "settings.renameSpaceDotFilterLabel": "Remplacer les espaces par des points.",
  "settings.renameSpaceDashFilterLabel":
    "Remplacer les espaces par des tirets.",
  "settings.renameSpaceRemoveFilterLabel":
    "Supprimer les espaces de la valeur du jeton.",
  "settings.renameFilterChainLabel": "Exécuter les filtres de gauche à droite.",
  "settings.renameTokenTitle": "Nom du titre",
  "settings.renameTokenYear": "Année de sortie",
  "settings.renameTokenTitleWithYear":
    "Nom du titre suivi de l'année, ajoutée seulement si le nom ne se termine pas déjà par celle-ci",
  "settings.renameTokenTitleWithoutYear":
    "Nom du titre sans l'année éventuelle à la fin",
  "settings.renameTokenTitleWithArticle":
    "Titre dont l'article initial est déplacé à la fin selon sa langue de métadonnées",
  "settings.renameTokenTitleFirstCharacter":
    "Première lettre ou premier chiffre après le tri tenant compte des articles de la langue ; conserve les caractères non latins et se rabat sur _",
  "rename.namingLanguage": "Langue de nommage : {{language}}",
  "rename.organizingFolderChanges":
    "Titres dont le dossier d'organisation change : {{count}}",
  "settings.renameTokenQuality": "Qualité (ex. 1080p)",
  "settings.renameTokenEdition": "Édition (ex. Director's Cut)",
  "settings.renameTokenImdbId": "ID IMDb",
  "settings.renameTokenTmdbId": "ID TMDb",
  "settings.renameTokenTvdbId": "ID TVDb",
  "settings.renameTokenAnidbId": "ID AniDB",
  "settings.renameTokenMalId": "ID MAL",
  "settings.renameTokenAnilistId": "ID AniList",
  "settings.renameTokenSource": "Source (ex. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange": "Plage dynamique (ex. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Révision de version (Proper/REPACK)",
  "settings.renameTokenIs3d": "Indicateur 3D",
  "settings.renameTokenVideoCodec": "Codec vidéo (ex. x265)",
  "settings.renameTokenAudioCodec": "Codec audio (ex. DTS)",
  "settings.renameTokenAudioChannels": "Canaux audio (ex. 5.1)",
  "settings.renameTokenAudioLanguages":
    "Langues des pistes audio (ex. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Profondeur de bits vidéo (ex. 10)",
  "settings.renameTokenSeason": "Numéro de saison",
  "settings.renameTokenSeasonOrder": "Ordre de saison (position narrative)",
  "settings.renameTokenSeasonName":
    "Nom de la saison avec la numérotation communautaire",
  "settings.renameTokenEpisode": "Numéro d'épisode",
  "settings.renameTokenAbsoluteEpisode": "Numéro d'épisode absolu",
  "settings.renameTokenEpisodeTitle": "Titre de l'épisode",
  "settings.renameTokenGroup": "Groupe de release",
  "settings.renameTokenExt": "Extension de fichier",
  "settings.renameValidationUnmatchedOpen":
    "Accolade ouvrante '{' non appariée",
  "settings.renameValidationUnmatchedClose":
    "Accolade fermante '}' non appariée",
  "settings.renameValidationUnknownToken": "Jeton inconnu : {{token}}",
  "settings.renameValidationInvalidPadding":
    "Le remplissage numérique doit être un entier ASCII de 0 à 240 : {{padding}}",
  "settings.renameValidationInvalidFilter":
    "Filtre de jeton non valide : {{filter}}",
  "settings.folderValidationUnknownToken":
    "Les modèles de dossier prennent en charge {title}, {year} et les jetons d'ID externes. Jeton invalide : {{token}}",
  "settings.folderValidationEmpty":
    "Le modèle de dossier ne peut pas être vide",
  "settings.folderValidationLeafTitleToken":
    "Le dernier dossier du modèle doit inclure un jeton de titre ou d'identifiant externe",
  "settings.folderValidationIllegalCharacter":
    "Le modèle de dossier contient un caractère interdit par le système de fichiers : {{character}}",
  "settings.renameValidationEmpty":
    "Le modèle de renommage ne peut pas être vide",
  "settings.renameValidationInvalidOptionalGroup":
    "Groupe facultatif non valide",
  "settings.renameValidationNestedOptionalGroup":
    "Les groupes facultatifs ne peuvent pas être imbriqués",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Les groupes facultatifs ne prennent pas en charge les branches de repli",
  "settings.mediaSettingsSaved": "Paramètres des médias enregistrés.",
  "rename.previewButton": "Aperçu du renommage",
  "rename.previewing": "Aperçu en cours…",
  "rename.applyButton": "Appliquer le renommage",
  "rename.applying": "Application en cours…",
  "rename.currentPath": "Actuel",
  "rename.proposedPath": "Proposé",
  "rename.planSummary":
    "{{total}} élément(s), {{renamable}} renommable(s), {{noop}} sans changement, {{conflicts}} conflit(s), {{errors}} erreur(s)",
  "rename.noRenamableFiles": "Aucun fichier n'a besoin d'être renommé.",
  "rename.blockedFiles":
    "{{count}} fichier(s) ne peuvent pas être renommés et empêcheront le renommage de ce titre.",
  "rename.sampleNote":
    "Affichage des {{shown}} premiers fichiers sur {{renamable}} à renommer.",
  "settings.sectionTitle": "Paramètres • {{section}}",
  "settings.generalText": "Paramètres généraux de l'application.",
  "settings.verificationDepthHelp":
    "Avec quelle rigueur Scryer contrôle un fichier copié avant de toucher à la source.",
  "settings.verificationDepthLabel": "Profondeur de vérification",
  "settings.verificationDepthFull": "Relecture complète",
  "settings.verificationDepthFullHelp":
    "Relit la copie en entier et la compare à la somme de contrôle calculée pendant la copie.",
  "settings.verificationDepthQuick": "Contrôle rapide (par défaut)",
  "settings.verificationDepthQuickHelp":
    "Compare la taille du fichier ainsi qu'un échantillon du début et de la fin. Plus rapide, garantie plus faible.",
  "settings.verificationDepthSaved": "Profondeur de vérification enregistrée.",
  "settings.uiSaved": "Paramètres d'affichage enregistrés.",
  "settings.generalPlaceholder":
    "Configurez la langue et d'autres préférences globales.",
  "settings.dateTimeFormatLabel": "Format de date et d'heure",
  "settings.dateTimeFormatLocale": "Format régional par défaut",
  "settings.dateTimeFormatIso24h": "AAAA-MM-JJ, heure sur 24 heures",
  "settings.dateTimeFormatHelp":
    "Détermine la façon dont les dates et les heures sont affichées dans l'interface.",
  "settings.historyRetentionTitle": "Rétention de l’historique",
  "settings.historyRetentionHelp":
    "Cela conserve l’historique visible par l’utilisateur et la piste d’audit de Scryer. Les modifications prendront effet lors de la prochaine exécution du nettoyage.",
  "settings.historyRetentionExternalHelp":
    "Le nettoyage opérationnel des données temporaires d’acquisition continue de s’exécuter, et ce réglage ne contrôle pas l’historique conservé par SABnzbd, NZBGet ou Weaver.",
  "settings.featuresHeader": "Fonctionnalités",
  "settings.apiExplorerLabel": "Activer l'explorateur d'API",
  "settings.apiExplorerHelp":
    "Ajoute GraphiQL à l'élément de navigation API pour les utilisateurs disposant de Gérer les paramètres système. Les requêtes s'exécutent avec les autorisations de bibliothèque de la clé d'API ou d'OAuth.",
  "apiExplorer.accessMode": "Accéder en tant que",
  "apiExplorer.renameTab": "Renommer l'onglet",
  "apiExplorer.tabName": "Nom de l'onglet",
  "apiExplorer.apiKey": "Clé d'API",
  "apiExplorer.oauth": "Application OAuth",
  "apiExplorer.apiKeyHelp":
    "Vos autorisations d'application et de bibliothèque, sans accès interactif au compte. Les abonnements ne sont pas disponibles.",
  "apiExplorer.oauthHelp":
    "Vos autorisations de bibliothèque uniquement. Les paramètres de l'application et les opérations de compte ne sont pas disponibles.",
  "apiExplorer.sessionHelp":
    "Utilise votre session actuelle. Aucun identifiant ni configuration de client requis.",
  "settings.experimentalFeaturesLabel":
    "Activer les fonctionnalités expérimentales",
  "settings.experimentalFeaturesHelp":
    "Affiche les fonctionnalités encore en cours de finalisation pour tous sur cette instance : le déplacement de titres entre bibliothèques et racines, et les règles de cycle de vie.",
  "settings.personalizedDiscoveryLabel": "Découverte personnalisée",
  "settings.personalizedDiscoveryHelp":
    "Envoie un résumé de votre bibliothèque à la passerelle de métadonnées afin que la Découverte puisse recommander des titres en fonction de ce que vous possédez. Désactivez cette option pour limiter la Découverte aux flux publics.",
  "settings.disabledFacetsLabel": "Types de médias",
  "settings.disabledFacetsHelp":
    "Désactivez un type de média pour tout le monde. Il disparaît de la navigation, de la découverte, de la recherche et des sélecteurs, et ses recherches, analyses et actualisations s'arrêtent. Les titres que vous possédez déjà restent accessibles.",
  "settings.disabledFacetsLastEnabled":
    "Au moins un type de média doit rester activé.",
  "settings.srrdbFilenameRecoveryLabel":
    "Récupérer les noms de fichiers obfusqués depuis srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Lorsqu'un import automatique depuis SABnzbd ou NZBGet contient des fichiers vidéo aux noms obfusqués, Scryer envoie la somme de contrôle CRC-32 et la taille de chaque fichier à srrdb.com, un service tiers, afin de retrouver le nom d'origine. Rien d'autre concernant votre bibliothèque ou le fichier n'est envoyé. Les fichiers sur le disque ne sont jamais renommés.",
  "discovery.personalizedDisabled":
    "La découverte personnalisée est désactivée pour cette instance.",
  "discovery.browseBy.action": "Action",
  "discovery.browseBy.adventure": "Aventure",
  "discovery.browseBy.comedy": "Comédie",
  "discovery.browseBy.crime": "Policier",
  "discovery.browseBy.documentary": "Documentaires",
  "discovery.browseBy.drama": "Drame",
  "discovery.browseBy.family": "Famille",
  "discovery.browseBy.fantasy": "Fantastique",
  "discovery.browseBy.history": "Histoire",
  "discovery.browseBy.horror": "Horreur",
  "discovery.browseBy.mystery": "Mystère",
  "discovery.browseBy.romance": "Romance",
  "discovery.browseBy.science-fiction": "Science-fiction",
  "discovery.browseBy.thriller": "Thrillers",
  "discovery.browseBy.war": "Guerre",
  "discovery.browseBy.western": "Westerns",
  "discovery.browseBy.sports": "Sport",
  "discovery.browseBy.supernatural": "Surnaturel",
  "discovery.browseBy.coming-of-age": "Passage à l'âge adulte",
  "discovery.browseBy.found-family": "Famille choisie",
  "discovery.browseBy.revenge": "Vengeance",
  "discovery.browseBy.heist": "Casses",
  "discovery.browseBy.time-travel": "Voyage dans le temps",
  "discovery.browseBy.dystopia": "Dystopie",
  "discovery.browseBy.cyberpunk": "Cyberpunk",
  "discovery.browseBy.superhero": "Super-héros",
  "discovery.browseBy.vampire": "Vampires",
  "discovery.browseBy.zombie": "Zombies",
  "discovery.browseBy.survival": "Survie",
  "discovery.browseBy.space": "Espace",
  "discovery.browseBy.detective": "Détectives",
  "discovery.browseBy.organized-crime": "Crime organisé",
  "discovery.browseBy.period-drama": "Drames d'époque",
  "discovery.browseBy.psychological": "Psychologique",
  "discovery.browseBy.mythology": "Mythologie",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Arts martiaux",
  "discovery.browseBy.music": "Musique",
  "discovery.browseBy.workplace": "Monde du travail",
  "discovery.browseBy.medical": "Médical",
  "discovery.browseBy.military": "Militaire",
  "discovery.browseBy.spy": "Espions",
  "discovery.browseBy.royal-politics": "Intrigues royales",
  "discovery.browseBy.first-love": "Premier amour",
  "discovery.browseBy.forbidden-love": "Amour interdit",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Samouraïs",
  "discovery.browseBy.magical-girl": "Magical girls",
  "discovery.browseBy.genreHeading": "Parcourir par genre",
  "discovery.browseBy.themeHeading": "Parcourir par thème",
  "discovery.browseBy.titleCount": "{{count}} titres",
  "discovery.railScroll.right": "{{heading}} : faire défiler vers la droite",
  "discovery.railScroll.left": "{{heading}} : faire défiler vers la gauche",
  "discovery.section.seeAll": "Tout voir",
  "discovery.section.seeAllLabel": "Tout voir : {{section}}",
  "discovery.section.backToDiscovery": "Retour à Découverte",
  "discovery.section.titleCount": "{{count}} titres",
  "discovery.section.sortLabel": "Trier par",
  "discovery.section.sort.relevance": "Pertinence",
  "discovery.section.sort.popularity": "Popularité",
  "discovery.section.sort.rating": "Note",
  "discovery.section.sort.releaseDate": "Date de sortie",
  "discovery.section.sort.title": "Titre",
  "discovery.section.hideOwned": "Masquer ceux que je possède",
  "discovery.section.hideRequested": "Masquer ceux demandés",
  "discovery.section.empty": "Aucun titre ne correspond à ces filtres.",
  "discovery.section.loadMore": "Charger plus",
  "discovery.section.preferenceSaveFailed":
    "Impossible d'enregistrer la préférence de grille.",
  "discovery.section.fromYourWatchlist": "De votre liste à regarder",
  "discovery.section.almostComplete": "Presque complet",
  "discovery.section.nextAnimeSeason": "Prochaine saison d'anime",
  "discovery.section.popularInAnime": "Populaires en anime",
  "discovery.section.thisSeasonInAnime": "Cette saison en anime",
  "discovery.section.comingSoonMovies": "Bientôt : films",
  "discovery.section.comingSoonSeries": "Bientôt : séries",
  "discovery.section.topRatedForYou": "Les mieux notés pour vous",
  "discovery.section.topRated": "Les mieux notés",
  "discovery.section.recommended": "Recommandés",
  "discovery.notInterested": "Pas intéressé",
  "discovery.hiddenTitles": "Titres masqués",
  "discovery.showHidden": "Afficher les masqués",
  "discovery.updatePending": "Mise à jour en attente",
  "discovery.updatePendingHint":
    "Les nouvelles modifications de la bibliothèque apparaîtront après la prochaine synchronisation.",
  "discovery.rail.becauseYouLike.action": "Parce que vous aimez l'action",
  "discovery.rail.becauseYouLike.adventure": "Parce que vous aimez l'aventure",
  "discovery.rail.becauseYouLike.comedy": "Parce que vous aimez les comédies",
  "discovery.rail.becauseYouLike.crime":
    "Parce que vous aimez les histoires criminelles",
  "discovery.rail.becauseYouLike.documentary":
    "Parce que vous aimez les documentaires",
  "discovery.rail.becauseYouLike.drama": "Parce que vous aimez les drames",
  "discovery.rail.becauseYouLike.family":
    "Parce que vous aimez les divertissements en famille",
  "discovery.rail.becauseYouLike.fantasy": "Parce que vous aimez la fantasy",
  "discovery.rail.becauseYouLike.history": "Parce que vous aimez l'histoire",
  "discovery.rail.becauseYouLike.horror": "Parce que vous aimez l'horreur",
  "discovery.rail.becauseYouLike.mystery": "Parce que vous aimez les mystères",
  "discovery.rail.becauseYouLike.romance": "Parce que vous aimez la romance",
  "discovery.rail.becauseYouLike.science-fiction":
    "Parce que vous aimez la science-fiction",
  "discovery.rail.becauseYouLike.thriller":
    "Parce que vous aimez les thrillers",
  "discovery.rail.becauseYouLike.war":
    "Parce que vous aimez les récits de guerre",
  "discovery.rail.becauseYouLike.western": "Parce que vous aimez les westerns",
  "discovery.rail.becauseYouLike.sports":
    "Parce que vous aimez les histoires de sport",
  "discovery.rail.becauseYouLike.supernatural":
    "Parce que vous aimez le surnaturel",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Parce que vous aimez les récits d'apprentissage",
  "discovery.rail.becauseYouLike.found-family":
    "Parce que vous aimez les familles de cœur",
  "discovery.rail.becauseYouLike.revenge":
    "Parce que vous aimez les histoires de vengeance",
  "discovery.rail.becauseYouLike.heist": "Parce que vous aimez les casses",
  "discovery.rail.becauseYouLike.time-travel":
    "Parce que vous aimez les voyages dans le temps",
  "discovery.rail.becauseYouLike.dystopia":
    "Parce que vous aimez les dystopies",
  "discovery.rail.becauseYouLike.cyberpunk":
    "Parce que vous aimez le cyberpunk",
  "discovery.rail.becauseYouLike.superhero":
    "Parce que vous aimez les super-héros",
  "discovery.rail.becauseYouLike.vampire": "Parce que vous aimez les vampires",
  "discovery.rail.becauseYouLike.zombie": "Parce que vous aimez les zombies",
  "discovery.rail.becauseYouLike.survival":
    "Parce que vous aimez les histoires de survie",
  "discovery.rail.becauseYouLike.space":
    "Parce que vous aimez les aventures spatiales",
  "discovery.rail.becauseYouLike.detective":
    "Parce que vous aimez les histoires de détectives",
  "discovery.rail.becauseYouLike.organized-crime":
    "Parce que vous aimez le crime organisé",
  "discovery.rail.becauseYouLike.period-drama":
    "Parce que vous aimez les drames d'époque",
  "discovery.rail.becauseYouLike.psychological":
    "Parce que vous aimez les histoires psychologiques",
  "discovery.rail.becauseYouLike.mythology":
    "Parce que vous aimez la mythologie",
  "discovery.rail.becauseYouLike.isekai": "Parce que vous aimez l'isekai",
  "discovery.rail.becauseYouLike.mecha": "Parce que vous aimez les mechas",
  "discovery.rail.becauseYouLike.martial-arts":
    "Parce que vous aimez les arts martiaux",
  "discovery.rail.becauseYouLike.music":
    "Parce que vous aimez les histoires musicales",
  "discovery.rail.becauseYouLike.workplace":
    "Parce que vous aimez les histoires de bureau",
  "discovery.rail.becauseYouLike.medical":
    "Parce que vous aimez les drames médicaux",
  "discovery.rail.becauseYouLike.military":
    "Parce que vous aimez les histoires militaires",
  "discovery.rail.becauseYouLike.spy":
    "Parce que vous aimez les histoires d'espionnage",
  "discovery.rail.becauseYouLike.royal-politics":
    "Parce que vous aimez les intrigues royales",
  "discovery.rail.becauseYouLike.first-love":
    "Parce que vous aimez les premiers amours",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Parce que vous aimez les amours interdites",
  "discovery.rail.becauseYouLike.lgbtq":
    "Parce que vous aimez les histoires LGBTQ+",
  "discovery.rail.becauseYouLike.samurai": "Parce que vous aimez les samouraïs",
  "discovery.rail.becauseYouLike.magical-girl":
    "Parce que vous aimez les magical girls",
  "settings.keepHistoryForever": "Conserver l’historique indéfiniment",
  "settings.historyRetentionDaysHeader": "Conserver l’historique pendant",
  "settings.historyRetentionDaysSuffix": "jours",
  "settings.securitySessionDurationSuffix": "jours",
  "settings.generalSaved": "Paramètres généraux enregistrés.",
  "settings.historyRetentionValidation":
    "Le nombre de jours de rétention de l’historique doit être au moins de 1, sauf si l’historique est conservé indéfiniment.",
  "settings.imageCacheTitle": "Cache d'images",
  "settings.imageCacheMaxSizeLabel": "Taille du cache d'images",
  "settings.imageCacheMbSuffix": "Mio",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES est actif. Sa valeur s'applique ; la limite enregistrée s'appliquera une fois ce remplacement par l'environnement retiré.",
  "settings.imageCacheMaxSizeValidation":
    "La taille maximale du cache d'images doit être d'au moins 1 Mio.",
  "settings.clearImageCache": "Vider le cache d'images",
  "settings.clearingImageCache": "Vidage du cache d'images…",
  "settings.imageCacheClearQueued":
    "Réinitialisation du cache d'images mise en file d'attente.",
  "settings.pluginHttpTrustTitle": "Certificats de confiance HTTPS des plugins",
  "settings.pluginHttpTrustAdvancedLabel": "Fonctionnalité avancée",
  "settings.pluginHttpTrustStoredCount": "{{count}} enregistrés",
  "settings.pluginHttpTrustDescription":
    "Étendre la confiance HTTPS sortante des plugins WASM avec des autorités de certification privées ou autogérées supplémentaires.",
  "settings.pluginHttpTrustWarningTitle":
    "N'utilisez cette option que si vous faites confiance à l'autorité de certification",
  "settings.pluginHttpTrustWarningBody":
    "Ces certificats étendent la confiance HTTPS des requêtes sortantes des plugins. N'envoyez que des fichiers d'autorité de certification que vous contrôlez ou auxquels vous faites explicitement confiance.",
  "settings.pluginHttpTrustUploadButton":
    "Envoyer des certificats de confiance",
  "settings.pluginHttpTrustClearButton": "Tout effacer",
  "settings.pluginHttpTrustEmpty":
    "Aucun certificat de confiance supplémentaire envoyé.",
  "settings.pluginHttpTrustEntryLabel": "Certificat de confiance",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "Le fichier envoyé ne contenait ni bloc de certificat PEM ni certificat DER.",
  "settings.pluginHttpTrustUploadTrailingText":
    "Le fichier PEM envoyé contenait du texte inattendu qui n'est pas un certificat.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "Le certificat envoyé n'a pas pu être analysé.",
  "settings.pluginHttpTrustUploadReadError":
    "Le fichier de certificat envoyé n'a pas pu être traité.",
  "settings.languageChangeTitle": "Changer de langue",
  "settings.languageChangeWarning":
    "Le passage à {{language}} téléchargera à nouveau les métadonnées de tous les titres de votre bibliothèque (noms, descriptions, titres de tri) dans la nouvelle langue. Cela peut prendre plusieurs minutes en fonction de la taille de votre bibliothèque. L'interface changera immédiatement.",
  "settings.languageChangeConfirm": "Changer de langue",
  "settings.metadataRehydrationStarted":
    "La réhydratation des métadonnées a commencé. Les titres seront mis à jour en arrière-plan.",
  "settings.metadataLanguageMismatch":
    "Les titres et descriptions sont récupérés dans cette langue : {{current}}.",
  "settings.metadataLanguageApply":
    "Utiliser {{language}} pour les métadonnées",
  "theme.label": "Thème",
  "theme.light": "Clair",
  "theme.dark": "Sombre",
  "theme.system": "Système",
  "search.globalPlaceholder": "Rechercher films, séries, anime et réglages…",
  "search.globalPlaceholderNoLibrary":
    "Rechercher films, séries, anime, paramètres et actions…",
  "search.overlayPlaceholder":
    "Rechercher films, séries, anime, votre bibliothèque et la navigation…",
  "search.overlayPlaceholderNoLibrary":
    "Rechercher films, séries, anime, paramètres et actions…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Recherche globale",
  "search.subtitle":
    "Rechercher films, séries, anime, votre bibliothèque et la navigation.",
  "search.subtitleNoLibrary":
    "Rechercher films, séries, anime, paramètres et actions.",
  "search.subtitleWithQuery": "Résultats pour « {{query}} »",
  "search.statusLoading": "Recherche de « {{query}} »…",
  "search.statusResultOne": "1 résultat pour « {{query}} »",
  "search.statusResultOther": "{{count}} résultats pour « {{query}} »",
  "search.statusNoResults": "Aucun résultat pour « {{query}} »",
  "search.tabAll": "Tout",
  "search.tabLibrary": "Dans la bibliothèque",
  "search.inLibrary": "Dans la bibliothèque",
  "search.actionsAndSettings": "Actions et paramètres",
  "search.alreadyInCollection": "déjà dans votre collection",
  "search.resultCountOne": "1 résultat",
  "search.resultCountOther": "{{count}} résultats",
  "search.monitored": "Surveillé",
  "search.unmonitored": "Non surveillé",
  "search.view": "Voir",
  "search.viewAll": "Tout voir",
  "search.add": "Ajouter",
  "search.addToAnotherLibrary": "Ajouter à une autre bibliothèque",
  "search.requestForAnotherLibrary": "Demander pour une autre bibliothèque",
  "search.chooseLibraryToView":
    "Choisir la bibliothèque dans laquelle afficher {{name}}",
  "search.footerTip":
    "Introuvable ? Essayez un autre terme ou vérifiez vos indexeurs.",
  "search.searchTips": "Conseils de recherche",
  "search.tipTitles":
    "Recherchez par film, série, anime, catalogue, section de paramètres ou action.",
  "search.tipTitlesNoLibrary":
    "Recherchez par film, série, anime, section de paramètres ou action.",
  "search.tipTabs":
    "Utilisez les onglets pour limiter les résultats à votre bibliothèque, à la navigation ou à un type de catalogue.",
  "search.tipTabsNoLibrary":
    "Utilisez les onglets pour limiter les résultats à la navigation ou à un type de catalogue.",
  "search.tipIndexers":
    "Utilisez un terme plus large avant de vérifier les indexeurs pour les titres absents des métadonnées.",
  "search.noMatchesFor": "Aucun résultat pour « {{query}} »",
  "search.emptyHint":
    "Essayez un autre film, une série, un anime, un catalogue, une section de paramètres ou une action.",
  "search.emptyHintNoLibrary":
    "Essayez un autre film, une série, un anime, une section de paramètres ou une action.",
  "search.minimumQueryTitle": "Continuez à saisir",
  "search.minimumQueryHint":
    "Saisissez au moins 2 caractères pour rechercher dans votre bibliothèque et les métadonnées.",
  "search.minimumQueryHintNoLibrary":
    "Saisissez au moins 2 caractères pour rechercher les métadonnées.",
  "search.noCatalogMatches": "Aucune correspondance dans le catalogue géré.",
  "search.noMetadataMatches":
    "Aucune correspondance de métadonnées dans cette section.",
  "search.alreadyCataloged": "Déjà dans le catalogue",
  "search.cataloged": "Catalogué",
  "search.unavailable": "Indisponible",
  "search.configureAdd": "Configurer les options d'ajout",
  "search.request": "Demander",
  "search.requesting": "Demande en cours…",
  "search.addConfigLibrary": "Bibliothèque",
  "search.addConfigQualityProfile": "Profil de qualité",
  "search.addConfigRootFolder": "Dossier racine",
  "search.addConfigSeasonFolder": "Dossier de saison",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "Aucune date de sortie n'est encore connue. Les recherches automatiques attendent qu'il y en ait une.",
  "search.addConfigMonitorType": "Type de surveillance",
  "search.addConfigNoQualityProfiles": "Aucun profil de qualité configuré.",
  "search.seasonFolder.enabled": "Activé",
  "search.seasonFolder.disabled": "Désactivé",
  "search.monitorType.monitored": "Surveillé",
  "search.monitorType.unmonitored": "Non surveillé",
  "search.monitorType.futureEpisodes": "Épisodes futurs",
  "search.monitorType.missingAndFutureEpisodes": "Épisodes manquants + futurs",
  "search.monitorType.allEpisodes": "Tous les épisodes",
  "search.monitorType.firstSeason": "Première saison",
  "search.monitorType.pilot": "Épisode pilote",
  "search.monitorType.allSeasonPilots": "Premier épisode de chaque saison",
  "search.monitorType.none": "Aucun",
  "search.monitorType.advanced": "Avancé",
  "monitorSelection.seasons": "Saisons",
  "monitorSelection.seriesMovies": "Films de série",
  "monitorSelection.specials": "Spéciaux",
  "monitorSelection.season": "Saison {{number}}",
  "monitorSelection.seasonNamed": "Saison {{number}} : {{name}}",
  "monitorSelection.selectAll": "Tout sélectionner",
  "monitorSelection.clear": "Effacer",
  "monitorSelection.retry": "Réessayer",
  "monitorSelection.loading": "Chargement des saisons…",
  "monitorSelection.loadFailed":
    "Impossible de charger les saisons de ce titre.",
  "monitorSelection.noSeasons": "Aucune saison n'a été renvoyée pour ce titre.",
  "monitorSelection.unavailable":
    "La surveillance avancée nécessite une correspondance TVDB, que ce résultat n'a pas.",
  "monitorSelection.emptyHint":
    "Choisissez au moins une saison ou un film de série.",
  "monitorSelection.summaryPrefix": "Demandé : {{selection}}",
  "monitorSelection.summaryMovies": "Films : {{movies}}",
  "search.adding": "Ajout en cours…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Séries",
  "search.facetAnime": "Animé",
  "search.metadataSearch": "Recherche de métadonnées",

  "toast.catalogAdded": "Ajouté au catalogue",
  "toast.catalogAddedAutoSearch":
    "Recherche automatique mise en file d’attente.",
  "toast.releaseGrabbed": "Release récupérée",
  "toast.titleImported": "Titre importé",
  "toast.viewInCatalog": "Voir dans le catalogue",
  "toast.viewInActivity": "Voir dans l’activité",

  "label.back": "Retour",
  "label.close": "Fermer",
  "label.copy": "Copier",
  "label.copied": "Copié",
  "label.dismiss": "Fermer",
  "pwa.offline":
    "Vous êtes hors ligne. Certaines fonctionnalités peuvent être indisponibles.",
  "pwa.installApp": "Installer Scryer",
  "pwa.iosInstallHint":
    "Appuyez sur le bouton de partage et sélectionnez « Ajouter à l'écran d'accueil » pour installer.",
  "smgUpgrade.deprecatedTitle": "Mise à jour de Scryer recommandée",
  "smgUpgrade.deprecatedBody":
    "Cette version de Scryer approche de la fin de sa prise en charge. Mettez à niveau prochainement pour continuer à utiliser Scryer.",
  "smgUpgrade.blockedTitle": "Mise à jour de Scryer requise",
  "smgUpgrade.blockedBody":
    "Cette version de Scryer n'est plus prise en charge. Mettez à niveau maintenant pour continuer à utiliser Scryer.",
  "smgUpgrade.minimumVersion": "Version minimale prise en charge : {{version}}",
  "smgUpgrade.deadline": "Fin de la prise en charge : {{date}}",
  "smgUpdate.title": "Mise à jour de Scryer disponible",
  "smgUpdate.body":
    "Vous utilisez la version {{current}}. La plus récente est {{latest}}.",
  "smgUpdate.releaseNotes": "Notes de version",
  "title.addAndQueue": "Ajouter et mettre en file",
  "title.addToCatalog": "Ajouter au catalogue",
  "title.name": "Nom du titre",
  "title.namePlaceholder": "Rechercher sur TVDB par titre",
  "title.facet": "Type",
  "title.manageMovies": "Gérer les films",
  "title.manageSeries": "Gérer les séries",
  "title.manageAnime": "Gérer les anime",
  "title.monitored": "Surveillé",
  "title.unmonitored": "Non surveillé",
  "title.ended": "Terminé",
  "title.continuing": "En production",
  "title.upcoming": "À venir",
  "title.backToFacet": "Retour à {{facet}}",
  "title.notFound": "Titre introuvable.",
  "title.noPoster": "Pas d'affiche",
  "title.addedAt": "Ajouté le {{date}}",
  "title.monitorAction": "Surveiller",
  "title.unmonitorAction": "Ne plus surveiller",
  "title.renameAction": "Renommer",
  "title.moveAction": "Déplacer",
  "title.filterPlaceholder": "Filtrer les titres gérés",
  "title.loading": "Aucune donnée chargée",
  "title.noManaged": "Aucun titre trouvé pour cette section.",
  "title.statusTemplate": "{{count}} titre(s) chargé(s).",
  "title.contextPanelTitle": "Détails du titre",
  "title.contextTitleList": "Liste des titres",
  "title.contextListDisclosure": "Liste",
  "title.showTitleList": "Afficher la liste",
  "title.sortBy": "Trier par",
  "title.sortAscending": "Croissant",
  "title.sortDescending": "Décroissant",
  "title.sameFilmAsSeriesMovie":
    "Également suivi comme film de série de {{titles}}.",
  "title.sameFilmAsMovieTitle": "Également suivi comme film : {{titles}}.",
  "title.sameFilmBeforeAdd": "Déjà suivi comme film de série de {{titles}}.",
  "title.sameFilmMarker": "Également suivi comme film",
  "title.hideTitleList": "Masquer la liste",
  "title.contextForYouTitle": "Recommandé depuis votre bibliothèque",
  "title.contextForYouTop": "Meilleurs",
  "title.contextPopular": "Populaires",
  "title.contextForYouTopMoviesThisWeek": "Films phares de la semaine",
  "title.contextForYouTopSeriesThisWeek": "Séries phares de la semaine",
  "title.contextForYouTopAnimeThisWeek": "Anime phares de la semaine",
  "title.contextForYouGenre": "Parce que vous aimez {{genre}}",
  "title.contextForYouTag": "Parce que vous aimez {{tag}}",
  "title.contextForYouAcclaimed": "Acclamés - absents de votre bibliothèque",
  "title.contextForYouCompleteCollection": "Compléter la collection",
  "title.contextForYouReasonTop":
    "Forte correspondance avec votre bibliothèque",
  "title.contextForYouReasonWeekly":
    "Signal hebdomadaire de votre bibliothèque",
  "title.contextForYouReasonGenre": "Correspond à votre rayon {{genre}}",
  "title.contextForYouReasonTag": "Correspond à votre rayon {{tag}}",
  "title.contextForYouReasonAcclaimed":
    "Très bien noté et absent de votre bibliothèque",
  "title.contextForYouReasonCollection":
    "Fait partie d'une collection que vous possédez",
  "title.contextForYouEmptyTitle": "Pas encore de recommandations",
  "title.contextForYouEmptyBody":
    "Ajoutez ou analysez des titres pour créer cette vue de bibliothèque.",
  "title.topBilledCast": "Tête d'affiche",
  "title.dubCast": "Voix de doublage",
  "title.dubCastLanguage": "Langue",
  "title.contextMoreLikeThis": "Titres similaires",
  "title.contextBlockedReleases": "Releases bloquées",
  "title.clearBlockedRelease": "Retirer {{releaseName}} de la liste de blocage",
  "title.clearBlockedReleaseHint":
    "Retirer cette release de la liste de blocage afin qu'elle puisse de nouveau être récupérée",
  "title.markedBadFile": "Marqué comme défectueux",
  "title.badFileEntry": "Fichier défectueux ({{size}})",
  "title.unmarkBadFile": "Ne plus marquer {{releaseName}} comme défectueux",
  "title.unmarkBadFileAction": "Ne plus marquer comme défectueux",
  "title.unmarkBadFileHint":
    "Retirer la marque de ce fichier afin que le même contenu puisse être importé de nouveau.",
  "title.contextAdded": "Ajouté",
  "title.columns": "Colonnes",
  "title.toggleColumns": "Afficher/masquer des colonnes",
  "title.table.groupCore": "Essentiel",
  "title.table.groupRatings": "Notes",
  "title.table.groupMedia": "Média",
  "title.table.groupOperational": "Fonctionnement",
  "title.table.facet": "Type",
  "title.table.library": "Bibliothèque",
  "title.table.monitored": "Surveillé",
  "title.table.qualityTier": "Qualité",
  "title.table.profile": "Profil",
  "title.table.episodes": "Épisodes",
  "title.table.year": "Année",
  "title.table.runtime": "Durée",
  "title.table.avgRuntime": "Durée moyenne",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} épisodes",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} épisodes (total : {{total}})",
  "title.table.status": "État",
  "title.table.root": "Racine",
  "title.table.popularity": "Popularité",
  "title.table.resolution": "Résolution",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Codec audio",
  "title.table.size": "Taille",
  "title.viewModeToggle": "Mode d'affichage",
  "title.viewModeCompact": "Compacte",
  "title.viewModePosterTable": "Liste",
  "title.viewModePoster": "Vue affiche",
  "title.viewModeGraph": "Vue graphe",
  "libraryGraph.regionLabel": "Graphe de la bibliothèque",
  "libraryGraph.resetView": "Ajuster le graphe",
  "libraryGraph.clustersLabel": "Groupes",
  "libraryGraph.clusterAroundTitle": "Autour de {{title}}",
  "libraryGraph.unplaced": "Titres non classés",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}} titres)",
  "libraryGraph.linkedBy": "Liés par",
  "libraryGraph.empty":
    "Aucun titre de cette vue ne figure encore dans le graphe de la bibliothèque.",
  "libraryGraph.edgeKind.semantic": "Similaire",
  "libraryGraph.edgeKind.sequel": "Suite",
  "libraryGraph.edgeKind.prequel": "Préquelle",
  "libraryGraph.edgeKind.coWatch": "Souvent regardés ensemble",
  "libraryGraph.edgeKind.relation": "Apparenté",
  "libraryGraph.edgeKind.affinity": "Intérêt commun : {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Intérêt commun",
  "libraryGraph.edgeKind.other": "Lié",
  "libraryGraph.edgeKind.recommendation": "Recommandé",
  "libraryGraph.notBuilt":
    "Le graphe de la bibliothèque n'a pas encore été construit.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "Ce titre ne peut pas être exploré davantage.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "Ce titre ne correspond pas au type de média de cette bibliothèque et ne peut pas être exploré ici.",
  "libraryGraph.moreLikeThisEmpty": "Aucun titre similaire pour l'instant.",
  "libraryGraph.backToOverview": "Retour à la vue d'ensemble",
  "libraryGraph.findingMoreLikeThis": "Recherche de titres similaires…",
  "libraryGraph.reason.recommendedBy": "Recommandé sur {{sources}}",
  "libraryGraph.reason.similarOn": "Similaire sur {{sources}}",
  "libraryGraph.reason.shares": "En commun : {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Groupes de recommandations",
  "libraryGraph.notInLibrary": "Absent de votre bibliothèque",
  "libraryGraph.inLibrary": "Dans votre bibliothèque",
  "libraryGraph.focusedOutsideLibrary":
    "{{title}}, absent de votre bibliothèque",
  "libraryGraph.trailLabel": "Exploré",
  "libraryGraph.canvasLabel":
    "Graphe de la bibliothèque. Utilisez les flèches pour passer d'un titre à l'autre dans un groupe et Entrée pour en ouvrir un.",
  "title.bulkSelectionCount": "{{count}} sélectionné(s)",
  "title.bulkSelectionPanelTitle": "Sélection groupée",
  "title.bulkEditTitle": "Modifier les titres sélectionnés",
  "title.bulkEditDescription":
    "Appliquer des modifications aux {{count}} titres sélectionnés.",
  "title.bulkDeleteTitle": "Supprimer les titres sélectionnés",
  "title.bulkDeleteDescription":
    "Retirer du catalogue les {{count}} titres sélectionnés.",
  "title.bulkRenameTitle": "Renommer les titres sélectionnés",
  "title.bulkRenameDescription":
    "Prévisualiser et appliquer les renommages des {{count}} titres sélectionnés.",
  "title.selectTitle": "Sélectionner {{name}}",
  "title.selectAllTitles": "Sélectionner tous les titres visibles",
  "title.seasonMonitored": "Saison surveillée",
  "title.episodeMonitored": "Épisode surveillé",
  "title.seriesMovieMonitored": "Film de série surveillé",
  "title.deleteFilesOnDisk": "Supprimer les fichiers sur le disque",
  "title.seasonsAndEpisodes": "Saisons et épisodes",
  "title.noTrackedSeasons":
    "Aucune saison n'est encore suivie pour cette série.",
  "title.fetchingData": "Récupération des données",
  "title.files": "Fichiers",
  "title.noFilesTracked": "Aucun fichier suivi.",
  "title.noFilesTrackedHint":
    "Lancez une analyse de la bibliothèque pour détecter les fichiers sur le disque.",
  "title.configureRootFoldersHint":
    "Configurez vos dossiers racine de données dans les paramètres de cette section avant d’analyser cette bibliothèque.",
  "title.invalidRootFoldersTitle":
    "Un ou plusieurs dossiers racines ne sont pas valides.",
  "title.invalidRootFoldersHint":
    "Corrigez les dossiers racines de données configurés dans les paramètres du type avant de lancer une analyse de bibliothèque.",
  "title.configureRootFoldersButton": "Configurer les dossiers racine",
  "title.descriptionUnavailable": "Aucune description disponible.",
  "title.canon": "Canon",
  "title.mixed": "Mixte",
  "title.specials": "Épisodes spéciaux",
  "title.seasonNumber": "Saison {{number}}",
  "title.episodeRange": "Épisodes {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} épisode",
  "title.episodeCountOther": "{{count}} épisodes",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} releases · {{indexerCount}} indexeurs interrogés",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} releases · {{done}}/{{total}} indexeurs",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} releases · {{searched}}/{{total}} indexeurs interrogés",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} indexeur(s) en échec : {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} indexeur(s) ignoré(s) : {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} indexeur(s) interrogé(s) en partie, au-delà de leur budget de requêtes : {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}} : peut être interrogé de nouveau dans {{seconds}} s",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "{{count}} release(s) Usenet masquée(s), aucun client de téléchargement Usenet activé : {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "{{count}} release(s) torrent masquée(s), aucun client de téléchargement torrent activé : {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "{{count}} release(s) en téléchargement direct masquée(s), aucun client de téléchargement HTTP activé : {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "{{count}} release(s) Usenet masquée(s), le plugin d'un client de téléchargement activé n'est pas chargé : {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "{{count}} release(s) torrent masquée(s), le plugin d'un client de téléchargement activé n'est pas chargé : {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "{{count}} release(s) en téléchargement direct masquée(s), le plugin d'un client de téléchargement activé n'est pas chargé : {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "{{count}} release(s) masquée(s), aucun client de téléchargement activé ne les accepte : {{names}}",
  "title.noReleasesFound": "Aucune publication trouvée pour {{name}}.",
  "title.searchNeedsDownloadClientTitle":
    "La recherche nécessite un client de téléchargement",
  "title.searchNeedsDownloadClientDescription":
    "Configurez au moins un client de téléchargement avant d'utiliser la recherche ou la recherche interactive depuis cette page de titre.",
  "title.searchNeedsDownloadClientAction":
    "Ouvrir les clients de téléchargement",
  "title.qualityProfile": "Profil de qualité",
  "title.rootFolder": "Dossier racine",
  "title.catalogFilters.allRootFolders": "Tous les dossiers racines",
  "title.catalogFilters.selectedCount": "{{count}} sélectionné(s)",
  "title.catalogFilters.minimumYear": "Année de sortie minimale",
  "title.catalogFilters.maximumYear": "Année de sortie maximale",
  "title.catalogFilters.loadError":
    "Les options de filtre n'ont pas pu être actualisées.",
  "title.catalogFilters.retry": "Recharger les options de filtre",
  "title.defaultRootFolder": "Par défaut ({{path}})",
  "title.inheritDefault": "Hériter du défaut",
  "title.inheritQualityProfile": "Hériter ({{name}})",
  "title.monitoredSection": "{{facet}} surveillé(s)",
  "title.searchReleasesAction": "Rechercher des releases",
  "title.queueLatest": "Récupérer le dernier",
  "search.addConfigRequiredAudio": "Langue audio requise",
  "search.addConfigPreferredAudio": "Langue audio préférée",
  "search.addConfigAudioChoose": "Choisir des langues",
  "search.addConfigAudioRequireNone": "N'en exiger aucune",
  "search.addConfigInheritLibrary": "Hériter de la bibliothèque",
  "title.preferredAudioLanguages": "Langues audio préférées",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer ne reconnaît pas cette langue audio.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Les sauvegardes automatiques nécessitent une clé de sauvegarde.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "La clé des sauvegardes automatiques ne peut pas être effacée tant que les sauvegardes automatiques sont activées. Désactivez d'abord les sauvegardes automatiques.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "La clé de sauvegarde automatique ne peut pas être remplacée et effacée dans la même requête.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "La clé de sauvegarde automatique doit comporter au moins 8 caractères autres que des espaces.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "Le chemin de sauvegarde doit être un répertoire.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "Le chemin de sauvegarde n'est pas accessible en écriture.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Impossible de retirer ce profil de qualité, car il s'agit du profil par défaut global.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Impossible de retirer ce profil de qualité, car une bibliothèque l'autorise pour les demandes.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Impossible de retirer ce profil de qualité, car une bibliothèque l'utilise.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Impossible de retirer ce profil de qualité, car il s'agit du profil configuré pour un type de média.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Impossible de retirer ce profil de qualité, car des demandes de médias en attente l'utilisent.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Impossible de retirer ce profil de qualité, car des titres l'utilisent.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Impossible d'enregistrer et de réinitialiser les proxys de confiance en même temps.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Les colonnes de la vue du catalogue doivent correspondre à la classe d'appareil et au type enregistrés.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "Le paquet de certificats de confiance ne contenait aucun certificat X.509 lisible.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Modifiez le mot de passe administrateur par défaut avant d'activer la connexion par formulaire.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Configurez une connexion d'administrateur complet activée avant d'activer la connexion par formulaire.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Le plafond de portée par cycle de convergence doit être d'au moins 1.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Ce type de média n'a pas de bibliothèque par défaut.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "La disponibilité par défaut des films doit être announced, in_cinemas ou released.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "L'identifiant du profil de délai est requis.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "Un profil de délai désigne une bibliothèque inconnue.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Le profil de délai est introuvable.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Chaque entrée de routage des clients de téléchargement doit indiquer un client de téléchargement.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Chaque entrée de certificat de confiance doit contenir exactement un certificat X.509.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Impossible de créer le répertoire de sauvegarde.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Impossible d'analyser le contenu PEM final du certificat de confiance.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Impossible d'analyser le bloc PEM du certificat de confiance.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Impossible de supprimer la sonde du chemin de sauvegarde.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "La connexion par formulaire ne peut pas être désactivée tant que SCRYER_DISABLE_DEFAULT_ADMIN vaut true, car le fonctionnement sans connexion utilise le compte administrateur par défaut ; retirez d'abord ce paramètre et redémarrez.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "La durée de conservation de l'historique doit être d'au moins 1 jour.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "La taille maximale du cache d'images doit être d'au moins 1 Mio.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Chaque entrée de routage des indexeurs doit indiquer un indexeur.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "La langue doit être un code de langue d'au plus 16 lettres, chiffres ou traits d'union.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "Vous n'avez pas accès à cette bibliothèque.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "La bibliothèque est introuvable.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "La limite est requise et doit être supérieure à zéro.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "Au moins une modification de paramètre multimédia est requise.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "La langue des métadonnées doit être l'une des suivantes : eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces ou rus.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "« Surveiller les spéciaux et OVA » n'est disponible que pour les bibliothèques d'anime.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Les paramètres du tableau des films ne peuvent pas inclure la colonne des épisodes.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Les paramètres de disponibilité des films nécessitent une bibliothèque de films.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Les paramètres de disponibilité des films nécessitent la portée movie.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "Le marché de sortie des films doit être un code pays ISO-3166 à deux lettres.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "L'interpréteur doit être un chemin absolu ou un nom de commande sans séparateur de chemin.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "La couleur doit être une couleur hexadécimale #RRGGBB.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "La longueur minimale du mot de passe doit être d'au moins 8.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "Le groupe des permissions n'est pas valide : son identifiant de groupe numérique est hors limites.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Choisissez une persona lorsque ce paramètre n'hérite pas du global.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "« Écrire .plexmatch à l'importation » n'est disponible que pour les séries et les anime.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "« Écrire .plexmatch à l'importation » n'est disponible que pour les bibliothèques de séries et d'anime.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED":
    "Un profil de qualité est requis.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Choisissez un profil de qualité lorsque ce paramètre n'hérite pas du global.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Deux identifiants de profil de qualité ne diffèrent que par la casse.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Cet identifiant de profil de qualité est ambigu, car des identifiants de profil ne diffèrent que par la casse.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "L'identifiant du profil de qualité est requis.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Le profil de qualité est introuvable.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "Le profil de qualité est inconnu.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "Le chemin de la corbeille n'est pas sûr ou chevauche des médias gérés.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "La durée de conservation de la corbeille doit être comprise entre 1 et 3650 jours.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "Un profil de qualité de demande est inconnu.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "Le filet de sécurité de reconvergence ne peut pas être négatif.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Le chemin du dossier racine est requis.",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "Au moins un dossier racine est requis.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Les dossiers de saison ne sont valables que pour les bibliothèques de séries et d'anime.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Les modèles de dossiers de saison ne sont pris en charge que pour les séries et les anime.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "La durée de session doit être comprise entre 1 et 365 jours.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "Cette valeur de paramètre n'est pas valide. Un masque de permissions accepte un nombre octal de 3 ou 4 chiffres.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "La source est requise.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Les pourcentages de score minimal des sous-titres doivent être compris entre 0 et 100.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "L'intervalle de recherche des sous-titres doit être d'au moins 1 heure.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "Le décalage maximal de synchronisation des sous-titres ne peut pas être négatif.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Les pourcentages de seuil de synchronisation des sous-titres doivent être compris entre 0 et 100.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "L'ordre des colonnes du tableau doit être supérieur ou égal à 0.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "Une colonne de tableau n'est pas prise en charge.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "L'actualisation du cache des images de titres est déjà en cours.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "Le paquet de certificats de confiance doit contenir des certificats X.509 encodés en PEM.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "Le paquet de certificats de confiance ne peut contenir que des blocs PEM de certificats X.509.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "Au moins un type de média doit rester visible.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "Au moins un type de média doit rester activé.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "Ce type de média est désactivé pour cette instance.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "Les paramètres de colonnes d'un tableau listent plusieurs fois la même colonne.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "Vous n'avez pas l'autorisation de voir les profils de qualité.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "Vous n'avez pas l'autorisation de voir les paramètres de la corbeille.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "Vous n'avez pas l'autorisation de voir les paramètres de vérification.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "Le plugin d'archives ne prend pas en charge ce format d'archive de sous-titres.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "La sortie du plugin d'archives est sortie de la racine de sortie.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "L'archive de sous-titres ne contenait aucun fichier de sous-titres pris en charge.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "Fichier trop petit pour calculer l'empreinte de fichier des sous-titres.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND":
    "Le fichier multimédia est introuvable.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "Aucun fournisseur de sous-titres activé n'est configuré.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Le fichier annexe de sous-titres ne doit pas être un lien symbolique.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "L'archive de sous-titres contient trop de fichiers.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "L'archive de sous-titres contient plusieurs fichiers de sous-titres de même rang.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Les artefacts de sous-titres contiennent trop de fichiers.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "L'artefact de sous-titres dépasse les limites d'imbrication ou d'entrée.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "L'artefact de sous-titres décompressé dépasse la limite de 128 Mio.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Format d'artefact de sous-titres non pris en charge.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Format de sous-titres non pris en charge.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Code de langue des sous-titres non valide.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Aucun plugin de sous-titres installé ne prend en charge ce type de fournisseur.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "Au moins un champ de configuration du fournisseur de sous-titres doit être fourni.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Les paramètres du fournisseur de sous-titres doivent être un objet JSON valide.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "Le nom de la configuration du fournisseur de sous-titres ne doit pas être vide.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "La configuration du fournisseur de sous-titres est introuvable.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Ce fournisseur de sous-titres n'est pas configuré.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Le type de fournisseur de sous-titres ne doit pas être vide.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "Le fichier annexe de sous-titres a changé pendant l'analyse de son contenu.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Le fichier annexe de sous-titres dépasse la limite de taille pour l'analyse de contenu.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Le fichier annexe de sous-titres doit être un fichier ordinaire.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "Le titre est introuvable.",
  "error.reason.TITLE_NOT_FOUND": "Le titre est introuvable.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "La recherche du cycle de vie nécessite un reçu accepté pour l'exécution de sa tâche d'acquisition.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "Le nettoyage manuel nécessite un titre et un type.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "Le téléchargement attend la réconciliation d'une nouvelle tentative.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "L'association du téléchargement a changé pendant la nouvelle tentative ; une réconciliation est requise.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "Ce téléchargement n'a pas encore d'identité stable ; ses sources restent retenues.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "La nouvelle tentative de téléchargement ne possède plus cette tâche.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "L'envoi du téléchargement est introuvable.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "L'importation est introuvable.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "L'importation a changé pendant la demande de libération ; actualisez la file d'attente.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "Le téléchargement de la nouvelle tentative d'importation est introuvable.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "Ce téléchargement est encore en cours d'importation ; libérez ses sources une fois l'importation terminée.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Une autre importation de ce téléchargement retient ses sources ; actualisez la file d'attente.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND": "L'opération est introuvable.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "La nouvelle tentative avec mot de passe attend une réconciliation ; l'association est conservée.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "La réponse de la nouvelle tentative appartient à un autre téléchargement ; une réconciliation est requise.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "La réponse de la nouvelle tentative contredit la progression observée ; une réconciliation est requise.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "Le nettoyage des sources possède déjà ce téléchargement.",
  "error.ruleUnknownInputPath":
    "Chemin d'entrée de règle inconnu : {{path}}. Choisissez un champ documenté.",
  "error.ruleDynamicInputPath":
    "Ce chemin d'entrée de règle ne peut pas être résolu statiquement : {{path}}. Nommez directement le champ.",
  "error.rulePackageRequired":
    "La règle doit déclarer le package qui lui est attribué.",
  "error.ruleInputImportUnsupported":
    "Référencez directement input dans la règle au lieu de l'importer sous un autre nom.",
  "error.ruleActionValueNotLiteral":
    "Attribuez à cette tête un littéral simple : une chaîne entre guillemets, un nombre entier pour set_lease_days, ou une liste de chaînes entre guillemets pour les têtes d'étiquettes et de langues audio.",
  "error.ruleActionValueInvalid":
    "La valeur de cette tête n'est pas valide : un nom ne peut pas être vide, les étiquettes doivent être des libellés d'étiquette valides, un bail va de 0 à 3650 jours, et les valeurs de surveillance et de langue doivent faire partie de celles que propose Scryer.",
  "error.ruleActionUnknownQualityProfile":
    "Aucun profil de qualité ne porte ce nom ; la règle ne peut donc pas l'appliquer.",
  "error.ruleActionUndefinedTag":
    "Cette étiquette n'est pas définie dans Paramètres › Étiquettes ; elle est donc ignorée lorsque la règle s'applique.",
  "settings.regoSnippet.shapeRequest":
    "Définir le bail qu'écrit une approbation lorsqu'une condition est remplie.",
  "settings.regoSnippet.tagRequest":
    "Étiqueter le titre demandé lorsqu'une condition est remplie.",
  "error.ruleHostHelperRedefined":
    "days_since est fourni par Scryer et ne peut pas être redéfini. Donnez un autre nom à votre propre fonction auxiliaire.",
  "error.ruleUnreferencedRule":
    "Cette règle n'est pas une action et rien d'autre dans la source ne l'utilise. Vérifiez l'orthographe si elle devait être une action.",
  "error.ruleMatchRequired":
    "Définissez une règle booléenne match pour ce filtre de cycle de vie.",
  "error.ruleVoteRequired":
    "Définissez un vote (approve, deny ou manual), une valeur qui façonne l'approbation, ou add_tags pour cette règle de demande.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Choisissez une action ou une séquence d'actions, pas les deux.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Choisissez une action ou une séquence d'actions.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Utilisez une entrée de séquence d'actions pour créer une séquence.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "La version du schéma de la séquence d'actions ne peut pas être négative.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "Une étape d'arrêt de surveillance n'accepte que l'option des descendants.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Indiquez si l'étape d'arrêt de surveillance inclut les descendants.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "Une étape de profil de qualité n'accepte qu'un profil cible.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Choisissez un profil de qualité cible pour l'étape.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "Une étape de recherche n'accepte qu'une condition de recherche.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Choisissez une condition de recherche pour l'étape.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "Une étape d'étiquetage n'accepte que des étiquettes.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED":
    "Choisissez des étiquettes pour l'étape.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "Cette étape d'action n'accepte pas de paramètres.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Choisissez une durée de bail d'aperçu ou un bail illimité, pas les deux.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Choisissez une disponibilité annoncé, au cinéma ou sorti.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "La disponibilité minimale ne peut être définie que pour un film.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Les dossiers de saison ne peuvent être définis que pour les séries ou les anime.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "La numérotation des releases ne peut être définie que pour les séries ou les anime.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "La numérotation de la bibliothèque ne peut être définie que pour les séries ou les anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "La surveillance avancée ne peut être définie que pour les séries ou les anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Choisissez au moins une saison ou un film de série pour la surveillance avancée.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Utilisez la surveillance avancée pour choisir des saisons ou des films de série.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Choisissez une langue de métadonnées prise en charge.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Choisissez au plus 32 options de recherche.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Les alias de recherche doivent comporter entre 1 et 200 caractères, sans caractères de contrôle.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Choisissez une racine de bibliothèque configurée.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Choisissez une racine de la bibliothèque du titre.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "La bibliothèque du titre n'est pas disponible.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Choisissez une langue de recherche prise en charge.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "La configuration doit être du JSON valide.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "La configuration de notification doit être du JSON valide.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Activez la connexion par formulaire avant d'activer la connexion via le serveur multimédia.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Utilisez une session OAuth pour cette opération.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING":
    "Le répertoire n'existe pas.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "Le répertoire ne peut pas être lu.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "Le répertoire ne peut pas être ouvert.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "La définition de l'action de cycle de vie n'est pas valide.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "L'exemple de règle de demande n'est pas valide.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "La recherche automatique nécessite un titre et une saison facultative, sans filtres d'éléments recherchés.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Choisissez un chemin de répertoire absolu.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY":
    "Choisissez un répertoire.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer ne reconnaît pas la langue audio d'une route.",
  "lists.refusal.syncCapInvalid":
    "Le nombre maximal de titres par synchronisation doit être d'au moins 1.",
  "lists.refusal.disabled":
    "Cette liste est désactivée. Activez-la pour la synchroniser.",
  "lists.refusal.exclusionIdsRequired":
    "Une exclusion nécessite au moins un identifiant.",
  "lists.refusal.exclusionTitleRequired": "Une exclusion nécessite un titre.",
  "lists.refusal.accountRequired": "Choisissez un compte connecté.",
  "lists.refusal.accountReconnectRequired":
    "Reconnectez ce compte pour continuer à l'utiliser.",
  "lists.refusal.accountProviderMismatch":
    "Ce compte appartient à un autre fournisseur.",
  "lists.refusal.accountIdentityMissing":
    "Le fournisseur n'a pas indiqué à qui appartient ce compte. Connectez-vous à nouveau.",
  "lists.refusal.accountIdentityUnverified":
    "Le compte n'a pas pu être vérifié. Reconnectez-le.",
  "lists.refusal.accountLinkingUnsupported":
    "Ce fournisseur ne permet pas de connecter un compte.",
  "lists.refusal.accountLinkOriginInvalid":
    "La liaison de compte ne peut pas démarrer depuis cette adresse.",
  "lists.refusal.accountLinksTooMany":
    "Trop de connexions de compte attendent d'être finalisées. Finalisez-en une ou attendez qu'elle expire, puis connectez-vous à nouveau.",
  "lists.refusal.accountLinkResultInvalid":
    "La réponse du fournisseur n'était pas exploitable. Recommencez la connexion.",
  "lists.refusal.accountLinkIssuerInvalid":
    "La réponse ne provenait pas du fournisseur. Recommencez la connexion.",
  "lists.refusal.accountKeyUnsupported":
    "Les comptes de ce fournisseur ne se connectent pas avec une clé.",
  "lists.refusal.accountKeyRequired":
    "Ce fournisseur se connecte avec votre propre clé, et le plugin de fournisseur installé n'en demande pas. Un administrateur doit mettre à jour le plugin.",
  "lists.refusal.accountKeyInvalid":
    "Cela ne ressemble pas à une clé. Collez-la sur une seule ligne, sans espaces.",
  "lists.refusal.accountKeyRejected":
    "Le fournisseur n'a pas accepté cette clé. Vérifiez que vous l'avez copiée en entier, puis réessayez.",
  "lists.refusal.accountAuthUnavailable":
    "Les connexions de compte ne sont pas disponibles sur ce serveur.",
  "lists.refusal.accountAuthAccessDenied":
    "Le fournisseur n'a pas accordé l'accès. Connectez-vous à nouveau et approuvez la demande.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "Le fournisseur n'a pas accepté l'approbation. Recommencez la connexion.",
  "lists.refusal.accountAuthBusy":
    "Scryer traite trop de connexions de compte en ce moment. Réessayez dans un instant.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Le service de connexion de Scryer n'a pas pu confirmer ce serveur. Réessayez dans quelques minutes. Si le problème persiste, un administrateur doit vérifier que l'horloge du serveur est juste et qu'il peut accéder à Internet.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "L'application propre à ce serveur chez le fournisseur a une adresse de rappel qui ne correspond pas à l'adresse à laquelle Scryer est ouvert. Un administrateur doit la corriger dans les paramètres du fournisseur.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "La réponse du fournisseur n'était pas exploitable. Recommencez la connexion.",
  "lists.refusal.accountAuthInvalidRequest":
    "La demande de connexion n'était pas exploitable. Recommencez la connexion.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "Ce fournisseur n'est pas encore configuré pour les connexions de compte. Un administrateur doit terminer sa configuration.",
  "lists.refusal.accountAuthProviderRejected":
    "Le fournisseur a refusé la connexion. Recommencez la connexion.",
  "lists.refusal.accountAuthProviderUnavailable":
    "Le fournisseur ne répond pas pour le moment. Réessayez plus tard.",
  "lists.refusal.accountAuthRateLimited":
    "Le fournisseur a demandé à Scryer de ralentir. Patientez une minute, puis réessayez.",
  "lists.refusal.accountAuthReconnectRequired":
    "Le fournisseur n'accepte plus cette connexion. Recommencez la connexion.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Le service de connexion de Scryer ne répond pas pour le moment. Réessayez plus tard.",
  "lists.refusal.accountAuthTransportUnavailable":
    "Ce serveur n'a pas pu joindre le fournisseur. Vérifiez sa connexion Internet, puis réessayez.",
  "lists.refusal.accountAuthUnsupported":
    "Les comptes de ce fournisseur ne peuvent pas être connectés de cette façon.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "Ce fournisseur n'accepte pas d'application personnelle. Un administrateur doit la retirer des paramètres du fournisseur.",
  "lists.refusal.providerAppUnsupported":
    "Ce fournisseur n'accepte pas d'application personnelle.",
  "lists.refusal.providerAppRedirectInvalid":
    "L'URI de redirection n'est pas une URL valide.",
  "lists.refusal.providerAppIncomplete":
    "Une application de fournisseur nécessite un identifiant client, un secret lorsque le fournisseur l'exige, et une URI de rappel de compte valide.",
  "requests.requestedAudioLanguages": "Langues audio demandées",
  "requests.requestedRequiredAudio": "Requises : {{languages}}",
  "requests.requestedPreferredAudio": "Préférées : {{languages}}",
  "requests.requestedMonitorType": "Surveillance demandée",
  "requests.libraryDefaultProfile": "Valeur par défaut de la bibliothèque",
  "requests.updated": "Mise à jour",
  "requests.status.pending": "En attente",
  "requests.status.approved": "Approuvée",
  "requests.status.canceled": "Annulée",
  "status.requestApproved": "{{name}} approuvé.",
  "status.requestApprovedSearchFailed":
    "{{name}} approuvé, mais la recherche des éléments recherchés n'a pas été mise en file d'attente : {{error}}",
  "status.requestDismissed": "Demande ignorée pour {{name}}.",
  "status.requestUpdated": "Demande mise à jour pour {{name}}.",
  "status.requestCanceled": "Demande annulée pour {{name}}.",
  "title.requiredAudioLanguages": "Langues audio requises",
  "title.originalAudioLanguagePerTitle": "Langue d’origine (par titre)",
  "title.requiredAudioLanguagesFacetInfo":
    "Ces langues sont appliquées lors de la sélection des versions et de la validation de l'importation pour cette facette.",
  "title.fixMatchHeading": "Corriger la correspondance des métadonnées",
  "title.fixMatchAction": "Corriger la correspondance",
  "title.fixMatchDescriptionMovie":
    "Réparer la correspondance TVDB de ce film. Le titre local et le nommage du dossier restent inchangés.",
  "title.fixMatchDescriptionSeries":
    "Réparez la correspondance TVDB pour ce titre. Le titre local et le nom du dossier restent les mêmes.",
  "title.fixMatchDialogTitle": "Corriger la correspondance",
  "title.fixMatchDialogDescription":
    "Réparez la correspondance TVDB pour {{name}}. Le titre local et le nom du dossier restent les mêmes. Les séries et les anime reconstruiront les saisons et les épisodes en interne.",
  "title.fixMatchUnnamed": "ce titre",
  "title.fixMatchSearchPlaceholder": "Rechercher des titres TVDB",
  "title.fixMatchCurrentTvdbId": "ID TVDB actuel",
  "title.fixMatchCurrentTvdbNone": "aucun",
  "title.fixMatchSearching": "Recherche de métadonnées…",
  "title.fixMatchNoResults": "Aucune correspondance de métadonnées trouvée.",
  "title.fixMatchSelected": "Choisi",
  "title.fixMatchChoose": "Choisir",
  "title.fixMatchApplying": "Corriger le match…",
  "title.fixMatchApply": "Appliquer la correspondance",
  "title.fixMatchSearchFailed": "Échec de la recherche des métadonnées.",
  "title.fixMatchApplyFailed":
    "Échec de la correction de la correspondance du titre.",
  "title.changeFolderHeading": "Changer de dossier",
  "title.changeFolderDescription":
    "Corrigez quel dossier existant appartient à ce titre. Aucun fichier n'est déplacé.",
  "title.changeFolderAction": "Changer de dossier",
  "title.changeFolderDialogTitle": "Changer de dossier",
  "title.changeFolderDialogDescription":
    "Choisissez le dossier qui appartient à {{name}}. Scryer réattribue la propriété et réanalyse le dossier ; aucun fichier n'est déplacé.",
  "title.changeFolderLibrary": "Bibliothèque",
  "title.changeFolderCurrentFolder": "Dossier actuel",
  "title.changeFolderCurrentFolderUnknown":
    "Affiché dès que vous sélectionnez un dossier",
  "title.changeFolderCurrentRoot": "Racine actuelle",
  "title.changeFolderCurrentRootUnknown": "Inconnue",
  "title.changeFolderRootLabel": "Racine",
  "title.changeFolderRootScopeHelp":
    "Seuls les dossiers situés dans les racines de la bibliothèque de ce titre peuvent être sélectionnés.",
  "title.changeFolderNoRoots":
    "La bibliothèque de ce titre n'a aucune racine à parcourir.",
  "title.changeFolderBrowseLoading": "Chargement des dossiers…",
  "title.changeFolderBrowseEmpty": "Aucun sous-dossier ici.",
  "title.changeFolderBrowseFailed": "Impossible de lister les dossiers.",
  "title.changeFolderUp": "Remonter d'un niveau",
  "title.changeFolderOpen": "Ouvrir",
  "title.changeFolderSelectPrompt":
    "Sélectionnez un dossier pour prévisualiser le changement.",
  "title.changeFolderPreviewLoading": "Vérification du dossier sélectionné…",
  "title.changeFolderPreviewFailed":
    "Impossible de prévisualiser le changement de dossier.",
  "title.changeFolderSelectedFolder": "Dossier sélectionné",
  "title.changeFolderOwnershipUnowned": "Aucun titre ne possède ce dossier.",
  "title.changeFolderOwnershipThisTitle": "Ce titre possède déjà ce dossier.",
  "title.changeFolderOwnershipAnother": "{{name}} possède ce dossier.",
  "title.changeFolderNoOpHelp":
    "Rien ne sera soumis. Choisissez un autre dossier ou fermez cette fenêtre.",
  "title.changeFolderTrackedMediaCurrent":
    "Médias suivis dans le dossier actuel : {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Médias suivis dans le dossier sélectionné : {{count}}",
  "title.changeFolderNoFilesMoved":
    "Aucun fichier ne sera déplacé. Seules la correspondance de dossier et les associations de médias qui en découlent changent.",
  "title.changeFolderConflictHeading":
    "Ce dossier appartient déjà à un autre titre",
  "title.changeFolderChooseResolution":
    "Choisissez « Échanger les dossiers » ou « Reprendre le dossier » pour continuer.",
  "title.changeFolderSwapAction": "Échanger les dossiers",
  "title.changeFolderSwapExplanation":
    "{{owner}} prend le dossier actuel de ce titre et ce titre prend {{folder}}. Les deux titres sont réanalysés.",
  "title.changeFolderTakeOverAction": "Reprendre le dossier",
  "title.changeFolderTakeOverExplanation":
    "Ce titre prend {{folder}}. {{owner}} se retrouve sans dossier, devient non associé et doit être réparé dans Importations en attente.",
  "title.changeFolderConfirm": "Changer de dossier",
  "title.changeFolderApplying": "Changement de dossier…",
  "title.changeFolderApplyFailed":
    "Impossible de changer la correspondance de dossier.",
  "title.changeFolderOutcomeAssigned": "{{name}} possède désormais {{folder}}.",
  "title.changeFolderOutcomeSwapped":
    "{{name}} et {{other}} ont échangé leurs dossiers.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} possédait déjà ce dossier ; rien n'a changé.",
  "title.changeFolderDetachedMedia":
    "{{count}} associations de médias ont été détachées.",
  "title.changeFolderScanSummary":
    "Analyse : {{scanned}} analysés • {{matched}} associés • {{imported}} importés • {{unmatched}} sans correspondance",
  "title.changeFolderDisplacedNote":
    "{{name}} a perdu {{folder}} et n'est plus associé. Réparez-le dans Importations en attente, où il apparaît avec le motif « Propriété du dossier modifiée par l'utilisateur ».",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Propriété du dossier modifiée par l'utilisateur",
  "pendingImports.folderOwnershipChangedHelp":
    "Ce dossier a été attribué à un autre titre, ce titre n'en a donc plus. Ouvrez le titre et utilisez Changer de dossier pour le pointer vers le bon dossier, ou utilisez Ignorer pour masquer cet élément.",
  "pendingImports.ownershipConflictHelp":
    "Ce titre est attribué à {{folder}}. Déplacez-y les fichiers de ce dossier, ou supprimez le dossier en double, puis relancez l'analyse.",
  "pendingImports.bindEpisodes": "Associer des épisodes",
  "pendingImports.bindPreviewLoadFailed":
    "Impossible de charger l'aperçu de l'association",
  "pendingImports.bindFailed":
    "Impossible d'associer l'importation en attente.",
  "pendingImports.selectAtLeastOneEpisode": "Sélectionnez au moins un épisode.",
  "pendingImports.loadingEpisodeBindings":
    "Chargement des associations d'épisodes…",
  "pendingImports.parsedHints": "Indices analysés :",
  "pendingImports.parsedHintSeason": "saison {{season}}",
  "pendingImports.parsedHintEpisodes": "• épisodes {{episodes}}",
  "pendingImports.parsedHintAbsolute": "• absolu {{absolute}}",
  "pendingImports.useSuggested": "Utiliser la suggestion",
  "pendingImports.specials": "Spéciaux",
  "pendingImports.seasonNumber": "Saison {{number}}",
  "pendingImports.selectSeason": "Sélectionner une saison",
  "pendingImports.bindSelectedEpisodes": "Associer les épisodes sélectionnés",
  "pendingImports.episodeNumberLabel": "Épisode {{number}}",
  "pendingImports.title": "Importations en attente",
  "pendingImports.description":
    "Résolvez les éléments sur disque sans correspondance pour {{facet}} en sélectionnant la correspondance de métadonnées correcte.",
  "pendingImports.unresolvedCountOne": "1 non résolu",
  "pendingImports.unresolvedCountOther": "{{count}} non résolus",
  "pendingImports.loading": "Chargement des importations en attente…",
  "pendingImports.loadFailed":
    "Échec du chargement des importations en attente.",
  "pendingImports.empty": "Aucune importation en attente pour cette facette.",
  "pendingImports.path": "Chemin",
  "pendingImports.searchPlaceholder": "Rechercher des titres de métadonnées",
  "pendingImports.searchYearLabel": "Année",
  "pendingImports.searchYearPlaceholder": "Année",
  "pendingImports.searchYearClear": "Effacer l'année",
  "pendingImports.searchYearHint":
    "L'année provient de l'analyse. Effacez-la pour élargir la recherche lorsque l'année du nom de fichier est incorrecte.",
  "pendingImports.searching": "Recherche de métadonnées…",
  "pendingImports.searchFailed": "Échec de la recherche des métadonnées.",
  "pendingImports.searchRequestFailed":
    "La recherche de métadonnées a échoué : {{error}}",
  "pendingImports.noSearchResults":
    "Aucune correspondance de métadonnées trouvée.",
  "pendingImports.searchAction": "Rechercher et faire correspondre",
  "pendingImports.match": "Associer",
  "pendingImports.alreadyInLibrary": "Déjà dans cette bibliothèque",
  "pendingImports.attachToExistingTitle": "Rattacher à un titre existant",
  "pendingImports.attachSuccess":
    "Importation en attente rattachée à {{name}}.",
  "pendingImports.ignoredSection": "Importations ignorées",
  "pendingImports.ignore": "Ignorer",
  "pendingImports.ignoreConfirmTitle": "Ignorer l'importation ?",
  "pendingImports.selectItem": "Sélectionner {{name}}",
  "pendingImports.selectAll": "Sélectionner toutes les importations",
  "pendingImports.bulkIgnoreConfirmTitle":
    "Ignorer les importations sélectionnées ?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "Déplacer les {{count}} importations sélectionnées vers Importations ignorées ?",
  "pendingImports.bulkIgnoreResult":
    "{{ignored}} importations ignorées ; {{failed}} en échec.",
  "pendingImports.ignoreSuccess": "Importation ignorée pour {{name}}.",
  "pendingImports.ignoreFailed":
    "Impossible d'ignorer l'importation en attente.",
  "pendingImports.resolveSuccess":
    "Résolu en attente d'importation pour {{name}}.",
  "pendingImports.resolveFailed":
    "Échec de la résolution de l'importation en attente.",
  "pendingImports.prev": "Précédent",
  "pendingImports.next": "Suivant",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Bibliothèque :",
  "pendingImports.knownTitle": "Titre connu :",
  "pendingImports.reason.invalid_title_folder_ownership":
    "Le dossier du titre doit être récupéré",
  "pendingImports.invalidOwnershipHelp":
    "Ce titre revendique à tort une racine de bibliothèque ou son parent. Consultez la récupération des dossiers de titres dans Activité. Les fichiers d'origine sont conservés ; ne déplacez pas de fichiers dans la racine enregistrée.",
  "pendingImports.reason.title_already_owns_another_folder":
    "Le titre possède déjà un autre dossier",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "La recherche de métadonnées n'a pas pu déterminer l'identifiant externe de ce dossier ; la prochaine analyse réessaiera",
  "tvdb.searchResults": "Résultats de recherche TVDB",
  "tvdb.searchPrompt": "Recherchez sur TVDB en saisissant un titre ci-dessus.",
  "tvdb.searchByTvdb": "Rechercher sur TVDB",
  "nzb.searchResultsFor": "Résultats NZB pour {{name}}",
  "nzb.audioLanguagePreferred": "Langue préférée",
  "nzb.audioLanguagePreferredRank": "Langue préférée n° {{rank}}",
  "nzb.audioLanguageNotPreferred": "Aucune langue préférée",
  "nzb.audioLanguageOptionalHits": "+{{count}} facultatives",
  "nzb.audioLanguageHint":
    "Classement de cette publication selon les préférences de langue audio",
  "nzb.noResultsYet": "Aucun résultat pour le moment.",
  "nzb.currentFile": "Fichier actuel",
  "nzb.searchFailed": "La recherche de publications a échoué.",
  "nzb.queue": "File d'attente",
  "nzb.movieAvailabilityWarning":
    "La recherche automatique est en attente : {{reason}}",
  "nzb.queueAdditionalFile": "Ajouter comme fichier supplémentaire",
  "nzb.noConsideredResults":
    "Aucune version n'a satisfait le profil de qualité.",
  "nzb.showScoringLog": "Afficher le journal de scoring",
  "nzb.hideScoringLog": "Masquer le journal de scoring",
  "nzb.score": "Score",
  "nzb.recommended": "Recommandé",
  "nzb.size": "Taille",
  "nzb.scoringLog": "Journal de scoring",
  "nzb.total": "Total",
  "media.posterAlt": "Affiche de {{name}}",
  "activity.filterBarLabel": "Filtre de l'activité de téléchargement",
  "activity.import": "Importation",
  "activity.activity": "Activité",
  "media.posterCountdown.leavingToday": "Retrait aujourd'hui",
  "media.posterCountdown.leavingTomorrow": "Retrait demain",
  "media.posterCountdown.leavingInDays": "Retrait dans {{count}} jours",
  "media.posterCountdown.leavingInDays.one": "Retrait dans {{count}} jour",
  "activity.history": "Historique",
  "activity.importFilter.pending": "En attente",
  "activity.importFilter.blocked": "Bloquées",
  "activity.importFilter.failed": "En échec",
  "activity.activityFilter.downloading": "En téléchargement",
  "activity.activityFilter.queued": "En file d'attente",
  "activity.activityFilter.paused": "En pause",
  "activity.activityFilter.postProcessing": "Post-traitement",
  "activity.activityFilter.seeding": "En partage",
  "activity.activityFilter.warning": "Avertissement",
  "activity.historyFilter.all": "Tout",
  "activity.scryerSubmitted": "Envoyé par Scryer",
  "activity.selectAllImportItems":
    "Sélectionner tous les éléments d'importation",
  "activity.selectImportItem": "Sélectionner l'élément d'importation",
  "activity.selectedImportCount": "{{count}} sélectionné(s)",
  "activity.importEmpty": "Aucun élément d'importation.",
  "activity.activityEmpty": "Aucun téléchargement actif.",
  "activity.queueStale":
    "Les données de la file d'attente sont obsolètes ; affichage de la dernière actualisation réussie.",
  "queue.title": "Titre",
  "queue.client": "Client",
  "queue.status": "État",
  "queue.source": "Source",
  "queue.progress": "Progression",
  "queue.size": "Taille",
  "queue.state.queued": "En file d'attente",
  "queue.state.downloading": "Téléchargement",
  "queue.state.verifying": "Vérification",
  "queue.state.repairing": "Réparation",
  "queue.state.extracting": "Extraction",
  "queue.state.postProcessing": "Post-traitement",
  "queue.state.paused": "En pause",
  "queue.state.completed": "Terminé",
  "queue.state.importedSeeding": "Importé · En partage",
  "queue.state.importing": "Importation",
  "queue.state.importPending": "Importation en attente",
  "queue.state.waitingForDiskSpace": "En attente d'espace disque",
  "activity.refreshTimedOut": "L'actualisation a expiré",
  "activity.refreshBehind":
    "L'actualisation de la file d'attente n'a pas atteint la dernière mise à jour. Réessayez.",
  "activity.retry": "Réessayer",
  "activity.loadMore": "Charger plus",
  "activity.staleData":
    "Affichage du dernier résultat réussi. L'actualisation a échoué.",
  "activity.countUnknown":
    "Le nombre d'importations nécessitant une attention n'est pas encore disponible",
  "activity.runningJobs": "Tâches longues : {{count}}",
  "activity.countStale":
    "Le nombre d'importations nécessitant une attention n'est peut-être pas à jour",
  "queue.state.importBlocked": "Importation bloquée",
  "queue.state.warning": "Avertissement",
  "queue.state.failed": "Échoué",
  "queue.state.ignored": "Ignoré",
  "queue.state.unknown": "Inconnu",
  "queue.manualImport": "Importation manuelle",
  "queue.manualImporting": "Ajout à la file…",
  "queue.transfer.copying": "Copie",
  "queue.transfer.extracting": "Extraction",
  "queue.transfer.finalizing": "Finalisation",
  "queue.manualImportQueued": "Importation manuelle mise en file d'attente.",
  "queue.manualImportFailed": "Échec de l'importation manuelle.",
  "queue.manualImportMultipleEpisodes": "Plusieurs épisodes dans ce fichier",
  "queue.manualImportMultipleEpisodesLabel":
    "Attribuer plusieurs épisodes à ce fichier",
  "queue.manualImportApplySuggestions": "Appliquer les suggestions à tous",
  "queue.manualImportApplySuggestionsSelected":
    "Appliquer les suggestions à la sélection",
  "queue.manualImportSelectAll": "Tout sélectionner",
  "queue.manualImportSelectNone": "Ne rien sélectionner",
  "queue.manualImportSelectInvert": "Inverser la sélection",
  "queue.manualImportSelectMatching": "Sélectionner les correspondances",
  "queue.manualImportSelectMatchingLabel": "Le nom du fichier contient…",
  "queue.manualImportSelectedCount": "{{count}} sélectionné(s)",
  "queue.manualImportSkipSelected": "Ignorer la sélection",
  "queue.manualImportAssignSelected": "Attribuer une cible à la sélection…",
  "queue.manualImportVerdict.UPGRADE": "Amélioration",
  "queue.manualImportVerdict.EQUAL": "Même qualité",
  "queue.manualImportVerdict.DOWNGRADE": "Dégradation",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "Nouveau fichier",
  "queue.manualImportVerdictEstimated": "estimé",
  "queue.removeFailed": "Échec de la suppression",
  "queue.manualImportTooltip":
    "L'importation manuelle est disponible pour les éléments de file d'attente nécessitant une attention.",
  "queue.releaseTitle": "Version",
  "queue.blockReason": "Raison du blocage",
  "queue.blockReasonFallbackUnassigned":
    "L’importation automatique n’a pas pu identifier un titre de la bibliothèque. Attribuez un titre pour continuer.",
  "queue.blockReasonFallbackEpisodic":
    "L’importation automatique n’a pas pu déterminer une correspondance unique de saison et d’épisode. Ouvrez l’importation manuelle et attribuez la saison et l’épisode corrects.",
  "queue.blockReasonFallbackReview":
    "L’importation automatique nécessite une vérification. Ouvrez l’importation manuelle et confirmez la correspondance du fichier pour continuer.",
  "queue.seeding.stateSeeding": "En partage",
  "queue.seeding.stateGoalMet": "Objectif de partage atteint",
  "queue.seeding.stateHeldPrivate": "En partage · privé",
  "queue.seeding.stateNeverRemove": "Partage permanent",
  "queue.seeding.ratio": "Ratio {{value}}",
  "queue.seeding.seedTime": "Partagé {{value}}",
  "queue.seeding.private": "Tracker privé",
  "queue.seeding.privateTooltip":
    "Tracker privé. Scryer ne retire jamais de lui-même ce torrent du client, sauf si un objectif de profil de partage est atteint.",
  "queue.errorCode": "Code d’erreur",
  "queue.showDetails": "Afficher les détails",
  "queue.hideDetails": "Masquer les détails",
  "queue.assignTitle": "Attribuer un titre",
  "queue.reassignTitle": "Changer le titre",
  "queue.assignTitleTitle": "Attribuer un titre de téléchargement",
  "queue.assignTitleDescription":
    "Choisissez le titre de bibliothèque auquel appartient ce téléchargement bloqué. Scryer revérifiera l'importation après l'affectation.",
  "queue.assignTitlePlaceholder": "Rechercher des titres…",
  "queue.assignTitleResults": "Titres correspondants",
  "queue.assignTitleEmpty": "Aucun titre correspondant trouvé.",
  "queue.assignTitleSearchHint": "Saisissez un nom de titre pour rechercher…",
  "queue.assignTitleQueued": "Titre attribué. L'importation sera réévaluée.",
  "queue.assignTitleFailed": "Échec de l'attribution du titre.",
  "queue.assignTitleBeforeImport":
    "Attribuez un titre avant de lancer l’importation manuelle.",
  "queue.ignore": "Ignorer",
  "queue.dismissImportWarning":
    "Ignorer l'avertissement — continuer le partage",
  "queue.resumeImportTracking": "Reprendre le suivi de l'importation",
  "queue.state.importDismissed": "Avertissement d'importation ignoré",
  "activity.importFilter.dismissed": "Avertissements ignorés",
  "queue.importTrackingFailed":
    "Impossible de modifier le suivi de l'importation.",
  "queue.importDismissedSuccess":
    "Avertissement ignoré. L'entrée du client de téléchargement, le partage et les fichiers n'ont pas été modifiés. Retrouvez-le dans Avertissements ignorés pour reprendre le suivi.",
  "queue.importTrackingResumed":
    "Suivi de l'importation repris. Les vérifications d'importation habituelles s'appliquent toujours.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Seule une importation bloquée peut être ignorée, et seule une importation ignorée peut être reprise. Actualisez la file d'attente et réessayez.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "Ce téléchargement n'a aucun historique de récupération Scryer vérifié. Il n'a été ni ajouté à la liste de blocage ni supprimé, et aucune recherche de remplacement n'a été demandée.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "Cet élément du client appartient désormais à un autre téléchargement. Actualisez la file d'attente et réessayez.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "Ce téléchargement a déjà été importé, a échoué ou a été ignoré ; son avertissement ne peut donc plus changer.",
  "queue.ignoreSuccess": "Téléchargement ignoré.",
  "queue.ignoreFailed": "Échec de l'ignorance du téléchargement.",
  "queue.releaseHeldSources": "Libérer les sources retenues",
  "queue.releaseHeldSourcesConfirmTitle": "Libérer les sources retenues ?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} dans {{client}} a été importé, mais ses sources sont toujours retenues. La libération lève la retenue de chaque importation de ce téléchargement. Les dossiers d'extraction temporaires ne sont supprimés que si chaque vidéo qu'ils contiennent a été importée et que rien d'autre ne les utilise.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} est configuré pour supprimer les téléchargements terminés. Dès que Scryer confirme l'importation, ce téléchargement et ses fichiers seront supprimés du client de téléchargement.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} est configuré pour conserver les téléchargements terminés : ce téléchargement restera dans le client de téléchargement.",
  "queue.releaseHeldSourcesSuccess": "Sources retenues libérées.",
  "queue.releaseHeldSourcesFailed":
    "Impossible de libérer les sources retenues.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "Les sources sont conservées pour des sous-titres qui nécessitent encore votre attention. La libération arrête l'attente et efface l'avertissement.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "Les sources sont conservées car la suppression des fichiers remplacés par cette importation ne s'est pas terminée.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "L'extraction des archives a échoué pour ce téléchargement, et ses archives non extraites n'ont jamais été importées. La libération ne le marque comme importé, ce qui permet au client de téléchargement de le supprimer, que s'il est prouvé que chaque fichier attendu a été importé ; tout ce qui n'a jamais été importé est supprimé avec lui.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer n'a aucune trace de la raison pour laquelle ces sources sont retenues. La libération ne marque le téléchargement comme importé, ce qui permet au client de téléchargement de le supprimer, que s'il est prouvé que chaque fichier attendu a été importé ; tout ce qui n'a jamais été importé est supprimé avec lui.",
  "queue.releaseHeldSourcesTitles": "Cette libération concerne : {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} supprime les téléchargements terminés une fois leurs exigences de partage atteintes. Dès que Scryer confirme l'importation, ce téléchargement et ses fichiers seront supprimés à la fin du partage.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer n'a pas pu déterminer ce que {{client}} fera de ce téléchargement après la libération.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Sources retenues libérées. Le téléchargement n'est pas entièrement importé : il est retourné à l'importation et rien n'a été supprimé.",
  "queue.releaseHeldSourcesNotSettled":
    "Sources retenues libérées, mais le téléchargement n'a pas pu être mis à jour. Libérez à nouveau pour terminer.",
  "queue.releaseHeldSourcesUnproven":
    "Sources retenues libérées, mais rien ne prouve que chaque fichier du téléchargement a été importé : il n'a donc pas été marqué comme importé et rien n'a été nettoyé. Importez le reste ou supprimez-le vous-même.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Sources retenues libérées, mais le téléchargement n'a pas été finalisé et rien n'a été nettoyé.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Certains dossiers d'extraction temporaires ont été conservés : {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "la propriété n'a pas pu être confirmée",
  "queue.releaseHeldSourcesPreservedUnsafe": "contenu inattendu ou illisible",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "contient une vidéo jamais importée",
  "queue.releaseHeldSourcesPreservedInUse":
    "encore nécessaire à une autre importation",
  "queue.releaseHeldSourcesPreservedUnverified":
    "les fichiers importés n'ont pas pu être confirmés",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "échec de la suppression",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "l'importation du téléchargement n'a pas été confirmée",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "tous les dossiers n'ont pas pu être vérifiés",
  "queue.markFailedSearchAgain":
    "Bloquer, supprimer les données et relancer la recherche",
  "queue.markFailedOnly": "Bloquer et supprimer les données",
  "queue.markFailedSearchSuccess":
    "Blocage et suppression des données demandés ; nouvelle acquisition activée.",
  "queue.markFailedOnlySuccess":
    "Blocage et suppression des données demandés sans nouvelle acquisition.",
  "queue.markFailedFailed":
    "Impossible de marquer le téléchargement comme échoué.",
  "queue.bulkIgnoreSuccess": "{{count}} téléchargements ignorés.",
  "queue.bulkIgnorePartial":
    "{{count}} téléchargements ignorés ; {{failed}} en échec.",
  "queue.bulkIgnoreFailed":
    "Impossible d'ignorer les téléchargements sélectionnés.",
  "queue.pause": "Pause",
  "queue.pauseSuccess": "Téléchargement mis en pause.",
  "queue.pauseFailed": "Échec de la mise en pause du téléchargement.",
  "queue.resume": "Reprendre",
  "queue.resumeSuccess": "Téléchargement repris.",
  "queue.passwordRetryAccepted":
    "Mot de passe mis à jour et nouvelle tentative acceptée.",
  "queue.passwordRetryRefused":
    "Le client de téléchargement a refusé la nouvelle tentative. Le téléchargement a été conservé.",
  "queue.passwordRetryUncertain":
    "Le résultat de la nouvelle tentative est incertain. Le téléchargement est conservé en attendant la réconciliation ; aucune autre tentative n'a été envoyée.",
  "queue.passwordRetryFailed":
    "La nouvelle tentative avec mot de passe n'a pas pu démarrer. Actualisez la tâche pour vérifier son état actuel.",
  "queue.resumeFailed": "Échec de la reprise du téléchargement.",
  "queue.deleting": "Suppression…",
  "queue.deleteQueued": "Suppression du téléchargeur mise en file d'attente.",
  "queue.deleteFailed":
    "Échec de la suppression du téléchargement du téléchargeur.",
  "queue.removeFromDownloader": "Supprimer du téléchargeur",
  "queue.deleteConfirmTitle": "Supprimer du téléchargeur",
  "queue.deleteConfirmDescription":
    "Supprimer ce téléchargement du téléchargeur ? Il sera ignoré une fois la suppression confirmée par le téléchargeur.",
  "queue.bulkDeleteQueued":
    "Retrait du téléchargeur mis en file d'attente pour {{count}} téléchargements.",
  "queue.bulkDeletePartial":
    "Retrait mis en file d'attente pour {{count}} téléchargements ; {{failed}} en échec.",
  "queue.bulkDeleteFailed":
    "Impossible de supprimer les téléchargements sélectionnés.",
  "queue.bulkDeleteConfirmTitle": "Retirer la sélection du téléchargeur",
  "queue.bulkDeleteConfirmDescription":
    "Retirer les {{count}} téléchargements sélectionnés du téléchargeur ? Ils seront ignorés une fois le retrait réussi.",
  "queue.manualUnavailableForResult":
    "La mise en file manuelle n’est pas disponible pour ce résultat.",
  "queue.belowMinimumSeeders":
    "Trop peu de seeders par rapport au minimum de cet indexeur.",
  "importHistory.retry": "Réessayer l’importation",
  "importHistory.retryHelp":
    "Réévalue les fichiers déjà téléchargés avec l’affectation et le profil de qualité actuels. Ne relance pas le téléchargement.",
  "importHistory.retryWithPassword":
    "Réessayer l’importation avec un mot de passe",
  "importHistory.passwordRequired": "Mot de passe requis",
  "importHistory.passwordPlaceholder": "Mot de passe de l'archive",
  "importHistory.showPassword": "Afficher le mot de passe",
  "importHistory.hidePassword": "Masquer le mot de passe",
  "importHistory.retrySuccess": "Réimportation lancée",
  "system.title": "Santé du système",
  "system.diagnosticsBundle.download": "Télécharger le paquet de diagnostic",
  "system.diagnosticsBundle.preparing": "Préparation du diagnostic…",
  "system.diagnosticsBundle.helper":
    "Journaux, métriques et un résumé des paramètres dans un seul fichier pour le mainteneur. Le paquet est nettoyé au mieux et peut être partagé sans risque dans un ticket Discord, mais il est déconseillé de le partager dans des issues GitHub ou des salons Discord publics.",
  "system.diagnosticsBundle.failed":
    "Impossible de télécharger le paquet de diagnostic.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Reconnectez-vous pour télécharger le diagnostic.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Le téléchargement du diagnostic nécessite l'autorisation des paramètres système.",
  "system.diagnosticsBundle.refusal.failed":
    "Le paquet de diagnostic n'a pas pu être créé. Consultez le journal du serveur pour plus de détails.",
  "system.jobsTitle": "Emplois",
  "system.auditTitle": "Audit",
  "system.auditLoaded": "Journal d'audit chargé.",
  "system.auditEmpty": "Aucun événement d'audit trouvé.",
  "system.auditTarget": "Cible",
  "system.auditStream": "Flux",
  "system.loaded": "État du système chargé.",
  "system.notReady": "Le service n'est pas prêt.",
  "system.serviceReady": "Service prêt",
  "system.monitoredTitlesLabel": "Titres surveillés",
  "system.dbPathLabel": "Chemin de la base de données",
  "system.totalTitlesLabel": "Total des titres",
  "system.usersLabel": "Utilisateurs",
  "system.facetLabel": "Types",
  "system.recentEventSample": "Échantillon d'événements récents",
  "system.sourcesTitle": "Sources de données",
  "system.sourcesSupport":
    "Si ces services alimentent votre bibliothèque, pensez à les soutenir par un don si vous le pouvez.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Utilisateurs connus",
  "settings.user": "Utilisateur",
  "settings.createUser": "Créer un utilisateur",
  "settings.username": "Nom d'utilisateur",
  "settings.password": "Mot de passe",
  "settings.passwordMinLengthError":
    "Le mot de passe doit comporter au moins {{min}} caractères.",
  "settings.permissions": "Droits",
  "settings.noUsers": "Aucun utilisateur chargé.",
  "settings.temporaryPassword": "Mot de passe temporaire",
  "settings.resetPassword": "Réinitialiser le mot de passe",
  "settings.setTemporaryPassword": "Définir un mot de passe temporaire",
  "settings.temporaryPasswordHelp":
    "L'utilisateur doit remplacer ce mot de passe après une connexion locale. Transmettez-le par un canal séparé et sûr.",
  "settings.passwordChangeRequired": "Changement de mot de passe requis",
  "settings.temporaryPasswordResetTitle":
    "Définir un mot de passe temporaire ?",
  "settings.temporaryPasswordResetDescription":
    "Cela révoque les sessions actives de {{name}} et l'oblige à choisir un nouveau mot de passe après une connexion locale.",
  "settings.apiKey": "Clé API",
  "settings.existingIndexers": "Indexeurs existants",
  "settings.indexerProvider": "Fournisseur",
  "settings.indexerInteractiveSearch": "Interactif",
  "settings.indexerAutoSearch": "Auto",
  "settings.indexerStatus": "État",
  "settings.indexerDisabledUntil": "Retrait temporaire {{time}}",
  "settings.indexerCoolingDownUntil": "En pause · reprise {{time}}",
  "settings.indexerCoolingDownHelp":
    "L’indexeur a demandé à Scryer de ralentir. La recherche reprend automatiquement.",
  "settings.indexerLastError": "Erreur {{time}}",
  "settings.indexerLastSearched": "Recherché {{time}}",
  "settings.indexerNoActivity": "Aucune activité",
  "settings.indexerSyncNow": "Synchroniser maintenant",
  "settings.indexerUpdate": "Mettre à jour l'indexeur",
  "settings.indexerCreate": "Créer un indexeur",
  "settings.indexerCreateNew": "Connecter un indexeur",
  "settings.indexerManagedParentHint":
    "Les configurations parentes Prowlarr servent uniquement à la gestion. Les modes de recherche proviennent des indexeurs enfants synchronisés.",
  "settings.indexerConfirmDiscardTitle":
    "Abandonner les modifications de l'indexeur en cours ?",
  "settings.indexerConfirmDiscardDescription":
    "Vos modifications de l'indexeur en cours seront perdues.",
  "settings.indexerFilterPlaceholder": "Filtrer par type de fournisseur",
  "settings.noIndexersFound": "Aucun indexeur trouvé.",
  "settings.indexerConfig": "Configuration du plugin",
  "settings.indexerDynamicFieldsLoading":
    "Chargement des champs pour cette sélection…",
  "settings.indexerDynamicFieldsError":
    "Impossible de charger les champs pour cette sélection : {{error}}",
  "settings.indexerLoginChallengeLoading":
    "Chargement de l'image de connexion…",
  "settings.indexerLoginChallengeImageAlt": "Image de connexion",
  "settings.indexerLoginChallengeError":
    "Impossible de charger l'image de connexion : {{error}}",
  "settings.indexerLoginChallengeRefresh": "Nouvelle image",
  "settings.indexerLoginChallengeRefusal.malformed":
    "L'image de connexion du plugin est illisible.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "Cet indexeur demande un type de vérification de connexion que Scryer ne peut pas afficher.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "L'image de connexion est dans un format que Scryer n'affiche pas.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "L'image de connexion est trop grande pour être affichée.",
  "settings.advancedConfig": "Avancé",
  "settings.managedIndexerBadge": "Géré",
  "settings.managedByIndexer": "Géré par {{name}}",
  "settings.managedByParent": "Géré par le parent",
  "settings.managesIndexerCount": "Gère {{count}} indexeurs",
  "settings.managedIndexerReadOnly":
    "Les indexeurs gérés sont contrôlés par la synchronisation de leur parent et ne peuvent pas être modifiés directement.",
  "settings.indexerRateLimits": "Limites de débit",
  "settings.indexerDownloadClient": "Client de téléchargement",
  "settings.indexerDownloadClientLabel":
    "Client de téléchargement pour {{name}}",
  "settings.indexerDownloadClientAutomatic": "Automatique",
  "settings.indexerDownloadClientLoading":
    "Chargement des clients de téléchargement…",
  "settings.indexerDownloadClientLoadRetry":
    "Réessayer de charger les clients de téléchargement",
  "settings.indexerDownloadClientCatalogStale":
    "Les options de client de téléchargement ne sont peut-être pas à jour.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Choisissez Automatique ou un client de téléchargement compatible avec cet indexeur.",
  "settings.indexerDownloadClientNotApplicable": "Sans objet",
  "settings.indexerDownloadClientDisabled": "Désactivé",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} est désactivé. Les récupérations échoueront tant qu'il ne sera pas activé.",
  "settings.indexerDownloadClientChooseAutomatic": "Choisir Automatique",
  "settings.indexerDownloadClientInvalidOption": "Non valide : {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "Le client de téléchargement associé est introuvable. Choisissez un client valide ou Automatique.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "Le client de téléchargement associé n'est pas compatible avec cet indexeur.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "Le client de téléchargement associé n'est pas disponible. Choisissez un client valide ou Automatique.",
  "settings.downloadClientDeleteConfirmDescription":
    "Supprimer {{name}} ? Les indexeurs qui y sont associés repasseront en Automatique.",
  "settings.mfa": "MFA",
  "settings.passkey": "Clé d'accès",
  "settings.setUp": "Configuré",
  "settings.notSetUp": "Non configuré",
  "settings.resetMfa": "Réinitialiser les facteurs d'authentification",
  "settings.resetMfaConfirm":
    "Réinitialiser les facteurs d'authentification de {{name}} ? Toutes les sessions actives et tous les facteurs d'authentification enregistrés seront révoqués. Ses identifiants principaux lui seront de nouveau demandés. Si la politique de connexion exige la MFA, il devra enregistrer une nouvelle clé d'accès ou application d'authentification ; sinon, sa prochaine connexion par mot de passe réussira sans enregistrement.",
  "settings.loginEnabled": "Connexion activée",
  "settings.loginDisabled": "Connexion désactivée",
  "settings.accountOrigin.scryer": "Compte Scryer",
  "settings.accountOrigin.mediaServerLogin":
    "Créé par la connexion {{provider}}",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Créé par la connexion d'un serveur multimédia",
  "settings.linkedMediaServer": "Lié à {{provider}}",
  "settings.enableLogin": "Activer la connexion",
  "settings.disableLogin": "Désactiver la connexion",
  "settings.disableLoginConfirm":
    "Désactiver la connexion de {{name}} ? Ses identifiants et facteurs seront conservés, mais les sessions existantes seront révoquées.",
  "settings.rules": "Règles personnalisées",
  "settings.noRulesFound": "Aucune règle personnalisée configurée.",
  "settings.trashPacksTitle": "Packs de langue TRaSH Guides",
  "settings.trashPacksHelp":
    "Packs de score dérivés des TRaSH Guides. Sélectionnez un pack pour appliquer sa politique de langue prédéfinie.",
  "settings.trashPackFrenchConflict":
    "« {{name}} » est déjà activé. Désactivez-le avant d'activer un autre pack français.",
  "settings.ruleCreate": "Créer une règle",
  "settings.ruleCreateNew": "Créer une règle",
  "settings.ruleCopyAsCustom": "Copier en règle personnalisée",
  "settings.ruleUpdate": "Mettre à jour la règle",
  "settings.ruleApplyTemplate": "Appliquer un modèle",
  "settings.ruleConfirmDiscardTitle":
    "Abandonner les modifications de la règle en cours ?",
  "settings.ruleConfirmDiscardDescription":
    "Vos modifications de la règle en cours seront perdues.",
  "settings.ruleDescription": "Description",
  "settings.ruleRegoSource": "Source Rego",
  "settings.ruleAppliedFacets": "Types appliqués",
  "settings.ruleAppliedFacetsHelp":
    "Laissez vide pour appliquer à tous les types de médias.",
  "settings.ruleValidating": "Validation…",
  "settings.ruleValid": "La règle est valide.",
  "settings.ruleValidationRequired": "Le nom et la source Rego sont requis.",
  "settings.ruleLibrary": "Bibliothèque de règles",
  "settings.ruleLibraryDescription":
    "Règles prédéfinies ajoutables en un clic. Sélectionnez un modèle pour pré-remplir l'éditeur.",
  "settings.ruleLibraryAll": "Toutes",
  "settings.scoringNavRules": "Règles",
  "settings.scoringNavCommunity": "Communauté",
  "settings.communityRulePacks": "Packs de règles disponibles",
  "settings.communityRulePacksAllInstalled":
    "Tous les packs de règles de la communauté sont déjà installés.",
  "settings.rulePackAuthor": "Auteur",
  "settings.rulePackInstall": "Installer",
  "settings.rulePackInstalling": "Installation…",
  "settings.rulePackTagFilter": "Filtre d'étiquettes",
  "settings.rulePackTagFilterAll": "Tous les titres",
  "settings.ruleLibraryCommunityEmpty":
    "Aucun pack de règles communautaires disponible. Actualisez le registre des plugins pour rechercher de nouveaux packs.",
  "settings.arrImportAction": "Importer depuis Arr",
  "settings.ruleAiPrompt": "Prompt IA",
  "settings.ruleAiPromptTitle": "Créer une règle avec l'IA",
  "settings.ruleAiPromptDescription":
    "Décrivez le résultat souhaité, puis copiez le prompt dans un assistant IA.",
  "settings.ruleAiPromptOutcome": "Résultat souhaité",
  "settings.ruleAiPromptOutcomePlaceholder":
    "Par exemple : donner 100 points aux releases avec un audio japonais.",
  "settings.ruleAiPromptCopy": "Copier le prompt",
  "settings.ruleAiPromptCopied": "Copié",
  "settings.arrImportTitle": "Importer des formats personnalisés Arr",
  "settings.arrImportSource": "Application source",
  "settings.arrImportJson": "JSON des formats personnalisés",
  "settings.arrImportJsonPlaceholder":
    "Collez un format personnalisé ou un tableau de formats personnalisés.",
  "settings.arrImportReviewAction": "Examiner les formats",
  "settings.arrImportReview":
    "{{count}} format(s) personnalisé(s) prêt(s) à traduire",
  "settings.arrImportNoFormats":
    "Aucun format personnalisé valide n'a été trouvé dans ce JSON.",
  "settings.arrImportInvalidJson":
    "Collez un JSON valide exporté par Sonarr ou Radarr.",
  "settings.arrImportRefusalTooLarge":
    "Collez au maximum {{maxBytes}} octets de JSON.",
  "settings.arrImportRefusalEmpty": "Collez au moins un format personnalisé.",
  "settings.arrImportRefusalTooMany":
    "Collez au maximum {{maxFormats}} formats personnalisés à la fois.",
  "settings.arrImportReviewFailed":
    "Impossible d'examiner ces formats personnalisés.",
  "settings.arrImportScore": "Score",
  "settings.arrImportScoreRequired":
    "Saisissez un score entier pour {{name}} avant la traduction.",
  "settings.arrImportSuggestedScore": "Score suggéré : {{score}}.",
  "settings.arrImportUseSuggestion": "Utiliser la suggestion",
  "settings.arrImportScoreReasonExported":
    "Utilise le score inclus dans l'export.",
  "settings.arrImportScoreReasonDefault":
    "Utilise le score par défaut de l'export ; d'autres choix de profil sont disponibles ci-dessous.",
  "settings.arrImportScoreReasonPreference":
    "Le nom du format exprime une préférence.",
  "settings.arrImportScoreReasonPenalty":
    "Le nom du format désigne quelque chose d'indésirable.",
  "settings.arrImportScoreReasonExtras":
    "Le format semble désigner des bonus ou des extraits.",
  "settings.arrImportAmbiguousScore":
    "Ce format a plusieurs scores suggérés. Choisissez le score à appliquer.",
  "settings.arrImportTranslate": "Traduire en Rego",
  "settings.arrImportTranslationFailed":
    "La traduction a échoué. Le JSON collé reste disponible pour être examiné ou réessayé.",
  "settings.arrImportResultSummary":
    "{{translated}} traduit(s) ; {{disabled}} désactivé(s) pour réparation manuelle.",
  "settings.arrImportDraftName": "Formats personnalisés Arr importés",
  "settings.arrImportDraftDescription":
    "Importé depuis un JSON de formats personnalisés Arr.",
  "settings.arrImportDiagnostics": "Notes de traduction",
  "settings.arrImportApply": "Utiliser le brouillon importé",
  "settings.arrImportDialogDescription":
    "Importer des formats personnalisés Sonarr ou Radarr comme règles de scoring.",
  "settings.arrImportTabConnect": "Connexion",
  "settings.arrImportTabPaste": "Coller du JSON",
  "settings.arrImportBaseUrl": "URL de base",
  "settings.arrImportApiKey": "Clé API",
  "settings.arrImportStart": "Lancer l'importation",
  "settings.arrImportStartAnother": "Importer de nouveau",
  "settings.arrImportRunning": "Importation des formats personnalisés…",
  "settings.arrImportRunFailed":
    "L'importation s'est arrêtée avant d'avoir pu enregistrer des règles.",
  "settings.arrImportCounts":
    "{{total}} formats personnalisés : {{saved}} enregistrés, {{review}} à examiner, {{skipped}} ignorés, {{failed}} en échec",
  "settings.arrImportStateSaved": "Enregistré, désactivé",
  "settings.arrImportStateNeedsReview": "Enregistré, désactivé, à examiner",
  "settings.arrImportStateSavedFailedTranslation": "Enregistré sans traduction",
  "settings.arrImportStateSkipped": "Existe déjà, ignoré",
  "settings.arrImportStatePending": "En attente",
  "settings.arrImportStateFailed": "Non importé",
  "settings.arrImportUnmatchedProfiles":
    "Profils de qualité sans profil Scryer du même nom : {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Noms de profils de qualité répétés dans la source avec des scores différents : {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Migrer depuis Maintainerr",
  "settings.maintainerrImportTitle": "Migrer depuis Maintainerr",
  "settings.maintainerrImportDescription":
    "Scryer lit les groupes de règles d'un Maintainerr en cours d'exécution et enregistre chacun comme une règle de cycle de vie.",
  "settings.maintainerrImportBaseUrl": "URL de Maintainerr",
  "settings.maintainerrImportStart": "Lancer l'importation",
  "settings.maintainerrImportStartAnother": "Importer de nouveau",
  "settings.maintainerrImportRunning": "Importation des groupes de règles…",
  "settings.maintainerrImportRunningCount":
    "Importation des groupes de règles… {{done}} sur {{total}}",
  "settings.maintainerrImportRunFailed":
    "L'importation s'est arrêtée avant que tous les groupes de règles soient enregistrés.",
  "settings.maintainerrImportCounts":
    "{{total}} groupe(s) de règles : {{saved}} enregistré(s), {{untranslated}} enregistré(s) sans traduction, {{skipped}} ignoré(s), {{failed}} non importé(s)",
  "settings.maintainerrImportStateSaved": "Enregistré, désactivé",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Enregistré sans traduction, désactivé",
  "settings.maintainerrImportStateSkipped": "Existe déjà, ignoré",
  "settings.maintainerrImportStatePending": "En attente",
  "settings.maintainerrImportStateFailed": "Non importé",
  "settings.maintainerrImportSeverityError": "Non traduit",
  "settings.maintainerrImportSeverityWarning": "À vérifier",
  "settings.maintainerrImportDiagnostic": "{{severity}} : {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}} : {{message}} (règle {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "Les règles du groupe, telles que Maintainerr les combine, ne peuvent jamais correspondre.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "Le groupe n'utilise pas de règles.",
  "settings.maintainerrImportCode.groupRulesEmpty":
    "Le groupe n'a aucune règle.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "Le groupe contient plus de règles qu'une règle de cycle de vie ne peut en contenir.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "Le type de média du groupe n'est pas un type sur lequel Scryer agit.",
  "settings.maintainerrImportCode.ruleInvalid": "Une règle est mal formée.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "Une règle se compare à une autre propriété qui est manquante.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "Une règle par utilisateur ne nomme aucun utilisateur.",
  "settings.maintainerrImportCode.applicationUnknown":
    "Une règle lit une application que Maintainerr ne répertorie pas, généralement une application à laquelle il n'est pas connecté.",
  "settings.maintainerrImportCode.propertyUnknown":
    "Une règle lit une propriété que Maintainerr ne répertorie pas.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "Une règle lit une propriété pour laquelle Scryer n'a aucune donnée équivalente.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "Une règle lit des collections, des listes de lecture ou des libellés du serveur multimédia.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "Une règle lit une propriété dont Scryer ne dispose que pour un autre type de média.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "La comparaison d'une règle ne peut pas être exprimée exactement dans Scryer.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "Une règle teste l'égalité de dates, ce qui dépend du fuseau horaire de Maintainerr.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "Une règle lit une liste dont Scryer ne détient qu'une partie, d'une façon qui pourrait faire correspondre des titres que Maintainerr ne retiendrait pas.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "Une règle correspond à l'absence d'une valeur, que Scryer peut ne pas avoir là où Maintainerr l'a.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "Une règle compare une date que Scryer peut enregistrer différemment de Maintainerr, dans un sens qui pourrait faire correspondre des titres que Maintainerr ne retiendrait pas.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "Une règle nomme un utilisateur qui ne correspond à aucun utilisateur Scryer, et elle correspondrait à tous les titres qu'il n'a jamais lus.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "Dans Maintainerr, le groupe s'applique à une seule bibliothèque du serveur multimédia ; la règle importée s'applique à toutes les bibliothèques Scryer.",
  "settings.maintainerrImportCode.customValueInvalid":
    "La valeur d'une règle ne peut pas être lue comme Maintainerr la lit.",
  "settings.maintainerrImportCode.actionMissing":
    "Le groupe n'a aucune action.",
  "settings.maintainerrImportCode.actionUnsupported":
    "L'action du groupe n'a pas d'équivalent Scryer pour son type de média.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "Le profil de qualité du groupe ne figure pas dans la liste de Sonarr ou Radarr.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "Aucun profil de qualité Scryer ne porte le nom du profil de qualité du groupe.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "La règle traduite dépasse la taille autorisée pour une règle de cycle de vie.",
  "settings.maintainerrImportCode.sourceInvalid":
    "La règle traduite n'a pas passé la validation des règles de cycle de vie.",
  "settings.maintainerrImportCode.usernameUnknown":
    "Une règle nomme un utilisateur qui ne correspond à aucun utilisateur Scryer ; elle ne correspond donc à rien pour cet utilisateur.",
  "settings.maintainerrImportCode.factApproximate":
    "Une règle lit une donnée Scryer légèrement différente de celle de Maintainerr.",
  "settings.maintainerrImportCode.actionApproximate":
    "L'action du groupe correspond à des actions Scryer légèrement différentes de celles de Maintainerr.",
  "settings.arrImportDiagnosticAtCondition":
    "{{message}} (condition {{number}})",
  "settings.refTitle": "Référence du contexte d'entrée",
  "settings.refSubtitle":
    "Cliquez pour afficher la référence complète de tous les champs disponibles pour vos règles Rego.",
  "settings.refIntro":
    "Chaque règle reçoit un objet input avec cinq documents de premier niveau. Votre code Rego y accède via input.release, input.profile, input.context, input.builtin_score et input.file. input.file vaut null lorsqu'un résultat d'indexeur est évalué, et est renseigné dès que le fichier lui-même a été analysé : lors de la vérification d'importation après téléchargement, et lorsqu'un fichier déjà présent dans la bibliothèque est réévalué.",
  "settings.refColField": "Champ",
  "settings.refColType": "Type",
  "settings.refColDescription": "Description",
  "settings.refColFunction": "Fonction",
  "settings.refColReturns": "Renvoie",
  "settings.refSectionRelease": "— Métadonnées analysées de la release",
  "settings.refReleaseRawTitle":
    "Titre original non analysé de la release, tel que fourni par l'indexeur",
  "settings.refReleaseQuality":
    "Niveau de qualité détecté, en minuscules (ex. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Source du média telle qu'analysée depuis le nom (ex. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source donne la forme en majuscules (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Codec vidéo (ex. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Codec audio principal (ex. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs":
    "Tous les codecs audio détectés, sous forme de tableau",
  "settings.refReleaseNormalizedTokens":
    "Jetons ordonnés et normalisés produits par l'analyseur de releases",
  "settings.refReleaseAudioChannels":
    "Configuration des canaux audio (ex. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "Codes de langue audio ISO 639-3 (ex. eng, jpn). Comprend les langues indiquées par l'annonce de l'indexeur, figées lors de la récupération de la release, et les langues déduites par Scryer : un marqueur double audio ou MULTi ajoute la langue d'origine du titre (et eng lorsqu'aucune langue n'est nommée), et une release sans indication ajoute la langue d'origine lorsque le profil exige des langues audio. Les fichiers analysés, adoptés ou importés avant la conservation des instantanés d'annonce ne fournissent que ce que montrent le nom et le fichier",
  "settings.refReleaseIndexerLanguages":
    "Codes de langue audio ISO 639-3 indiqués par l'annonce de l'indexeur elle-même, figés lors de la récupération de la release. Jamais déduits du nom ou du titre ; vide lorsque l'indexeur n'a rien indiqué",
  "settings.refReleaseLangsSub": "Codes de langue des sous-titres ISO 639-3",
  "settings.refReleaseIsDualAudio":
    "Vrai lorsque le nom de la release comporte un marqueur double audio",
  "settings.refReleaseIsAtmos": "Vrai lorsque l'audio Dolby Atmos est présent",
  "settings.refReleaseIsDV":
    "Vrai lorsque des métadonnées Dolby Vision sont détectées",
  "settings.refReleaseHasHdrFallback":
    "Vrai lorsque l'analyseur de releases détecte une couche HDR de repli",
  "settings.refReleaseDetectedHdr": "Vrai lorsque du HDR est détecté (hors DV)",
  "settings.refReleaseIsRemux": "Vrai pour un remux complet (sans transcodage)",
  "settings.refReleaseIsBdDisk": "Vrai pour une source disque Blu-ray",
  "settings.refReleaseStereoscopy":
    "Présentation annoncée par le nom de la release ; null signifie inconnue",
  "settings.refSectionStereoscopy": "— Présentation stéréoscopique",
  "settings.refStereoPresentation":
    "two_d, three_d ou mixed_2d_3d ; ce sont des indications du nom, pas des propriétés de flux vérifiées",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard ou anaglyph ; null si non précisé, contradictoire ou mixte",
  "settings.refStereoSampling":
    "half ou full pour side-by-side ou top/bottom ; null si inconnu",
  "settings.refStereoEncoding":
    "mvc lorsqu'il est explicitement confirmé par un marqueur 3D ; null si inconnu",
  "settings.refReleaseStereoscopyTokens":
    "Jetons stéréo canoniques : stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc et stereo:<field>_conflict. Vide signifie inconnu. Les normalized_tokens bruts conservent leur sens d'origine.",
  "settings.refReleaseRevision":
    "Révision numérique de la release : 0 pour l'originale, 1 pour PROPER/REPACK/RERIP, 2 pour REPACK2, etc.",
  "settings.refReleaseIsProper": "Vrai lorsque la release est marquée Proper",
  "settings.refReleaseIsRepack": "Vrai lorsque la release est marquée Repack",
  "settings.refReleaseIsAiEnhanced":
    "Vrai lorsque l'analyseur a détecté un marqueur d'encodage amélioré par IA",
  "settings.refReleaseIsHardcodedSubs":
    "Vrai lorsque des sous-titres incrustés sont détectés dans le nom de la release",
  "settings.refReleaseIsPasswordProtected":
    "Vrai lorsque l'annonce de l'indexeur a signalé la release comme protégée par mot de passe. Donnée d'annonce de l'indexeur figée lors de la récupération de la release ; null lorsque l'indexeur ne l'a pas indiqué, et null pour les fichiers analysés, adoptés ou importés avant la conservation des instantanés d'annonce",
  "settings.refReleaseIsHdr10Plus":
    "Vrai lorsque du HDR10+ est détecté dans les métadonnées de la release",
  "settings.refReleaseIsHlg":
    "Vrai lorsque du HLG est détecté dans les métadonnées de la release",
  "settings.refReleaseIs10Bit":
    "Vrai lorsqu'une vidéo 10 bits est détectée dans les métadonnées de la release",
  "settings.refReleaseIsUncensored":
    "Vrai lorsque la release est marquée non censurée",
  "settings.refReleaseIsDubsOnly":
    "Vrai lorsque la release est marquée doublage uniquement",
  "settings.refReleaseHasReleaseGroup":
    "Vrai lorsqu'un groupe de release non vide a été analysé",
  "settings.refReleaseIsObfuscated":
    "Vrai lorsque le nom de la release semble obfusqué",
  "settings.refReleaseIsRetagged":
    "Vrai lorsque le nom de la release semble renommé ou republié",
  "settings.refReleaseStreamingService":
    "Étiquette du service de streaming détectée, le cas échéant",
  "settings.refReleaseEdition":
    "Étiquette d'édition, comme extended, IMAX ou criterion",
  "settings.refReleaseAnimeVersion":
    "Numéro de version anime, comme v2 ou v3, le cas échéant",
  "settings.refReleaseEpisodeReleaseType":
    "Type de conditionnement des épisodes, comme single_episode, multi_episode, season_pack ou unknown",
  "settings.refReleaseIsSeasonPack":
    "Vrai lorsque la release semble contenir un pack de saison complet ou partiel",
  "settings.refReleaseIsMultiEpisode":
    "Vrai lorsque la release semble contenir plusieurs épisodes",
  "settings.refReleaseGroup": "Nom du groupe de release ou de l'uploader",
  "settings.refReleaseYear": "Année de la release",
  "settings.refReleaseParseConf": "Score de confiance de l'analyse (0.0 à 1.0)",
  "settings.refReleaseSizeBytes":
    "Taille du fichier en octets (utilisez scryer.size_gib() pour la convertir)",
  "settings.refReleaseAgeDays":
    "Nombre de jours entiers entre la date de publication sur l'indexeur et la récupération de la release. Donnée d'annonce de l'indexeur figée lors de la récupération : l'âge au moment de la récupération, qui n'évolue plus ensuite. Une release pas encore récupérée est datée par rapport à maintenant. Null lorsque la date de publication est inconnue, et null pour les fichiers analysés, adoptés ou importés avant la conservation des instantanés d'annonce",
  "settings.refReleaseThumbsUp":
    "Votes positifs de l'indexeur. Donnée d'annonce de l'indexeur figée lors de la récupération de la release ; null lorsque l'indexeur n'a pas indiqué de votes, et null pour les fichiers analysés, adoptés ou importés avant la conservation des instantanés d'annonce",
  "settings.refReleaseThumbsDown":
    "Votes négatifs de l'indexeur. Donnée d'annonce de l'indexeur figée lors de la récupération de la release ; null lorsque l'indexeur n'a pas indiqué de votes, et null pour les fichiers analysés, adoptés ou importés avant la conservation des instantanés d'annonce",
  "settings.refReleaseExtra":
    "Attributs d'annonce propres à l'indexeur (valeurs simples et listes de valeurs), lisibles via input.release.extra.<key>. Données d'annonce de l'indexeur figées lors de la récupération de la release ; objet vide pour les fichiers analysés, adoptés ou importés avant la conservation des instantanés d'annonce, de sorte que chaque accès input.release.extra.<key> est undefined (et non null) et qu'une comparaison comme == null ne correspond pas",
  "settings.refReleaseProtocol":
    "Protocole de téléchargement : usenet, torrent ou http ; null si inconnu. Figé depuis l'annonce pour l'importation et les réévaluations ultérieures. Les fichiers historiques restent inconnus sauf si leur annonce a conservé les métadonnées de protocole.",
  "settings.ruleTestListingProtocol": "Protocole de téléchargement",
  "settings.ruleTestModeLabel": "Élément à tester",
  "settings.ruleTestModeRelease": "Nom de release",
  "settings.ruleTestModeStoredFile": "Tester un fichier stocké",
  "settings.ruleTestStoredFile": "Fichier stocké",
  "settings.ruleTestStoredFileHelp":
    "Évalué avec la taille réelle du fichier et les données d'annonce de l'indexeur figées lors de sa récupération.",
  "settings.ruleTestStoredFileSelectTitle":
    "Sélectionnez d'abord un titre de la bibliothèque",
  "settings.ruleTestStoredFileLoading": "Chargement des fichiers…",
  "settings.ruleTestStoredFilePlaceholder": "Sélectionner un fichier",
  "settings.ruleTestStoredFileNone":
    "Aucun fichier pour ce titre ou cet épisode",
  "settings.ruleTestStoredFileFilter": "Filtrer les fichiers",
  "settings.ruleTestStoredFileLoadFailed":
    "Impossible de charger les fichiers de ce titre.",
  "settings.ruleTestListingFacts": "Données d'annonce",
  "settings.ruleTestListingFactsHelp":
    "Données d'annonce de l'indexeur facultatives. Tout champ laissé vide est inconnu (null) pour les règles. L'âge de la release est calculé de sa date de publication à maintenant.",
  "settings.ruleTestListingPublishedAt": "Publié le",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z ou Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Votes positifs",
  "settings.ruleTestListingThumbsDown": "Votes négatifs",
  "settings.ruleTestListingPasswordProtected": "Protégé par mot de passe",
  "settings.ruleTestListingUnknown": "Inconnu",
  "settings.ruleTestListingYes": "Oui",
  "settings.ruleTestListingNo": "Non",
  "settings.ruleTestListingIndexerLanguages":
    "Langues de l'indexeur (séparées par des virgules)",
  "settings.ruleTestListingExtra": "Attributs supplémentaires (objet JSON)",
  "settings.ruleTestListingPublishedAtInvalid":
    "« Publié le » doit être une date (2024-01-31), une heure RFC 3339 avec secondes et fuseau (2024-01-31T12:00:00Z) ou une date RFC 2822 (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "Les votes doivent être des nombres entiers positifs ou nuls.",
  "settings.ruleTestListingExtraInvalid":
    "Les attributs supplémentaires doivent être un objet JSON.",
  "settings.ruleTestResultRelease": "Release évaluée",
  "settings.ruleTestResultListingUnknown":
    "Données d'annonce inconnues : ce fichier a été analysé, adopté ou importé avant la conservation des instantanés d'annonce ; toutes les données d'annonce valent donc null pour les règles.",
  "settings.ruleTestResultAgeDays": "Âge (jours)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} à la récupération",
  "settings.ruleTestResultCapturedAt": "Capturé",
  "settings.refSectionProfile": "— Configuration du profil de qualité actif",
  "settings.refProfileId": "Identifiant unique du profil",
  "settings.refProfileName": "Nom d'affichage du profil",
  "settings.refProfileMain":
    "Indique s'il s'agit du profil de qualité principal du titre ; false pour un profil de qualité ajouté",
  "settings.refProfileQualityTiers":
    "Liste ordonnée des niveaux de qualité acceptables",
  "settings.refProfileArchivalQuality":
    "Niveau de qualité le plus élevé considéré comme archivage",
  "settings.refProfileAllowUnknown":
    "Indique si les qualités non reconnues sont acceptées",
  "settings.refProfileSourceAllow":
    "Sources autorisées (vide signifie toutes autorisées)",
  "settings.refProfileSourceBlock": "Sources bloquées",
  "settings.refProfileVCodecAllow":
    "Codecs vidéo autorisés (vide signifie tous autorisés)",
  "settings.refProfileVCodecBlock": "Codecs vidéo bloqués",
  "settings.refProfileACodecAllow":
    "Codecs audio autorisés (vide signifie tous autorisés)",
  "settings.refProfileACodecBlock": "Codecs audio bloqués",
  "settings.refProfileAtmosPreferred":
    "Le profil préfère Dolby Atmos lorsqu'il est disponible",
  "settings.refProfileDVAllowed": "Les releases Dolby Vision sont acceptées",
  "settings.refProfileHdrAllowed": "Les releases HDR sont acceptées",
  "settings.refProfilePreferRemux":
    "Le profil préfère les releases remux complètes",
  "settings.refProfileAllowBdDisk": "Les sources disque Blu-ray sont acceptées",
  "settings.refProfileAllowUpgrades":
    "La mise à niveau des fichiers existants est autorisée",
  "settings.refProfilePreferDualAudio":
    "Le profil préfère les releases double audio",
  "settings.refProfileRequiredLangs":
    "Langues audio obligatoires (codes ISO 639-3)",
  "settings.refProfileScoringPersona":
    "Persona résolue : balanced, audiophile, efficient ou compatible",
  "settings.refProfileScoringOverrides":
    "Choix explicites du profil ; null conserve la valeur par défaut de la persona",
  "settings.refSectionScoringOverrides": "— Remplacements du scoring",
  "settings.refOverrideX265":
    "Autoriser le HEVC hors 4K ; null hérite de la valeur par défaut de la persona",
  "settings.refOverrideDolbyVision":
    "Rejeter le Dolby Vision sans repli ; null hérite de la valeur par défaut de la persona",
  "settings.refOverrideCompact":
    "Préférer les encodages compacts ; null hérite de la valeur par défaut de la persona",
  "settings.refOverrideLossless":
    "Préférer l'audio sans perte ; null hérite de la valeur par défaut de la persona",
  "settings.refOverrideUpscaled":
    "Pénaliser les releases upscalées ; null hérite de la valeur par défaut de la persona",
  "settings.refCtxCoverageTotalRuntime":
    "Durée cumulée en minutes de ce que couvre la release, si elle est connue",
  "settings.refCtxCoverageMemberRuntime":
    "Durée en minutes d'un élément couvert, si elle est connue",
  "settings.refCtxCoverageMemberCount":
    "Nombre d'éléments couverts, s'il est connu",
  "settings.refSectionContext": "— Contexte du titre et de la recherche",
  "settings.refCtxTitleId":
    "Identifiant interne Scryer du titre lorsqu'un titre précis est déjà connu",
  "settings.refCtxLibraryName":
    "Nom de la bibliothèque résolue lorsque l'évaluation est limitée à une bibliothèque précise",
  "settings.refCtxMediaType":
    "Type de média évalué, généralement movie, series ou anime",
  "settings.refCtxCategory":
    "Indication de catégorie utilisée pour le scoring et l'évaluation des règles",
  "settings.refCtxOriginalLanguage":
    "Langue d'origine normalisée du titre, lorsque les métadonnées la fournissent",
  "settings.refCtxOriginalCountry":
    "Pays d'origine normalisé du titre, lorsque les métadonnées le fournissent",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Langue audio d'origine normalisée déduite pour les releases sans indication",
  "settings.refCtxTags":
    "Étiquettes définies par l'utilisateur sur le titre, en minuscules, issues du registre d'étiquettes qu'un administrateur gère dans les paramètres ; les entrées réservées scryer: des paramètres sont exclues",
  "settings.refCtxHasExisting":
    "Vrai lorsqu'un fichier occupe déjà cet emplacement. Renseigné uniquement lors de la vérification d'importation après téléchargement ; toujours faux lorsqu'un résultat d'indexeur est évalué",
  "settings.refCtxExistingScore":
    "Score complet du fichier déjà présent à cet emplacement, règles comprises. Renseigné uniquement lors de la vérification d'importation après téléchargement ; null sinon",
  "settings.refCtxSearchMode":
    "Usage du score : canonical (recherche, récupération et scoring de la bibliothèque) ou post_download (vérification d'importation du fichier téléchargé)",
  "settings.refCtxRuntimeMin":
    "Durée en minutes de ce qui est évalué ; additionnée sur les épisodes pour une release multi-épisodes ou de saison",
  "settings.refCtxIsAnime": "Vrai lorsque le titre est classé comme anime",
  "settings.refCtxIsFiller": "Vrai lorsque l'épisode est marqué comme filler",
  "settings.refSectionBuiltinScore": "— Résultats du moteur de scoring intégré",
  "settings.refBuiltinTotal":
    "Score total du moteur de scoring intégré. Lorsque des règles de base existent, les règles suivantes voient ici le sous-total de base, et une règle de base voit elle-même 0",
  "settings.refBuiltinBlocked":
    "Vrai lorsque les règles intégrées ont bloqué cette release",
  "settings.refBuiltinCodes":
    "Liste des codes de scoring appliqués (ex. quality_resolution_1080p). Lorsque des règles de base existent, leurs codes sont inclus",
  "settings.refSectionFile":
    "— Métadonnées du fichier analysé (null lorsqu'un résultat d'indexeur est évalué)",
  "settings.refFileVideoCodec": "Codec vidéo vérifié par l'analyse du média",
  "settings.refFileVideoWidth": "Largeur vidéo vérifiée en pixels",
  "settings.refFileVideoHeight": "Hauteur vidéo vérifiée en pixels",
  "settings.refFileVideoBitrateKbps": "Débit vidéo vérifié en kbit/s",
  "settings.refFileVideoBitDepth": "Profondeur de bits vidéo vérifiée",
  "settings.refFileVideoHdrFormat":
    "Format HDR vérifié, comme Dolby Vision, HDR10, HDR10+ ou HLG",
  "settings.refFileDoviProfile":
    "Numéro de profil Dolby Vision, le cas échéant",
  "settings.refFileDoviBlCompatId":
    "Identifiant de compatibilité de la couche de base Dolby Vision, le cas échéant",
  "settings.refFileVideoFrameRate":
    "Fréquence d'images vérifiée (chaîne) issue de l'analyse du média",
  "settings.refFileVideoProfile":
    "Profil de codec vérifié, comme Main 10 ou High",
  "settings.refFileAudioCodec": "Codec audio principal vérifié",
  "settings.refFileAudioProfile":
    "Profil audio principal vérifié ou libellé d'extension, comme LC, Dolby TrueHD + Dolby Atmos ou DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels": "Nombre de canaux audio principal vérifié",
  "settings.refFileAudioBitrateKbps": "Débit audio principal vérifié en kbit/s",
  "settings.refFileAudioLanguages":
    "Toutes les langues audio détectées dans le fichier réel",
  "settings.refFileAudioStreams":
    "Détails par flux audio ; voir input.file.audio_streams[] ci-dessous",
  "settings.refFileSubtitleLanguages":
    "Toutes les langues de sous-titres détectées dans le fichier réel",
  "settings.refFileSubtitleCodecs":
    "Tous les codecs de sous-titres détectés dans le fichier réel",
  "settings.refFileSubtitleStreams":
    "Détails par flux de sous-titres ; voir input.file.subtitle_streams[] ci-dessous",
  "settings.refFileHasMultiAudio":
    "Vrai lorsque plusieurs flux audio sont présents dans le fichier réel",
  "settings.refFileDurationSeconds": "Durée vérifiée en secondes",
  "settings.refFileNumChapters":
    "Nombre de chapitres vérifié lorsque le conteneur expose des chapitres",
  "settings.refFileContainerFormat":
    "Format de conteneur vérifié, comme matroska ou mp4",
  "settings.refSectionAudioStreams": "— Entrées imbriquées des flux audio",
  "settings.refAudioStreamCodec": "Codec audio du flux",
  "settings.refAudioStreamProfile":
    "Profil audio vérifié ou libellé d'extension du flux",
  "settings.refAudioStreamChannels": "Nombre de canaux du flux",
  "settings.refAudioStreamLanguage": "Code de langue du flux",
  "settings.refAudioStreamName":
    "Titre de la piste audio du flux, si disponible",
  "settings.refAudioStreamBitrateKbps": "Débit du flux en kbit/s",
  "settings.refSectionSubtitleStreams":
    "— Entrées imbriquées des flux de sous-titres",
  "settings.refSubtitleStreamCodec": "Codec de sous-titres du flux",
  "settings.refSubtitleStreamLanguage": "Code de langue du flux",
  "settings.refSubtitleStreamName":
    "Titre de la piste de sous-titres du flux, si disponible",
  "settings.refSubtitleStreamForced":
    "Vrai lorsque le flux de sous-titres est marqué comme forcé",
  "settings.refSubtitleStreamDefault":
    "Vrai lorsque le flux de sous-titres est marqué par défaut",
  "settings.refSectionBuiltins": "Fonctions Scryer personnalisées",
  "settings.refBuiltinsIntro":
    "Ces fonctions utilitaires sont disponibles dans vos règles Rego, en plus des fonctions intégrées de base de Rego, de regex et de time. Les autres groupes de fonctions intégrées OPA, comme encoding, glob, semver, net et http, ne sont pas disponibles.",
  "settings.subtitles": "Sous-titres",
  "settings.subtitlesDescription":
    "Configurez les langues de sous-titres, les seuils de correspondance, le comportement de synchronisation et les connexions aux fournisseurs.",
  "settings.existingSubtitleProviders":
    "Fournisseurs de sous-titres configurés",
  "settings.subtitleProviderType": "Fournisseur",
  "settings.subtitleProviderStatus": "État",
  "settings.subtitleProviderFacets": "Types de contenu",
  "settings.subtitleProviderFacetsHelp":
    "Scryer n'interroge ce fournisseur que pour les types de contenu sélectionnés. Les recommandations du plugin définissent ces valeurs par défaut, mais ne limitent pas vos choix.",
  "settings.subtitleProviderEmpty":
    "Aucun fournisseur de sous-titres configuré pour l'instant.",
  "settings.subtitleProviderCreate": "Ajouter un fournisseur de sous-titres",
  "settings.subtitleProviderCreateNew": "Créer un fournisseur de sous-titres",
  "settings.subtitleProviderEdit": "Modifier le fournisseur de sous-titres",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Abandonner les modifications du fournisseur de sous-titres en cours ?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Vos modifications du fournisseur de sous-titres en cours seront perdues.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Fournisseur de sous-titres créé.",
  "settings.subtitleProviderUpdated": "Fournisseur de sous-titres mis à jour.",
  "settings.subtitleProviderDeleted": "{{name}} supprimé.",
  "settings.subtitleProviderNoActivity": "Aucune activité pour l'instant",
  "settings.subtitleProviderDisabledUntil": "Désactivé jusqu'à {{time}}",
  "settings.subtitleProviderLastError": "Dernière erreur {{time}}",
  "settings.subtitleProviderUnknownType":
    "Ce type de fournisseur est installé, mais son schéma de champs n'est pas encore disponible.",
  "settings.subtitleProviderSecretStored":
    "La valeur enregistrée est conservée sauf si elle est remplacée",
  "settings.sub.languages": "Langues des sous-titres",
  "settings.sub.languagePickerAriaLabel":
    "Sélectionnez les langues des sous-titres",
  "settings.sub.languagePickerSelect": "Sélectionnez les langues...",
  "settings.sub.languagePickerSearch": "Rechercher des langues...",
  "settings.sub.languagePickerEmpty": "Aucune langue trouvée",
  "settings.sub.languagePickerRemove": "Supprimer {{language}}",
  "settings.sub.hiPreference": "Malentendant",
  "settings.sub.forcedOnly": "Sous-titres forcés uniquement",
  "settings.sub.minScoreSeries": "Score minimum pour les séries",
  "settings.sub.minScoreMovie": "Score minimum pour les films",
  "settings.sub.minScoreHelp":
    "Les sous-titres en dessous de ce score sont ignorés. Les séries nécessitent un seuil plus élevé car la correspondance au niveau de l'épisode doit être exacte.",
  "settings.sub.searchInterval": "Intervalle de recherche (heures)",
  "settings.sub.autoDownload": "Téléchargement automatique à l'importation",
  "settings.sub.excludeAi": "Exclure les sous-titres traduits par l'IA",
  "settings.sub.excludeMachine":
    "Exclure les sous-titres traduits automatiquement",
  "settings.sub.syncEnabled":
    "Corriger automatiquement le timing des sous-titres",
  "settings.sub.syncEnabledHelp":
    "Utilise l'analyse audio pour corriger les décalages de timing dans les sous-titres téléchargés.",
  "settings.sub.syncThresholdSeries":
    "Correction automatique en dessous de ce score (série)",
  "settings.sub.syncThresholdMovie":
    "Correction automatique en dessous de ce score (films)",
  "settings.sub.syncThresholdHelp":
    "Les sous-titres à faible score sont plus susceptibles d'avoir des problèmes de timing. Les sous-titres supérieurs à ce score sont supposés être au bon moment.",
  "settings.sub.syncMaxOffset": "Correction maximale (secondes)",
  "settings.sub.syncMaxOffsetHelp":
    "Ignorez les changements de timing supérieurs à cette valeur pour éviter d'endommager un sous-titre qui est probablement déjà suffisamment proche.",
  "settings.sub.syncPluginRequiredTitle":
    "Synchronisation avancée des sous-titres requise",
  "settings.sub.syncPluginRequiredDescription":
    "Installez {{plugin}} pour débloquer les paramètres de correction automatique du minutage.",
  "settings.sub.syncPluginLoadingCatalog":
    "Vérification du catalogue de plugins…",
  "settings.sub.syncPluginInstall": "Installer le plugin",
  "settings.sub.syncPluginInstalling": "Installation…",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync n'est pas disponible dans le catalogue de plugins.",
  "settings.sub.syncPluginBlocked":
    "Enhanced Subtitle Sync ne peut pas être installé : {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync est installé mais désactivé. Activez-le dans Plugins pour utiliser la correction du minutage.",
  "settings.sub.syncPluginInstalled": "{{plugin}} installé",
  "settings.sub.syncPluginLoadFailed":
    "Impossible de charger le catalogue de plugins.",
  "settings.sub.syncPluginInstallFailed":
    "Impossible d'installer {{plugin}} : {{error}}",
  "settings.postProcessing": "Post-traitement",
  "settings.pp.title": "Scripts de post-traitement",
  "settings.pp.description":
    "Les scripts s'exécutent automatiquement après l'importation du média. Les scripts de blocage s'exécutent par ordre de priorité. Les scripts Fire-and-Forget s'exécutent en parallèle sans retarder le pipeline d'importation.",
  "settings.pp.noScripts": "Aucun script de post-traitement configuré.",
  "settings.pp.name": "Nom du script",
  "settings.pp.namePlaceholder": "par ex. Notifier Plex",
  "settings.pp.descriptionLabel": "Description",
  "settings.pp.descriptionPlaceholder": "Que fait ce script ?",
  "settings.pp.scriptType": "Type de script",
  "settings.pp.filePath": "Chemin du fichier",
  "settings.pp.filePathHelp":
    "Chemin d'accès à un script exécutable sur le serveur.",
  "settings.pp.blocking": "Blocage",
  "settings.pp.fireAndForget": "Feu et oublier",
  "settings.pp.executionMode": "Mode d'exécution",
  "settings.pp.timeout": "Délai d'expiration (secondes)",
  "settings.pp.timeoutLabel": "Délai d'expiration",
  "settings.pp.priority": "Priorité",
  "settings.pp.priorityHelp": "Le numéro inférieur s'exécute en premier.",
  "settings.pp.facets": "S'applique à",
  "settings.pp.debug": "Capturer la sortie du script",
  "settings.pp.runHistory": "Historique d'exécution",
  "settings.pp.noRuns": "Aucune exécution pour l’instant.",
  "settings.pp.outputNotCaptured":
    "Sortie non capturée. Activez le mode débogage sur ce script pour voir la sortie.",
  "settings.pp.envHeading": "Variables d'environnement",
  "settings.pp.envDescription":
    "Les scripts reçoivent un contenu JSON dans SCRYER_METADATA, ainsi que les variables pratiques ci-dessous. Les valeurs peuvent être null lorsque Scryer ne les connaît pas.",
  "settings.pp.created": "Script créé.",
  "settings.pp.updated": "Script mis à jour.",
  "settings.pp.deleted": "Script supprimé.",
  "settings.pp.toggled": "Script {{state}}.",
  "settings.pp.createNewScript": "Créer un script",
  "settings.pp.confirmDiscardTitle":
    "Abandonner les modifications du script de post-traitement en cours ?",
  "settings.pp.confirmDiscardDescription":
    "Vos modifications du script de post-traitement en cours seront perdues.",
  "settings.pp.inlineShellConfirmTitle": "Autoriser le script shell intégré ?",
  "settings.pp.inlineShellConfirmDescription":
    "Les scripts de post-traitement intégrés s'exécutent via le shell du serveur après les importations. N'enregistrez que des scripts que vous avez relus et auxquels vous faites confiance.",
  "settings.pp.inlineShellConfirm": "Autoriser le shell intégré",
  "settings.plugins": "Plugins",
  "settings.scripts": "Scripts",
  "settings.pluginRuntimeMemoryEstimate":
    "Estimation de la mémoire utilisée par l'environnement d'exécution des plugins",
  "settings.pluginsRefresh": "Actualiser le registre",
  "settings.pluginAutoUpdateEnabled":
    "Mettre à jour automatiquement les correctifs des plugins",
  "settings.pluginAutoUpdateEnabledHelp":
    "Lorsque cette option est activée, la tâche planifiée « Plugin Catalog Refresh » (ou son exécution manuelle) met à jour les plugins officiels vers leur dernière version corrective, p. ex. 1.0.1 → 1.0.2, et installe les versions optimisées de la version installée lorsqu’il en existe une. Les versions mineures et majeures restent à la charge de l’opérateur.",
  "settings.pluginsUpdateAll": "Tout mettre à jour",
  "settings.pluginsUpdatingAll": "Mise à jour de tout…",
  "settings.host": "Hôte",
  "settings.port": "Port",
  "settings.baseUrl": "URL de base",
  "settings.externalUrl": "URL externe",
  "settings.externalUrlHint":
    "URL accessible depuis le navigateur, utilisée pour les liens de lecture Jellyfin ou Emby.",
  "label.watchIn": "Regarder dans",
  "settings.pluginsInstalled": "Installés",
  "settings.pluginsAvailable": "Disponibles",
  "settings.pluginsNoInstalled": "Aucun plugin installé.",
  "settings.pluginsNoAvailable": "Aucun plugin ne correspond au filtre actuel.",
  "settings.pluginsNoPlugins":
    "Aucun plugin trouvé. Actualisez le registre pour vérifier les plugins disponibles.",
  "settings.pluginAllCategories": "Toutes les catégories",
  "settings.pluginCategoryIndexer": "Indexeur",
  "settings.pluginCategoryUsenetIndexer": "Indexeur Usenet",
  "settings.pluginCategoryTorrentIndexer": "Indexeur torrent",
  "settings.pluginCategoryDownloadClient": "Client de téléchargement",
  "settings.pluginCategoryArchiveExtractor": "Extraction d’archives",
  "settings.pluginCategoryNotification": "Notification",
  "settings.pluginCategorySubtitleProvider": "Fournisseur de sous-titres",
  "settings.pluginOfficialOnly": "Officiels uniquement",
  "settings.pluginInstall": "Installer",
  "settings.pluginInstalling": "Installation…",
  "settings.pluginInstallDownloading": "Téléchargement",
  "settings.pluginInstallVerifying": "Vérification",
  "settings.pluginInstallInstalling": "Installation",
  "settings.pluginUninstall": "Désinstaller",
  "settings.pluginRevertToBundled": "Revenir à l’intégrée",
  "settings.pluginRevert": "Revenir",
  "settings.pluginUninstallWarning":
    "La désinstallation de ce plugin supprime définitivement tous ses paramètres. Pour conserver vos paramètres, désactivez plutôt le plugin.",
  "settings.pluginRevertToBundledWarning":
    "Cela supprime la surcharge téléchargée pour « {{name}} » et rétablit le plugin intégré.",
  "settings.pluginBuiltin": "Intégré",
  "settings.pluginInstalled": "Installé",
  "settings.pluginOfficial": "Officiel",
  "settings.pluginVerifiedCommunity": "Communauté vérifiée",
  "settings.pluginUnverified": "Non vérifié",
  "settings.pluginOverride": "Surcharge",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Mise à jour : v{{version}}",
  "settings.pluginUpgrade": "Mettre à niveau vers v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "Build optimisé disponible",
  "settings.pluginInstallOptimizedBuild": "Installer le build optimisé",
  "status.pluginInstalled": "Plugin « {{name}} » installé.",
  "status.pluginInstallAlreadyInProgress":
    "Le plugin « {{name}} » est déjà en cours d’installation ou de mise à niveau.",
  "status.pluginInstallFailedWithReason":
    "Échec de l'installation du plugin « {{name}} » : {{reason}}",
  "status.pluginRevertedToBundled":
    "Le plugin « {{name}} » a été rétabli vers la version intégrée.",
  "status.pluginUninstalled": "Plugin « {{name}} » désinstallé.",
  "status.pluginUpgraded":
    "Plugin « {{name}} » mis à niveau vers v{{version}}.",
  "status.pluginsUpgradeQueued":
    "Mises à niveau en file d'attente pour {{count}} plugins.",
  "status.pluginAutoUpdateSettingsSaved":
    "Paramètre de mise à jour automatique des plugins enregistré.",
  "status.pluginToggled": "Plugin « {{name}} » {{state}}.",
  "status.catalogRefreshed": "Catalogue de plugins actualisé.",
  "form.indexerNamePlaceholder": "Mon indexeur Newznab",
  "form.indexerRateLimitSeconds":
    "Nombre minimal de secondes entre les requêtes",
  "form.indexerRateLimitSecondsPlaceholder": "Aucun délai",
  "form.indexerRateLimitSecondsInvalid":
    "Le nombre minimal de secondes entre les requêtes doit être un nombre entier, ou vide pour aucun délai.",
  "form.indexerMaxQueriesPerMinute": "Requêtes maximales par minute",
  "form.indexerMaxQueriesPerMinutePlaceholder": "Aucune limite",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Le nombre maximal de requêtes par minute doit être un nombre entier d'au moins 1, ou vide pour aucune limite.",
  "form.indexerMaxRequestsPerMonth": "Requêtes maximales par mois",
  "form.indexerMaxGrabsPerMonth": "Récupérations maximales par mois",
  "form.indexerMonthlyLimitPlaceholder": "Aucune limite",
  "form.indexerMonthlyLimitHelp":
    "Ne compte que le trafic observé par cette instance Scryer. Une récupération est réservée avant le téléchargement de la release et reste comptée si son résultat est incertain. Les limites sont réinitialisées à 00:00 UTC le premier jour de chaque mois.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Le nombre maximal de requêtes par mois doit être un nombre entier d'au moins 1, ou vide pour aucune limite.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Le nombre maximal de récupérations par mois doit être un nombre entier d'au moins 1, ou vide pour aucune limite.",
  "form.providerTypePlaceholder": "Type de fournisseur",
  "form.subtitleProviderValidation":
    "Le nom et le type de fournisseur sont obligatoires.",
  "form.subtitleProviderFacetsRequired":
    "Sélectionnez au moins un type de contenu. Scryer n'interroge jamais un fournisseur qui n'en a aucun.",
  "form.apiKeyInputPlaceholder": "clé API",
  "form.apiKeyStoredPlaceholder": "enregistrée (laissez vide pour conserver)",
  "form.usernamePlaceholder": "nom d'utilisateur",
  "form.passwordPlaceholder": "mot de passe",
  "form.newPasswordPlaceholder": "nouveau mot de passe",
  "form.indexerValidation":
    "Le nom, le type de fournisseur et l'URL de base sont requis.",
  "qualityProfile.noProfilesFound": "Aucun profil trouvé.",
  "qualityProfile.createNewProfile": "Créer un profil de qualité",
  "qualityProfile.editProfile": "Modifier le profil de qualité",
  "qualityProfile.confirmDiscardTitle":
    "Abandonner les modifications du profil de qualité en cours ?",
  "qualityProfile.confirmDiscardDescription":
    "Vos modifications du profil de qualité en cours seront perdues.",
  "qualityProfile.profileNameLabel": "Nom du profil",
  "qualityProfile.qualityTiersAndArchival":
    "Paliers de qualité et qualité d'archivage",
  "qualityProfile.qualityPreference": "Préférence de qualité",
  "qualityProfile.noQualityTiersSelected":
    "Aucun palier de qualité sélectionné.",
  "qualityProfile.removeQualityTier": "Retirer le palier de qualité {{value}}",
  "qualityProfile.addQualityTier": "Ajouter {{value}} à la sélection",
  "qualityProfile.availableQualityTiers": "Paliers de qualité disponibles",
  "qualityProfile.allQualityTiersSelected":
    "Tous les paliers de qualité connus sont sélectionnés.",
  "qualityProfile.archivalQuality": "Qualité d'archivage",
  "qualityProfile.archivalQualityInfo":
    "Le niveau de qualité à conserver pour la rétention à long terme. Scryer peut d'abord télécharger une qualité supérieure si aucune qualité d'archivage n'existe encore, puis la remplacer lorsque la version en qualité d'archivage est trouvée.",
  "qualityProfile.qualityTiers": "Paliers de qualité",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR autorisé",
  "qualityProfile.detectedHdrAllowedInfo":
    "Autoriser les versions détectées comme HDR (HDR10, HLG, Dolby Vision, etc.). Remarque : de nombreux noms de versions n'incluent pas explicitement HDR, cela ne garantit donc pas que les versions HDR soient filtrées.",
  "qualityProfile.allowUnknownQuality": "Qualité inconnue autorisée",
  "qualityProfile.allowUnknownQualityInfo":
    "Autoriser les versions dont la qualité ne peut être identifiée par les règles d'analyse. Cela peut aider avec les encodes inhabituels mais peut permettre des correspondances de faible confiance.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Autoriser les versions Dolby Vision. Certains écrans ne peuvent pas restituer correctement le contenu Dolby Vision, ce qui peut ne pas convenir à tout le monde.",
  "qualityProfile.preferRemux": "Remux préféré",
  "qualityProfile.preferRemuxInfo":
    "Les remux sont des copies en qualité intégrale du média physique. Principalement utile avec la persona Audiophile.",
  "qualityProfile.allowBdDisk": "Disque BD",
  "qualityProfile.allowBdDiskInfo":
    "Autoriser les versions image BD/Disc (versions de type ISO/disque Blu-ray) à passer le profil.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Mises à niveau autorisées",
  "qualityProfile.allowUpgradesInfo":
    "Permettre le remplacement ultérieur des copies gérées par une meilleure correspondance, sans jamais dépasser la qualité d'archivage sélectionnée.",
  "qualityProfile.sourceAllowlist": "Sources",
  "qualityProfile.videoCodecAllowlist": "Codecs vidéo",
  "qualityProfile.audioCodecAllowlist": "Codecs audio",
  "qualityProfile.sourceAllowlistInfo":
    "N'autoriser que les versions correspondant à l'une des sources sélectionnées (par exemple, WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "Aucun blocage de source appliqué par défaut.",
  "qualityProfile.videoCodecAllowlistInfo":
    "N'autoriser que les versions encodées avec l'un de ces codecs vidéo.",
  "qualityProfile.videoCodecBlocklistDefault":
    "Aucun codec vidéo bloqué par défaut.",
  "qualityProfile.audioCodecAllowlistInfo":
    "N'autoriser que les versions avec des codecs audio correspondants.",
  "qualityProfile.audioCodecBlocklistDefault":
    "Aucun codec audio bloqué par défaut.",
  "qualityProfile.noSelectedItems": "Aucun sélectionné.",
  "qualityProfile.aboutSection": "À propos de {{title}}",
  "qualityProfile.useDefaultQualityFallback":
    "Utiliser la qualité par défaut de repli",
  "qualityProfile.defaultCategoryProfiles": "Profils de catégorie par défaut",
  "qualityProfile.scoringAndPreferences": "Scoring et préférences",
  "qualityProfile.scoringAndPreferencesInfo":
    "Contrôlez le classement et le filtrage des versions. Définissez une persona de scoring, des préférences et le comportement de mise à niveau.",
  "qualityProfile.facetPersonaUseDefault": "Utiliser le défaut",
  "qualityProfile.scoringPersona": "Persona de scoring",
  "qualityProfile.scoringPersonaInfo":
    "Pondérations de scoring prédéfinies qui priorisent différentes qualités de version. Balanced est recommandé pour la plupart des utilisateurs.",
  "qualityProfile.personaBalanced": "Équilibré",
  "qualityProfile.personaAudiophile": "Audiophile",
  "qualityProfile.personaEfficient": "Efficace",
  "qualityProfile.personaCompatible": "Compatible",
  "qualityProfile.scoringOverrides": "Modifications du scoring",
  "qualityProfile.scoringOverridesInfo":
    "Remplacez des comportements de scoring spécifiques indépendamment de la persona sélectionnée. Laissez sur « Par défaut » pour utiliser le réglage de la persona.",
  "qualityProfile.overrideAllowX265Non4k": "Autoriser x265 hors 4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Autoriser les versions encodées x265/HEVC à des résolutions inférieures à 4K. Certains appareils ont des difficultés avec x265 à basse résolution.",
  "qualityProfile.overrideBlockDvNoFallback": "Bloquer DV sans repli",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Bloquer les versions Dolby Vision qui n'ont pas de couche de repli HDR10, ce qui peut apparaître vert/violet sur les écrans non DV.",
  "qualityProfile.overridePreferCompact": "Préférer les encodes compacts",
  "qualityProfile.overridePreferCompactInfo":
    "Récompenser les encodes plus petits et économes en bande passante. Utile pour un stockage limité ou le streaming sur des connexions lentes.",
  "qualityProfile.overridePreferLossless": "Préférer l'audio sans perte",
  "qualityProfile.overridePreferLosslessInfo":
    "Donner des points bonus aux versions avec pistes audio sans perte (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "Bloquer les upscales IA",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Bloquer les versions qui ont été upscalées par IA. Ces versions ont souvent des artefacts et ne sont pas en résolution native réelle.",
  "qualityProfile.cutoffTier": "Palier de cutoff",
  "qualityProfile.cutoffTierInfo":
    "Arrêter les mises à niveau une fois ce palier de qualité (ou mieux) atteint. Évite les re-téléchargements inutiles.",
  "qualityProfile.cutoffNone": "Pas de cutoff",
  "qualityProfile.minScoreToGrab": "Score minimum pour récupérer",
  "qualityProfile.minScoreToGrabInfo":
    "Ne récupérer que les versions atteignant ou dépassant ce seuil. Laissez vide pour aucun minimum.",
  "qualityProfile.minScorePlaceholder": "Pas de minimum",
  "qualityProfile.confirmDeleteTitle": "Supprimer le profil de qualité",
  "qualityProfile.confirmDeleteDescription":
    "Êtes-vous sûr de vouloir supprimer le profil de qualité « {{name}} » ? Cela ne peut pas être annulé.",
  "qualityProfile.deleteDisabledInUse":
    "Ce profil est en cours d'utilisation. Supprimez-le de tous les titres et catégories par défaut avant de le supprimer.",
  "episode.details": "Détails",
  "episode.search": "Rechercher",
  "episode.blocklist": "Liste de blocage",
  "episode.overview": "Aperçu",
  "episode.fileOnDisk": "Fichier sur le disque",
  "episode.airDate": "Date de diffusion",
  "episode.numberLabel": "Épisode",
  "episode.quality": "Qualité",
  "episode.missing": "Manquant",
  "episode.noBlockedReleases":
    "Aucune publication bloquée n'a été enregistrée pour cet épisode.",
  "episode.untitledRelease": "Publication sans titre",
  "episode.filler": "Remplissage",
  "episode.recap": "Récapitulatif",
  "episode.titleTba": "À annoncer",
  "episode.special": "Spécial",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternatif",
  "seasonSection.seasonSearchResults": "Résultats de recherche pour {{season}}",
  "seasonSection.noEpisodeRecords":
    "Aucun épisode enregistré pour cette saison.",
  "seriesOverview.selectColumn": "Sélection",
  "seriesOverview.layoutSeasonOther": "Autres épisodes",
  "seriesOverview.officialEpisodeNumber": "Numéro officiel : {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Sélectionner {{name}}",
  "seriesOverview.selectSeasonForDelete":
    "Sélectionner tous les épisodes de {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles":
    "Supprimer {{count}} sélectionné(s)",
  "seriesOverview.deleteEpisodeFilesTitle":
    "Supprimer les fichiers d'épisodes sélectionnés",
  "seriesOverview.deleteEpisodeFilesDescription":
    "Cette action supprime définitivement les fichiers sur le disque des épisodes sélectionnés. Les épisodes eux-mêmes sont conservés.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{files}} fichiers sur {{episodes}} épisodes",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "{{count}} fichiers n'ont pas pu être prévisualisés et risquent de ne pas être supprimés.",
  "mediaFile.pendingScan": "Analyse en attente",
  "mediaFile.scanFailed": "Échec de l'analyse",
  "mediaFile.reviewRequired": "Examen requis",
  "mediaFile.discReviewInventory":
    "Titres de la dernière inspection. La sélection enregistrée et les correspondances d'épisodes restent en place jusqu'à ce que vous enregistriez un choix validé.",
  "scoring.current": "Score actuel",
  "scoring.score": "Score",
  "scoring.previous": "Score précédent",
  "scoring.change": "Variation",
  "scoring.decision": "Décision",
  "scoring.manualOverride": "Sélection manuelle",
  "scoring.needsRefresh": "À actualiser",
  "scoring.timeSensitive": "Dépend du temps",
  "scoring.customRule": "Règle personnalisée",
  "scoring.systemRule": "Règle système",
  "scoring.rejected": "Rejetée",
  "scoring.refreshOne": "Actualiser le score",
  "scoring.refreshSelected": "Actualiser les scores",
  "scoring.refreshFailed":
    "Impossible d'actualiser les scores. Vérifiez votre sélection et vos permissions.",
  "mediaFile.primary": "Principal",
  "mediaFile.additional": "Supplémentaire",
  "mediaFile.makePrimary": "Définir comme principal",
  "mediaFile.audioCount": "{{count}} audio",
  "mediaFile.commentary": "Commentaire",
  "mediaFile.audioDescription": "Audiodescription",
  "mediaFile.hearingImpaired": "Malentendants",
  "mediaFile.program": "Programme {{id}}",
  "mediaFile.discTitle": "Titre de lecture du disque",
  "mediaFile.discReviewAction": "Le disque nécessite une attention",
  "mediaFile.discOutcomeAutomatic":
    "Lecture du titre {{id}} ({{duration}}), choisi automatiquement comme le titre complet le plus long.",
  "mediaFile.discOutcomeManual":
    "Lecture du titre {{id}} ({{duration}}), choisi par vous. La sélection automatique est désactivée pour ce disque.",
  "mediaFile.discOutcomeUnselected":
    "Aucun titre lisible n'a pu être choisi. Choisissez-en un ci-dessous.",
  "mediaFile.discOutcomeIncomplete":
    "L'inspection du titre choisi n'est pas terminée ({{status}}). Choisissez un titre complet ou revérifiez le fichier.",
  "mediaFile.discChooseTitle": "Titre à lire",
  "mediaFile.discAutomaticCurrent": "Actuellement le titre {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} chapitre(s)",
  "mediaFile.discTitleAudioCount": "{{count}} piste(s) audio",
  "mediaFile.discTitleNotSelectable": "Inspection {{status}}",
  "mediaFile.discTitleMissing": "N'est plus sur le disque",
  "mediaFile.discPlaying": "En lecture",
  "mediaFile.discUseTitle": "Utiliser ce titre",
  "mediaFile.discStreamsAndChapters": "Flux et chapitres",
  "mediaFile.discTechnicalDetails": "Détails techniques",
  "mediaFile.discTitleIdentity": "Titre {{id}}",
  "mediaFile.discInspectTitles": "Inspecter les flux et chapitres des titres",
  "mediaFile.discAngleInventory":
    "{{count}} angle(s). L'inspection du média porte sur le premier angle lorsqu'il est disponible.",
  "mediaFile.discTitleAliases": "Identifiants de titre équivalents : {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "L'inspection de ce titre a atteint son budget d'analyse.",
  "mediaFile.discTitleStreams": "Flux du titre",
  "mediaFile.discTitleStreamsUnknown":
    "Aucune métadonnée de flux n'a été récupérée pour ce titre.",
  "mediaFile.discTitleChapters": "Chapitres du titre",
  "mediaFile.discTitleChaptersUnknown":
    "Aucune métadonnée de chapitre n'a été récupérée pour ce titre.",
  "mediaFile.discChapterIdentity": "Chapitre {{id}}",
  "mediaFile.discEpisodeMapping": "Associer les titres du disque aux épisodes",
  "mediaFile.discMappingScope":
    "Choisissez un épisode pour chaque titre de lecture du disque. Les titres non associés ne rendent aucun épisode disponible. L'ISO reste un seul fichier.",
  "mediaFile.discMappingSave": "Enregistrer les correspondances d'épisodes",
  "mediaFile.discMappingFailed":
    "Impossible d'enregistrer les correspondances d'épisodes",
  "mediaFile.discMappingLoading": "Chargement des épisodes…",
  "mediaFile.discMappingNone": "Aucun épisode",
  "mediaFile.discAutomatic": "Automatique : titre valide le plus long",
  "mediaFile.discSaving": "Inspection du titre…",
  "mediaFile.discSelectionFailed":
    "Impossible d'enregistrer la sélection du titre du disque",
  "mediaFile.analysisHeading": "Inspection du média {{status}}",
  "mediaFile.analysisLatestInspection":
    "Dernière inspection {{status}} le {{time}}",
  "mediaFile.analysisPreviousRetained":
    "L'inspection enregistrée précédente est conservée.",
  "mediaFile.analysisNoneSaved":
    "Aucune inspection n'a été enregistrée pour ce fichier.",
  "mediaFile.analysisBudgetExhausted": "Le budget d'inspection a été épuisé.",
  "mediaFile.analysisSummary":
    "Durée {{duration}} · global {{overall}} · vidéo {{video}}",
  "mediaFile.analysisBudgetStopped":
    "L'inspection s'est arrêtée à son budget d'analyse.",
  "mediaFile.analysisProgram": "Programme {{id}}",
  "mediaFile.analysisProgramStreams": "flux {{ids}}",
  "mediaFile.analysisSelected": "sélectionné",
  "mediaFile.analysisChapters": "Chapitres",
  "mediaFile.analysisAttachments": "Pièces jointes",
  "mediaFile.analysisUnknownType": "type inconnu",
  "mediaFile.analysisBytes": "{{count}} octets",
  "mediaFile.analysisCaptionService":
    "Service de sous-titres {{standard}} {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "langue inconnue",
  "mediaFile.streamUnknownCodec": "codec inconnu",
  "mediaFile.streamLanguage": "Langue",
  "mediaFile.streamProfileLevel": "Profil / niveau",
  "mediaFile.streamBitrate": "Débit",
  "mediaFile.streamEstimatedBitrate": "Débit estimé",
  "mediaFile.streamDimensions": "Dimensions",
  "mediaFile.streamPixelFormat": "Format de pixel / profondeur",
  "mediaFile.streamFieldOrder": "Ordre des trames",
  "mediaFile.streamAspectRotation": "Format d'image / rotation",
  "mediaFile.streamDeclaredFrameRate": "Fréquence d'images déclarée",
  "mediaFile.streamObservedFrameRate": "Fréquence d'images observée",
  "mediaFile.streamVfrUnknown": "fréquence d'images variable inconnue",
  "mediaFile.streamVfrObserved": "fréquence d'images variable observée",
  "mediaFile.streamVfrNotObserved": "fréquence d'images constante",
  "mediaFile.streamHdr": "Signaux HDR",
  "mediaFile.streamNoHdr": "aucun",
  "mediaFile.streamColor": "Primaires / transfert / matrice de couleur",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Luminance de mastering",
  "mediaFile.streamDolbyVision": "Profil / compatibilité Dolby Vision",
  "mediaFile.streamChannels": "Canaux / disposition",
  "mediaFile.streamSampleRate": "Fréquence / format d'échantillonnage",
  "mediaFile.streamSampleDepth": "Profondeur d'échantillonnage",
  "mediaFile.streamUnknownLayout": "disposition inconnue",
  "mediaFile.diagnose": "Inspecter les en-têtes structurels",
  "mediaFile.diagnosing": "Inspection des en-têtes…",
  "mediaFile.diagnosticsFailed": "Impossible d'inspecter ce fichier",
  "mediaFile.diagnosticsScope":
    "L'échantillonnage limité des en-têtes ne valide pas chaque paquet ni le contenu image et audio décodé.",
  "mediaFile.diagnosticsRead": "{{bytes}} octets lus en {{milliseconds}} ms",
  "mediaFile.diagnosticsSamples":
    "{{packets}} paquets de transport et {{frames}} en-têtes de trame échantillonnés",
  "mediaFile.diagnosticsCoverage": "{{percent}} % des octets source inspectés",
  "mediaFile.diagnosticsRanges": "Plages d'octets inspectées",
  "mediaFile.diagnosticsTruncated":
    "Certaines plages ou certains avertissements ont été omis, car la limite du rapport a été atteinte.",
  "mediaFile.subtitleCount": "{{count}} sous-titres",
  "mediaFile.delete": "Supprimer le fichier",
  "mediaFile.markBad": "Marquer comme défectueux",
  "mediaFile.markBadFile": "Marquer comme défectueux : {{file}}",
  "mediaFile.numberedVersion": "Version du fichier {{number}}",
  "mediaFile.markBadDescription":
    "Signaler {{file}} comme défectueux. Les règles de signalement ou un opérateur décident de la suite.",
  "mediaFile.markBadOnly": "Marquer comme défectueux uniquement",
  "mediaFile.markBadOnlyHint":
    "Conserver le fichier sur le disque et le marquer comme défectueux, afin que le même fichier ne soit pas réimporté pour ce titre.",
  "mediaFile.markBadDeleteSearch":
    "Marquer comme défectueux, supprimer et rechercher",
  "mediaFile.markBadDeleteSearchHint":
    "Demander également à un opérateur de supprimer le fichier et de rechercher un remplacement.",
  "mediaFile.markBadReason": "Quel est le problème avec ce fichier ?",
  "mediaIssue.reasonLabel": "Motif",
  "mediaIssue.reason.corrupted": "Ne se lit pas, ou se lit avec des défauts",
  "mediaIssue.reason.wrongContent": "Mauvais film ou épisode",
  "mediaIssue.reason.wrongLanguage": "Mauvaise langue audio",
  "mediaIssue.reason.audioOutOfSync": "Audio désynchronisé",
  "mediaIssue.reason.poorQuality":
    "Bien pire que ce que sa qualité laisse penser",
  "mediaIssue.reason.other": "Autre chose",
  "mediaFile.submitBadReport": "Envoyer le signalement",
  "mediaFile.markBadSubmitted": "Signalement de média défectueux envoyé",
  "mediaFile.markBadApplied": "Fichier marqué comme défectueux",
  "mediaFile.markBadDeleting":
    "Fichier marqué comme défectueux. Suppression et recherche d’un remplacement en cours.",
  "mediaFile.markBadSubmitFailed":
    "Le signalement n'a pas pu être envoyé. Vérifiez que cette version est toujours disponible, puis réessayez.",
  "mediaIssue.reviewTitle": "Examen des médias défectueux",
  "mediaIssue.reviewHint":
    "Un fichier marqué comme défectueux peut être démarqué depuis les releases bloquées de son titre.",
  "mediaIssue.library": "Bibliothèque",
  "mediaIssue.reviewStatus": "État de l'examen",
  "mediaIssue.pending": "En attente d'examen",
  "mediaIssue.approved": "Accepté",
  "mediaIssue.rejected": "Rejeté",
  "mediaIssue.canceled": "Annulé",
  "mediaIssue.allReports": "Tous les signalements",
  "mediaIssue.noPending":
    "Aucun signalement en attente d'examen dans cette bibliothèque.",
  "mediaIssue.noReports":
    "Aucun signalement de média défectueux dans cette bibliothèque.",
  "mediaIssue.reportsFailed":
    "Impossible de charger les signalements. Actualisez pour réessayer.",
  "mediaIssue.previousPage": "Page précédente",
  "mediaIssue.nextPage": "Page suivante",
  "mediaIssue.viewReport": "Voir le signalement",
  "mediaIssue.hideReport": "Masquer le signalement",
  "mediaIssue.episodes": "Épisodes",
  "mediaIssue.requestedAction": "Action demandée",
  "mediaIssue.approvedAction": "Action effectuée",
  "mediaIssue.executionError": "Erreur d'exécution",
  "mediaIssue.notStarted": "Aucune action lancée",
  "mediaIssue.blocked": "Marqué comme défectueux",
  "mediaIssue.deleting": "Suppression",
  "mediaIssue.deleteFailed": "Échec de la suppression",
  "mediaIssue.noEligibleRelease": "Aucune release de remplacement éligible",
  "mediaIssue.downloadQueued":
    "Téléchargement de remplacement en file d'attente",
  "mediaIssue.replacementImported": "Remplacement importé",
  "mediaIssue.searching": "Recherche d'un remplacement",
  "mediaIssue.delete": "Supprimer",
  "mediaIssue.deleteTitle": "Supprimer ce fichier et relancer la recherche ?",
  "mediaIssue.deleteHint":
    "Le fichier est marqué comme défectueux et supprimé, ainsi que toute copie restée dans son dossier de téléchargement. Scryer recherche ensuite un remplacement.",
  "mediaIssue.deleteRecycleHint":
    "Le fichier est marqué comme défectueux et déplacé dans la corbeille, ainsi que toute copie restée dans son dossier de téléchargement. Scryer recherche ensuite un remplacement.",
  "mediaIssue.deletePermanentHint":
    "La corbeille est désactivée. Le fichier est marqué comme défectueux et supprimé définitivement, ainsi que toute copie restée dans son dossier de téléchargement. Scryer recherche ensuite un remplacement.",
  "mediaIssue.deleteAndSearch": "Supprimer et rechercher",
  "mediaIssue.markBadKeepFile":
    "Marquer comme défectueux, conserver le fichier",
  "mediaIssue.markBadTitle": "Marquer ce fichier comme défectueux ?",
  "mediaIssue.markBadHint":
    "Le fichier reste sur le disque. Le même fichier ne sera pas réimporté pour ce titre.",
  "mediaIssue.rejectTitle": "Rejeter ce signalement ?",
  "mediaIssue.hardLinkedPair":
    "Ce fichier est un lien physique vers sa copie dans le dossier de téléchargement : les deux noms désignent les mêmes données. La suppression ne libère l'espace que si les deux noms disparaissent. Supprimez les deux noms, ou annulez.",
  "mediaIssue.deleteBothNames": "Supprimer les deux noms",
  "mediaIssue.unexpectedPreviewScope":
    "L'aperçu n'identifie pas exactement un fichier multimédia ; ce fichier ne peut donc pas être supprimé.",
  "mediaIssue.reviewSaved":
    "Examen enregistré. Passez à Tous les signalements pour voir l'état de son exécution.",
  "mediaIssue.recycleBinUnavailable":
    "La corbeille est activée mais inutilisable ; rien n'a donc été supprimé. Vérifiez ses paramètres, ou marquez le fichier comme défectueux et conservez-le.",
  "mediaIssue.remediationUnavailable":
    "Ce signalement n'est pas éligible à l'action sélectionnée.",
  "mediaIssue.reportedFileChanged":
    "Le fichier signalé ne correspond plus au signalement. Demandez un nouveau signalement sur le fichier actuel.",
  "mediaIssue.reject": "Rejeter",
  "mediaIssue.rejectHint":
    "Le fichier n'est pas marqué comme défectueux et rien ne change sur le disque.",
  "subtitle.batchProgress":
    "Recherche de sous-titres : {{completed}} sur {{total}} traités.",
  "subtitle.batchCompleted":
    "Recherche de sous-titres terminée : {{downloaded}} téléchargés, {{warnings}} éléments avec avertissements.",
  "subtitle.batchRunFailed":
    "La recherche de sous-titres a échoué. Consultez les détails de la tâche et réessayez.",
  "subtitle.batchSearch": "Rechercher des sous-titres",
  "subtitle.batchQueued":
    "Recherche de sous-titres mise en file d'attente en arrière-plan.",
  "subtitle.batchFailed":
    "Impossible de mettre en file d'attente la recherche de sous-titres.",
  "subtitle.batchSelectionInvalid":
    "Sélectionnez entre un et 1000 épisodes de la même série.",
  "subtitle.batchLanguagesRequired":
    "Configurez les langues de sous-titres souhaitées avant de lancer la recherche.",
  "subtitle.batchAlreadyRunning":
    "Un lot de sous-titres d'épisodes est déjà en cours.",
  "subtitle.search": "Rechercher des sous-titres",
  "subtitle.searching": "Recherche…",
  "subtitle.download": "Téléchargement",
  "subtitle.downloading": "Téléchargement...",
  "subtitle.noResults": "Aucun sous-titre trouvé",
  "subtitle.score": "Note",
  "subtitle.scoreWithValue": "Note : {{score}}",
  "subtitle.hearingImpaired": "Malentendants",
  "subtitle.forced": "Forcé",
  "subtitle.aiTranslated": "Traduit par IA",
  "subtitle.machineTranslated": "Traduit automatiquement",
  "subtitle.external": "Externe",
  "subtitle.manualSearch": "Recherche manuelle",
  "subtitle.providersRequiredTitle": "Fournisseur de sous-titres requis",
  "subtitle.providersRequiredBody":
    "Ajoutez et activez au moins un fournisseur de sous-titres avant de rechercher des sous-titres.",
  "subtitle.providersRequiredAction": "Ouvrir les fournisseurs de sous-titres",
  "subtitle.providerUnavailableTitle": "Service de sous-titres indisponible",
  "subtitle.providerUnavailableBody":
    "Le service de sous-titres est actuellement indisponible pour ce fichier.",
  "subtitle.subtitlesDisabledTitle":
    "Les téléchargements de sous-titres sont désactivés",
  "subtitle.subtitlesDisabledBody":
    "Activez les téléchargements de sous-titres dans les paramètres des sous-titres avant de rechercher des sous-titres.",
  "subtitle.blocklist": "Liste de blocage",
  "subtitle.blocklisted": "Sous-titre ajouté à la liste de blocage",
  "subtitle.deleted": "Sous-titre supprimé",
  "subtitle.onDisk": "Sur le disque",
  "subtitle.releaseInfo": "Version",
  "subtitle.provider": "Fournisseur",
  "subtitle.flags": "Indicateurs",
  "subtitle.synced": "Synchronisé",
  "settings.fillerPolicyLabel": "Politique pour les épisodes filler",
  "settings.fillerPolicyDownloadAll": "Télécharger tous les épisodes",
  "settings.fillerPolicySkipFiller": "Ignorer les épisodes filler",
  "settings.recapPolicyLabel": "Politique pour les épisodes récapitulatifs",
  "settings.recapPolicyDownloadAll": "Télécharger tous les épisodes",
  "settings.recapPolicySkipRecap": "Ignorer les épisodes récapitulatifs",
  "settings.releaseNumberingLabel": "Numérotation des releases",
  "settings.releaseNumberingAuto": "Auto",
  "settings.releaseNumberingOfficial": "Ordre officiel",
  "settings.releaseNumberingAlternate": "Ordre alternatif",
  "settings.releaseNumberingDvd": "Ordre DVD",
  "settings.releaseNumberingHelper":
    "Manière de lire les numéros d'épisode dans les noms de release.",
  "settings.libraryNumberingLabel": "Numérotation de la bibliothèque",
  "settings.libraryNumberingOfficial": "Saisons officielles",
  "settings.libraryNumberingCommunity": "Saisons de la communauté",
  "settings.libraryNumberingSameAsOfficial":
    "Identique à l'officielle pour cette série",
  "settings.libraryNumberingSwitchTitle":
    "Renommer les fichiers selon la nouvelle numérotation de la bibliothèque",
  "settings.libraryNumberingSwitched":
    "Numérotation de la bibliothèque modifiée",
  "settings.monitorSpecialsLabel": "Surveiller les spéciaux et OVA",
  "settings.monitorSpecialsDescription":
    "Surveiller automatiquement les épisodes spéciaux et les OVA lors de l'ajout d'anime",
  "settings.interSeasonMoviesLabel": "Films inter-saisons",
  "settings.interSeasonMoviesDescription":
    "Créer des entrées narratives pour les films canoniques entre les saisons",
  "settings.monitorFillerMoviesLabel": "Films de remplissage de moniteur",
  "settings.monitorFillerMoviesDescription":
    "Inclure les films classés comme remplissage dans la file d'attente de téléchargement",
  "settings.importModeLabel": "Mode d'importation",
  "settings.importModeDescription":
    "Choisissez si Scryer conserve le fichier côté téléchargement ou le retire après une importation vérifiée dans la bibliothèque.",
  "settings.importModeHardlinkCopy": "Lien physique / copie",
  "settings.importModeMove": "Déplacer",
  "settings.setPermissionsLinuxLabel": "Définir les permissions Unix",
  "settings.setPermissionsLinuxDescription":
    "Appliquer le mode de fichier et le groupe configurés lors des importations sous Unix. Les groupes numériques sont traités comme des GID.",
  "settings.fileChmodLabel": "chmod des fichiers",
  "settings.folderChmodLabel": "chmod des dossiers",
  "settings.chownGroupLabel": "Groupe propriétaire",
  "settings.fileChmodDeriveFromFolder": "Dériver du chmod des dossiers",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Écriture pour le propriétaire, lecture pour tous les autres",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Écriture pour le propriétaire et le groupe, lecture pour les autres",
  "settings.chmodPresetOwnerGroupWrite":
    "Écriture pour le propriétaire et le groupe",
  "settings.chmodPresetOwnerWriteGroupRead":
    "Écriture pour le propriétaire, lecture pour le groupe",
  "settings.chmodPresetEveryoneWrite": "Écriture pour tous",
  "settings.chmodPresetCustom": "Personnalisé",
  "settings.sidecarFilesTitle": "Fichiers sidecar",
  "settings.libraryFullHashBackfillTitle": "Hachage en arrière-plan",
  "settings.libraryFullHashBackfillLabel": "Hacher les fichiers la nuit",
  "settings.libraryFullHashBackfillDescription":
    "Lit chaque fichier de cette bibliothèque une fois, pendant la nuit, pour enregistrer l'empreinte complète de son contenu. Désactivez-le pour les bibliothèques sur des disques que vous laissez en veille ; l'empreinte d'un fichier n'est alors lue que lorsqu'un déplacement, une importation ou une vérification en a besoin.",
  "settings.libraryFullHashBackfillDisableTitle":
    "Désactiver le hachage nocturne ?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Désactiver cette option réduit la capacité de Scryer à garantir que certains déplacements de fichiers sont sûrs à 100 %.",
  "settings.libraryFullHashBackfillDisableConfirm": "Désactiver",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Hachage nocturne activé pour cette bibliothèque.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Hachage nocturne désactivé pour cette bibliothèque.",
  "settings.identityStorageTitle": "Identité et stockage",
  "settings.mediaProfilesTitle": "Profils de média",
  "settings.mediaProfilesHelp":
    "Laissez « Hériter de la valeur par défaut du catalogue » pour suivre le catalogue, ou remplacez-la par bibliothèque. La valeur résolue s'affiche sous chaque contrôle.",
  "settings.importBehaviorTitle": "Comportement d'importation",
  "settings.libraryUnsavedChanges": "Modifications non enregistrées",
  "settings.nfoWriteOnImportLabel": "Écrire les NFO à l'importation",
  "settings.nfoWriteOnImportDescription":
    "Écrire des fichiers de métadonnées .nfo compatibles Kodi/Jellyfin/Emby à côté des médias importés ; un fichier .nfo existant n'est jamais écrasé",
  "settings.plexmatchWriteOnImportLabel": "Écrire .plexmatch à l'importation",
  "settings.plexmatchWriteOnImportDescription":
    "Écrire des fichiers indicatifs Plex pour une correspondance de séries précise sans devinette de nom",
  "settings.minAvailabilityLabel": "Disponibilité minimum",
  "settings.minAvailability.default":
    "Utiliser la valeur par défaut de la bibliothèque",
  "settings.minAvailability.announced": "Annoncé",
  "settings.minAvailability.in_cinemas": "En salles",
  "settings.minAvailability.released": "Sorti",
  "status.titleRequired": "Le titre est requis.",
  "status.facetRequired": "Le type est requis.",
  "status.catalogAddSuccess": "{{name}} ajouté au catalogue.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} ajouté au catalogue. Recherche automatique mise en file d'attente.",
  "status.requestSubmitted": "Demande envoyée pour {{name}}.",
  "status.queueSuccess": "{{name}} mis en file d'attente",
  "status.primaryMovieFileUpdated": "Fichier principal du film mis à jour",
  "status.blocklistEntryCleared": "Release bloquée retirée",
  "status.episodeFilesDeleteQueued":
    "Suppression de {{count}} fichiers d'épisodes mise en file d'attente",
  "status.episodeFilesDeleted": "{{count}} fichiers d'épisodes supprimés",
  "status.mediaFileDeleteQueued":
    "Suppression du fichier multimédia mise en file d'attente",
  "status.mediaFileDeleted": "Fichier multimédia supprimé",
  "status.queuedLatest": "Dernière version récupérée pour {{name}}",
  "status.nothingFound": "Aucun résultat trouvé.",
  "status.searchingTvdb": "Recherche de métadonnées TVDB pour « {{query}} ».",
  "status.foundTvdb": "{{count}} résultat(s) TVDB trouvé(s).",
  "status.foundNzb": "{{count}} résultat(s) NZBGeek trouvé(s).",
  "status.renamePreviewGenerated":
    "Aperçu du renommage prêt : {{renamable}} sur {{total}} fichier(s) peut/peuvent être renommé(s).",
  "status.renameQueued":
    "Renommage en arrière-plan ; la progression s'affiche dans Activité.",
  "status.releaseMissingCandidateToken":
    "La version sélectionnée ne possède pas de jeton candidat vérifié.",
  "status.searchResultsExpired":
    "Les résultats de recherche ont expiré, veuillez relancer la recherche",
  "status.deleteCatalogConfirm":
    "Retirer {{name}} du catalogue ? Utilisez l'option ci-dessous pour supprimer également les fichiers locaux.",
  "status.bulkMonitorSuccess": "{{count}} titres surveillés.",
  "status.bulkMonitorPartial":
    "{{count}} titres surveillés ; {{failed}} en échec.",
  "status.bulkMonitorFailed":
    "Impossible de surveiller les titres sélectionnés.",
  "status.bulkUnmonitorSuccess": "Surveillance arrêtée pour {{count}} titres.",
  "status.bulkUnmonitorPartial":
    "Surveillance arrêtée pour {{count}} titres ; {{failed}} en échec.",
  "status.bulkUnmonitorFailed":
    "Impossible d'arrêter la surveillance des titres sélectionnés.",
  "status.bulkTitleUpdateSuccess": "{{count}} titres mis à jour.",
  "status.bulkTitleUpdatePartial":
    "{{count}} titres mis à jour ; {{failed}} en échec.",
  "status.bulkTitleUpdateFailed":
    "Impossible de mettre à jour les titres sélectionnés.",
  "status.bulkDeletePreviewFailed":
    "Impossible de préparer l'aperçu de suppression pour {{failed}} titres sélectionnés.",
  "status.bulkTitleDeleteFailed":
    "Impossible de supprimer les titres sélectionnés.",
  "status.bulkRenamePreviewFailed":
    "Impossible de prévisualiser les renommages de {{failed}} titres.",
  "status.bulkRenameFailed": "Impossible de renommer les titres sélectionnés.",
  "status.bulkRenameQueued":
    "Renommage de {{count}} titres en arrière-plan ; la progression s'affiche dans Activité.",
  "status.bulkRenameForbidden":
    "Vous n'avez pas la permission de renommer des titres dans toutes les bibliothèques sélectionnées.",
  "status.titleMatchUpdated": "Correspondance mise à jour pour {{name}}.",
  "status.languageChanged": "Langue de l'interface définie sur {{language}}.",
  "status.languageSaveFailed":
    "Impossible d'enregistrer la langue dans votre profil ; les autres navigateurs conservent leur langue actuelle.",
  "status.catalogViewSaveFailed":
    "Impossible d'enregistrer cette disposition dans votre profil ; elle s'applique uniquement à ce navigateur.",
  "status.editingIndexer": "Modification de l'indexeur {{name}}",
  "status.editingDownloadClient":
    "Modification du client de téléchargement {{name}}",
  "status.editingSubtitleProvider":
    "Modification du fournisseur de sous-titres {{name}}",
  "status.deletingUser": "Supprimer l'utilisateur {{name}} ?",
  "status.deletingUserListsWarning":
    "Les listes suivies par cet utilisateur et leur historique de synchronisation sont également supprimés.",
  "status.userDeleted": "Utilisateur {{name}} supprimé.",
  "status.userLoginEnabled": "Connexion activée pour {{name}}.",
  "status.userLoginDisabled": "Connexion désactivée pour {{name}}.",
  "status.deletingIndexer": "Supprimer l'indexeur {{name}} ?",
  "status.deletingSubtitleProvider":
    "Supprimer le fournisseur de sous-titres {{name}} ?",
  "status.userRequired": "Le nom d'utilisateur et le mot de passe sont requis.",
  "status.passwordRequired": "Le mot de passe est requis.",
  "status.failedToCreate": "Échec de la création de l'élément.",
  "status.failedToDelete": "Échec de la suppression de l'élément.",
  "status.failedToLoad": "Échec du chargement des données.",
  "status.failedToUpdate": "Échec de la mise à jour de l'élément.",
  "status.managePermissionsRequired":
    "La permission Gérer les permissions est requise pour modifier les permissions.",
  "status.indexerCreated": "Indexeur enregistré.",
  "status.indexerUpdated": "Indexeur mis à jour.",
  "status.indexerSynced": "Indexeurs gérés par {{name}} synchronisés.",
  "status.mismatchRecoveryQueued":
    "{{count}} élément(s) de récupération des incohérences ont été mis en file d’attente.",
  "status.titleScanSuccess":
    "Analyse terminée. {{imported}} importé(s), {{skipped}} ignoré(s), {{unmatched}} non apparié(s).",
  "status.titleMonitoringEnabled": "Surveillance du titre activée.",
  "status.titleMonitoringDisabled": "Surveillance du titre désactivée.",
  "status.indexerDeleted": "Indexeur {{name}} supprimé.",
  "plugins.failure.invalidConfig":
    "Le plugin ne peut pas utiliser ces paramètres. Vérifiez-les et réessayez.",
  "plugins.failure.authFailed":
    "Le service a refusé les identifiants. Vérifiez la clé API, le nom d’utilisateur ou le mot de passe.",
  "plugins.failure.rateLimited":
    "Le service a demandé à Scryer de ralentir. Réessayez dans un moment.",
  "plugins.failure.upstreamUnavailable":
    "Le service est injoignable ou n’a pas répondu. Vérifiez l’adresse et réessayez.",
  "plugins.failure.unsupported":
    "Le plugin ne prend pas en charge cette opération.",
  "plugins.failure.temporary":
    "Le plugin a rencontré un problème temporaire. Réessayez dans un moment.",
  "plugins.failure.permanent":
    "Le plugin n’a pas pu traiter cette demande. Réessayer ne servira à rien tant que rien ne change.",
  "plugins.failure.hostFailure":
    "Le plugin s’est arrêté de façon inattendue. Le journal de Scryer contient les détails.",
  "plugins.failure.timedOut": "Le plugin a mis trop de temps à répondre.",
  "plugins.failure.resourceLimit": "Le plugin a manqué de mémoire.",
  "plugins.failure.withDetail": "{{reason}} Détails : {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "Le service a refusé le nom d’utilisateur ou le mot de passe. Vérifiez-les et réessayez.",
  "plugins.failure.invalidApiKey":
    "Le service a refusé la clé API. Vérifiez la clé et réessayez.",
  "plugins.failure.invalidPasskey":
    "Le service a refusé la passkey. Vérifiez la passkey et réessayez.",
  "plugins.failure.invalidCookie":
    "Le service a refusé le cookie de session. Copiez un nouveau cookie depuis votre navigateur et réessayez.",
  "plugins.failure.captchaRequired":
    "Le service demande un CAPTCHA. Connectez-vous une fois sur son site, puis réessayez.",
  "plugins.failure.twoFactorRequired":
    "Le service exige un code de double authentification pour cette connexion. Utilisez plutôt une clé API ou un mot de passe d’application.",
  "plugins.failure.accountBanned":
    "Le service a banni ce compte. Contactez le service pour régler le problème.",
  "plugins.failure.accountDisabled":
    "Le service a désactivé ce compte. Vérifiez le compte sur le site du service.",
  "plugins.failure.endpointNotFound":
    "Le service est introuvable à cette adresse. Vérifiez l’URL et le chemin de base.",
  "plugins.failure.tlsError":
    "La connexion sécurisée au service a échoué. Vérifiez l’adresse et son certificat.",
  "plugins.failure.invalidResponse":
    "Le service a envoyé une réponse que le plugin n’a pas pu lire. Vérifiez que l’adresse pointe vers le bon service.",
  "plugins.failure.quotaExceeded":
    "Le compte a épuisé son quota auprès du service. Attendez sa réinitialisation ou augmentez la limite.",
  "plugins.failure.itemNotFound": "Le service ne dispose plus de cet élément.",
  "plugins.failure.downloadRejected":
    "Le client de téléchargement a refusé ce téléchargement.",
  "plugins.failure.pathNotWritable":
    "Le plugin n’a pas pu écrire dans le dossier configuré. Vérifiez qu’il existe et qu’il est accessible en écriture.",
  "plugins.failure.unknown": "Le plugin a signalé un problème : {{code}}.",
  "status.testingIndexerConnection": "Test de connexion en cours…",
  "status.indexerConnectionTestPassed":
    "Test de connexion de l'indexeur réussi.",
  "status.indexerConnectionTestFailed":
    "Test de connexion de l'indexeur échoué.",
  "status.testingSubtitleProviderConnection":
    "Test de la connexion au fournisseur de sous-titres…",
  "status.subtitleProviderConnectionTestPassed":
    "Test de connexion au fournisseur de sous-titres réussi.",
  "status.subtitleProviderConnectionTestFailed":
    "Échec du test de connexion au fournisseur de sous-titres.",
  "status.ruleCreated": "Règle enregistrée.",
  "status.ruleUpdated": "Règle mise à jour.",
  "status.ruleDeleted": "Règle {{name}} supprimée.",
  "status.ruleToggled": "Règle {{name}} {{state}}.",
  "status.editingRule": "Modification de la règle {{name}}",
  "status.deletingRule": "Supprimer la règle {{name}} ?",
  "status.mediaServerCreated": "Connexion au serveur multimédia enregistrée.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Connexion au serveur multimédia enregistrée, mais ces abonnements d'actualisation de bibliothèque n'ont pas été créés : {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Connexion au serveur multimédia mise à jour.",
  "status.mediaServerDeleted": "Serveur multimédia {{name}} supprimé.",
  "status.plexServersDiscovered": "Serveurs Plex chargés.",
  "status.editingMediaServer": "Modification du serveur multimédia {{name}}",
  "status.deletingMediaServer": "Supprimer le serveur multimédia {{name}} ?",
  "status.testingMediaServerConnection": "Test de la connexion à {{server}}…",
  "status.mediaServerConnectionTestPassed":
    "Test de connexion à {{server}} réussi.",
  "status.mediaServerConnectionTestFailed":
    "Échec du test de connexion à {{server}}.",
  "status.downloadClientCreated": "Client de téléchargement enregistré.",
  "status.downloadClientUpdated": "Client de téléchargement mis à jour.",
  "status.downloadClientDeletedWithMappings":
    "Client de téléchargement {{name}} supprimé. {{count}} indexeur(s) repassé(s) en Automatique.",
  "status.indexerDownloadClientMappingSaving":
    "Enregistrement du routage du client de téléchargement…",
  "status.indexerDownloadClientMappingSaved":
    "Routage du client de téléchargement enregistré pour {{name}}.",
  "status.testingDownloadClient": "Test de connexion {{client}} en cours…",
  "status.downloadClientConnectionTestPassed":
    "Test de connexion {{client}} réussi.",
  "status.downloadClientConnectionTestFailed":
    "Test de connexion {{client}} échoué.",
  "status.autoSearchNoCandidates":
    "Aucune release trouvée pour {{name}} : aucun indexeur n'a renvoyé de candidat. Vérifiez les catégories de routage et l'état des indexeurs.",
  "status.autoSearchAllRejected":
    "Aucune release trouvée pour {{name}} : la recherche automatique a rejeté les {{count}} candidats. {{reasons}}",
  "status.queueFailed": "L'opération de mise en file d'attente a échoué.",
  "status.grabFailed": "La récupération a échoué.",
  "status.grabResultUnavailable":
    "La récupération est terminée, mais son résultat n'est plus disponible. Consultez la file d'attente des téléchargements.",
  "status.grabOutcomeUnknown":
    "La récupération n'a pas pu être suivie jusqu'au bout. Consultez la file d'attente des téléchargements.",
  "status.apiError": "La requête a échoué",
  "status.permissionDenied":
    "Vous n'avez pas la permission d'effectuer cette action.",
  "user.created": "Utilisateur {{name}} créé.",
  "user.permissionsUpdated": "Droits mis à jour pour {{name}}.",
  "user.passwordUpdated": "Mot de passe mis à jour pour {{name}}.",
  "user.mfaReset": "Facteurs d'authentification réinitialisés pour {{name}}.",
  "profile.accountInfo": "Compte",
  "profile.appearance": "Apparence",
  "profile.facetVisibility": "Types de média",
  "profile.facetVisibilityDescription":
    "Choisissez quels types de média apparaissent dans la navigation, la découverte, la recherche et les sélecteurs. Les titres que vous avez déjà restent accessibles.",
  "profile.facetVisibilityLastVisible":
    "Au moins un type de média doit rester visible.",
  "profile.facetVisibilityDisabledByAdmin":
    "Un administrateur a désactivé ce type de média pour tout le monde.",
  "profile.facetVisibilitySaved": "Préférence de types de média enregistrée.",
  "profile.appearanceDescription":
    "Personnalisez l'apparence de Scryer pour votre compte.",
  "profile.highlightColor": "Couleur d'accentuation",
  "profile.highlightColorHelp":
    "Utilisée pour la sélection, la navigation active, les badges et les actions principales.",
  "profile.highlightColorCustom": "Couleur personnalisée",
  "profile.highlightColorModel": "Modèle de couleur",
  "profile.highlightColorApply": "Appliquer la couleur",
  "profile.highlightColorCancel": "Annuler",
  "profile.highlightColorSaved": "Couleur d'accentuation mise à jour.",
  "profile.highlightColorSaveFailed":
    "Impossible de mettre à jour la couleur d'accentuation.",
  "color.indigo": "Indigo",
  "color.violet": "Violet",
  "color.sky": "Ciel",
  "color.teal": "Sarcelle",
  "color.emerald": "Émeraude",
  "color.green": "Vert",
  "color.cyan": "Cyan",
  "color.rose": "Rose",
  "color.red": "Rouge",
  "color.fuchsia": "Fuchsia",
  "profile.changePassword": "Changer le mot de passe",
  "profile.currentPassword": "Mot de passe actuel",
  "profile.newPassword": "Nouveau mot de passe",
  "profile.confirmPassword": "Confirmer le mot de passe",
  "profile.passwordMismatch": "Les mots de passe ne correspondent pas",
  "profile.passwordUpdated": "Mot de passe mis à jour avec succès.",
  "profile.passkeys": "Passkeys",
  "profile.passkeysDescription":
    "Ajoutez ou supprimez des passkeys pour vous connecter plus vite sur vos appareils.",
  "profile.passkeyAdd": "Ajouter une passkey",
  "profile.passkeyAdding": "Ajout de la passkey…",
  "profile.passkeyLabel": "Passkey",
  "profile.passkeyCreatedAt": "Créée le",
  "profile.passkeyLastUsedAt": "Dernière utilisation",
  "profile.passkeyNeverUsed": "Jamais utilisée",
  "profile.passkeyAdded": "Passkey ajoutée.",
  "profile.passkeyDeleted": "Passkey supprimée.",
  "profile.passkeyDeleteConfirmTitle": "Supprimer la clé d'accès ?",
  "profile.passkeyDeleteConfirmDescription":
    "Cette clé d'accès ne pourra plus servir à se connecter à votre compte.",
  "profile.passkeyDeleteFailed": "Échec de la suppression de la passkey.",
  "profile.passkeyOperationFailed": "La requête de passkey a échoué.",
  "profile.totp": "Application d'authentification",
  "profile.totpDescription":
    "Utilisez un code à usage unique de 1Password ou d'un autre authentificateur pour la vérification renforcée.",
  "profile.totpStartEnrollment": "Configurer l'authentificateur",
  "profile.totpOpenSetupLink": "Ouvrir le lien de configuration",
  "profile.totpSecret": "Clé de configuration",
  "profile.totpCode": "Code à usage unique",
  "profile.totpVerifyAndEnable": "Vérifier et activer",
  "profile.totpEnabled": "Application d'authentification activée.",
  "profile.totpDisabled": "Application d'authentification dissociée.",
  "profile.totpEnabledAt": "Activée",
  "profile.totpLastUsedAt": "Dernière utilisation",
  "profile.totpRecoveryRemaining": "Codes de récupération restants",
  "profile.totpRecoveryCodes": "Codes de récupération",
  "profile.totpActionDescription":
    "Saisissez un code d'authentificateur pour gérer cet authentificateur.",
  "profile.totpDisable": "Dissocier l'authentificateur",
  "profile.totpRegenerateRecoveryCodes": "Nouveaux codes de récupération",
  "profile.totpRecoveryCodesRegenerated": "Codes de récupération régénérés.",
  "profile.totpOperationFailed": "La requête d'authentificateur a échoué.",
  "profile.linkedAccountsEmpty": "Aucun compte externe n'est encore lié.",
  "profile.linkedAccountsLoadFailed": "Impossible de charger les comptes liés.",
  "profile.linkAccountLoadFailed":
    "Impossible de charger les options de liaison.",
  "profile.linkedAccountConnection": "Connexion",
  "profile.linkedAccountUnknownConnection": "Connexion inconnue",
  "profile.linkedAccountStatus": "État",
  "profile.linkJellyfinAccount": "Lier Jellyfin / Silo",
  "profile.linkPlexAccount": "Lier Plex",
  "profile.linkAccountConnection": "Connexion",
  "profile.linkAccountUsername": "Nom d'utilisateur",
  "profile.linkAccountChooseAccount": "Choisir un compte",
  "profile.linkAccountAlreadyLinked": "{{username}} (déjà lié)",
  "profile.linkAccountPassword": "Mot de passe",
  "profile.linkAccountPasswordlessHint":
    "Laissez vide si ce compte Jellyfin n'a pas de mot de passe. Les comptes sans mot de passe peuvent être liés, mais ne permettent pas de se connecter à Scryer.",
  "profile.linkAccountSubmit": "Lier le compte",
  "profile.linkAccountCancel": "Annuler",
  "profile.linkAccountNoConnections": "Aucune connexion éligible disponible.",
  "profile.linkAccountLinked": "Compte externe lié.",
  "profile.linkAccountFailed": "Impossible de lier le compte externe.",
  "profile.signInWithPlexToLink": "Se connecter avec Plex",
  "profile.unlinkAccount": "Dissocier",
  "profile.linkedAccountUnlinked": "Compte lié retiré.",
  "profile.linkedAccountUnlinkFailed": "Impossible de dissocier le compte.",
  "auth.signIn": "Se connecter",
  "auth.signingIn": "Connexion en cours…",
  "auth.username": "Nom d'utilisateur",
  "auth.password": "Mot de passe",
  "auth.totpCode": "Code à usage unique",
  "auth.signInFailedGeneric":
    "La connexion a échoué. Vérifiez vos informations de connexion et réessayez.",
  "auth.signInRateLimited":
    "Trop de tentatives de connexion. Patientez un instant et réessayez.",
  "auth.signInWithScryerPassword": "Se connecter avec le mot de passe Scryer",
  "auth.signInWithJellyfin": "Se connecter avec Jellyfin / Silo",
  "auth.jellyfinFailed": "La connexion Jellyfin a échoué.",
  "auth.signInWithPlex": "Se connecter avec Plex",
  "auth.plexFailed": "La connexion Plex a échoué.",
  "auth.plexPinFlowPending": "Terminez la connexion dans la fenêtre Plex.",
  "auth.passkeySigningIn": "Connexion avec passkey…",
  "auth.passkeyUnsupported":
    "Ce navigateur ne prend pas en charge les passkeys.",
  "auth.passkeyCancelled": "La demande de passkey a été annulée.",
  "auth.totpCodeRequired":
    "Saisissez votre code Scryer à usage unique pour terminer la connexion.",
  "auth.mfaSetupTitle": "Configurer la MFA Scryer",
  "auth.mfaSetupDescription":
    "Votre connexion a réussi. Configurez maintenant les codes Scryer à usage unique afin que les prochaines connexions puissent être vérifiées.",
  "auth.mfaSetupStartFailed":
    "Impossible de lancer la configuration de la MFA.",
  "auth.mfaSetupCompleteFailed":
    "Impossible de terminer la configuration de la MFA.",
  "auth.mfaSetupCancel": "Revenir à la connexion",
  "auth.mfaRecoveryCodesDescription":
    "Conservez ces codes de récupération en lieu sûr. Chaque code peut être utilisé une fois si vous n'avez pas accès à votre authentificateur.",
  "auth.continue": "Continuer",
  "auth.logoutButton": "Se déconnecter",
  "nav.wanted": "À rechercher",
  "wanted.title": "Éléments recherchés",
  "wanted.refreshing": "Actualisation…",
  "wanted.filterTitle": "Filtre de titre",
  "wanted.filterTitlePlaceholder": "Filtrer les titres…",
  "wanted.colLatestDecision": "Dernière décision",
  "wanted.totalCount": "{{count}} éléments",
  "wanted.colTitle": "Titre",
  "wanted.colType": "Type",
  "wanted.colStatus": "État",
  "wanted.colConvergence": "Convergence",
  "wanted.colLastSearch": "Dernière recherche",
  "wanted.colIndexers": "Indexeurs",
  "wanted.convergence.searching": "Recherche {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Veille RSS",
  "wanted.convergence.convergedHint":
    "Tous les indexeurs ont été interrogés — les nouvelles releases arrivent via RSS. Lancez une recherche pour revérifier.",
  "wanted.convergence.deferred": "En attente de quota d'indexeur",
  "wanted.convergence.deferredHint":
    "Tous les indexeurs restants sont en refroidissement ou à court de quota ; la recherche reprend automatiquement.",
  "wanted.convergence.queuedHot": "En file · récent",
  "wanted.convergence.queuedCold": "En file · fond de catalogue",
  "wanted.searchJobStarted": "Recherche lancée.",
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} étapes de recherche terminées. {{title}}",
  "wanted.searchNoEligibleWork":
    "Aucun élément surveillé ne nécessite de téléchargement ou de mise à niveau.",
  "wanted.searchNoAcceptableReleases":
    "Recherche terminée ; aucune release acceptable trouvée.",
  "wanted.searchSnapshotMissing":
    "La réponse de recherche était incomplète. Consultez Activité avant de réessayer.",
  "wanted.searchInvalidSeason":
    "Cette saison n'a pas pu être identifiée. Actualisez le titre et réessayez.",
  "wanted.searchJobComplete":
    "Recherche terminée : {{processed}} recherchés, {{grabbed}} récupérés, {{failed}} en échec.",
  "wanted.searchJobCancelled":
    "Recherche annulée après {{processed}} éléments ; {{grabbed}} récupérés.",
  "wanted.colPhase": "Phase",
  "wanted.colScore": "Score",
  "wanted.searchNow": "Rechercher maintenant",
  "wanted.pause": "Pause",
  "wanted.resume": "Reprendre",
  "wanted.actionRecoverMismatch": "Corriger l’écart",
  "wanted.status.wanted": "À rechercher",
  "wanted.status.grabbed": "Récupéré",
  "wanted.status.completed": "Terminé",
  "wanted.status.paused": "En pause",
  "wanted.type.movie": "Film",
  "wanted.type.episode": "Épisode",
  "wanted.type.seriesMovie": "Film de série",
  "wanted.decision.eligible": "Éligible",
  "wanted.decision.titleMismatch": "Titre non correspondant",
  "wanted.decision.titleYearMismatch": "Année différente",
  "wanted.decision.episodicReleaseForMovie": "Des épisodes, pas un film",
  "wanted.decision.episodeMismatch": "Épisode non concordant",
  "wanted.decision.categoryMismatch": "Catégorie non concordante",
  "wanted.decision.ambiguousIdentity": "Identité ambiguë",
  "wanted.decision.qualityBlocked": "Bloqué par la qualité",
  "wanted.decision.episodeAvailabilityBlocked":
    "En attente de la date de diffusion",
  "wanted.decision.minimumSeeders": "Trop peu de seeders",
  "wanted.decision.packBelowMissingThreshold":
    "Pack sous le seuil d'épisodes manquants",
  "wanted.decision.packForSingleEpisode": "Pack pour un seul épisode",
  "wanted.decision.upgradeRejected": "Mise à niveau rejetée",
  "wanted.decision.pendingDelay": "Délai en attente",
  "wanted.decision.alreadyActive": "Déjà actif",
  "wanted.decision.queuedItemBlocksUpgrade":
    "En attente du téléchargement en cours",
  "wanted.decision.acceptInitial": "Accepter initial",
  "wanted.decision.acceptUpgrade": "Accepter la mise à niveau",
  "wanted.decision.rejectInsufficientDelta": "Écart insuffisant",
  "wanted.decision.rejectCooldown": "Temporisation",
  "wanted.decision.rejectNotAllowed": "Non autorisé",
  "wanted.loadingDecisions": "Chargement des décisions de version…",
  "wanted.noDecisions":
    "Aucune décision de version enregistrée pour le moment.",
  "wanted.noItems": "Aucun élément recherché trouvé.",
  "wanted.context.movie": "Objet recherché pour un film",
  "wanted.context.episode": "Objet recherché pour l'épisode",
  "wanted.context.seasonEpisode":
    "Article recherché dans l'épisode de la saison {{seasonNumber}}",
  "wanted.context.seriesMovie": "Article recherché pour un film de série",
  "wanted.prev": "Précédent",
  "wanted.next": "Suivant",
  "wanted.timeNow": "maintenant",
  "wanted.timeHoursMinutes": "{{hours}}h {{minutes}}m",
  "wanted.timeMinutes": "{{minutes}}m",
  "wanted.decRelease": "Version",
  "wanted.decDecision": "Décision",
  "wanted.decScore": "Score",
  "wanted.decDelta": "Écart",
  "wanted.decSize": "Taille",
  "wanted.decDate": "Date",
  "wanted.scoreBreakdown": "Détail du score",
  "wanted.tabWanted": "Éléments recherchés",
  "wanted.tabCutoff": "Cutoff non atteint",
  "wanted.tabWaiting": "En attente de disponibilité",
  "waiting.title": "En attente de disponibilité",
  "waiting.noItems": "Aucun film surveillé n’attend sa disponibilité.",
  "cutoff.title": "Mises à niveau",
  "cutoff.searchAll": "Tout rechercher",
  "cutoff.searchProgress": "Recherche de {{current}} sur {{total}}…",
  "cutoff.colTitleEpisode": "Titre / Épisode",
  "cutoff.colCurrentQuality": "Actuel",
  "cutoff.colTargetQuality": "Cible",
  "cutoff.noItems":
    "Tous les films et épisodes surveillés atteignent le cutoff de leur profil de qualité.",
  "cutoff.totalCount": "{{count}} éléments sous le cutoff",
  "cutoff.filterFacet": "Type",
  "cutoff.allFacets": "Tous les types",
  "settings.notifications": "Notifications",
  "settings.notificationChannels": "Canaux",
  "settings.notificationSubscriptions": "Abonnements",
  "settings.notificationChannelCreate": "Ajouter un canal",
  "settings.notificationChannelCreateNew": "Créer un canal",
  "settings.notificationChannelUpdate": "Mettre à jour le canal",
  "settings.notificationSubscriptionCreate": "Ajouter un abonnement",
  "settings.notificationSubscriptionCreateNew": "Créer un abonnement",
  "settings.notificationSubscriptionUpdate": "Mettre à jour l'abonnement",
  "settings.notificationChannelConfirmDiscardTitle":
    "Abandonner les modifications du canal en cours ?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Vos modifications du canal de notification en cours seront perdues.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Abandonner les modifications de l'abonnement en cours ?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Vos modifications de l'abonnement aux notifications en cours seront perdues.",
  "settings.notificationNoChannels": "Aucun canal de notification configuré.",
  "settings.notificationNoSubscriptions":
    "Aucun abonnement de notification configuré.",
  "settings.notificationEventType": "Type d'événement",
  "settings.notificationScope": "Portée",
  "settings.notificationScope.global": "Global",
  "settings.notificationScope.facet": "Facette",
  "settings.notificationScope.title": "Titre",
  "settings.notificationScopeId": "ID de portée",
  "settings.notificationScopeIdPlaceholderTitle": "Identifiant du titre",
  "settings.notificationChannel": "Canal",
  "settings.notificationTest": "Test",
  "settings.notificationTestSuccess":
    "Notification de test envoyée avec succès.",
  "settings.notificationTestFailed": "Échec de la notification de test.",
  "settings.notificationProviderType": "Type de fournisseur",
  "settings.notificationNoProviders":
    "Aucun plugin de notification installé. Installez d'abord un plugin de notification depuis la page Plugins.",
  "settings.notificationJellyfinSubscriptionHint":
    "Import Complete is the usual post-import Jellyfin / Silo scan trigger. Only Jellyfin / Silo events that can refresh the library are available here.",
  "settings.notificationEvent.grab": "Version récupérée",
  "settings.notificationEvent.download": "Échec du téléchargement",
  "settings.notificationEvent.upgrade": "Mise à niveau importée",
  "settings.notificationEvent.importComplete": "Importation terminée",
  "settings.notificationEvent.importRejected": "Importation bloquée",
  "settings.notificationEvent.rename": "Fichier renommé",
  "settings.notificationEvent.titleAdded": "Titre ajouté",
  "settings.notificationEvent.titleDeleted": "Titre supprimé",
  "settings.notificationEvent.titleMoved": "Titre déplacé",
  "settings.notificationEvent.fileDeleted": "Fichier supprimé",
  "settings.notificationEvent.fileRestored": "Fichier restauré",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "Fichier supprimé pour la mise à niveau",
  "settings.notificationEvent.postProcessingCompleted":
    "Post-traitement terminé",
  "settings.notificationEvent.subtitleDownloaded": "Sous-titre téléchargé",
  "settings.notificationEvent.subtitleSearchFailed":
    "Échec de la recherche de sous-titres",
  "settings.notificationEvent.mediaRequestSubmitted": "Demande média envoyée",
  "settings.notificationEvent.mediaRequestApproved": "Demande média approuvée",
  "settings.notificationEvent.mediaRequestRejected": "Demande média rejetée",
  "settings.notificationEvent.mediaRequestCanceled": "Demande média annulée",
  "settings.notificationEvent.healthIssue": "Problème de santé",
  "settings.notificationEvent.healthRestored": "Santé restaurée",
  "settings.notificationEvent.applicationUpdate":
    "Mise à jour des applications",
  "settings.notificationEvent.manualInteractionRequired":
    "Interaction manuelle requise",
  "settings.notificationEvent.test": "Avis de test",
  "settings.notificationEvent.listTitleAdded": "Titre ajouté par une liste",
  "settings.notificationEvent.listRequestSubmitted": "Demande de liste envoyée",
  "settings.notificationEvent.listItemHeld": "Élément de liste retenu",
  "settings.notificationEvent.listTitleLeft": "Titre sorti de la liste",
  "settings.notificationEvent.listSyncFailed":
    "Échec de la synchronisation de liste",
  "settings.notificationEvent.listUnfollowed": "Liste plus suivie",
  "status.notificationChannelCreated": "Canal de notification enregistré.",
  "status.notificationChannelUpdated": "Canal de notification mis à jour.",
  "status.notificationChannelDeleted":
    "Canal de notification {{name}} supprimé.",
  "status.notificationSubscriptionCreated":
    "Abonnement de notification enregistré.",
  "status.notificationSubscriptionUpdated":
    "Abonnement de notification mis à jour.",
  "status.notificationSubscriptionDeleted":
    "Abonnement de notification supprimé.",
  "status.editingNotificationChannel": "Modification du canal {{name}}",
  "status.deletingNotificationChannel":
    "Supprimer le canal de notification {{name}} ?",
  "status.editingNotificationSubscription": "Modification de l'abonnement",
  "status.deletingNotificationSubscription":
    "Supprimer cet abonnement de notification ?",
  "wanted.tabPending": "En attente",
  "pending.title": "Versions en attente",
  "pending.noItems": "Aucune version en attente.",
  "pending.colRelease": "Version",
  "pending.colScore": "Score",
  "pending.colSize": "Taille",
  "pending.colIndexer": "Indexeur",
  "pending.colAddedAt": "Ajouté",
  "pending.colDelayUntil": "Disponible",
  "pending.colReason": "Motif",
  "pending.colRole": "Rôle",
  "pending.role.primary": "Principal",
  "pending.role.fallback": "Alternative",
  "pending.status.needsReview": "À examiner",
  "pending.phase.needsReview": "Examen",
  "pending.forceGrab": "Récupérer maintenant",
  "pending.dismiss": "Ignorer",
  "pending.grabbed": "Version récupérée.",
  "pending.grabRejected":
    "Récupération rejetée — la release est bloquée ou indisponible.",
  "pending.dismissed": "Version ignorée.",
  "setup.welcomeTitle": "Bienvenue sur Scryer",
  "setup.welcomeDescription": "Configurons l'essentiel pour vous lancer.",
  "setup.freshSetup": "Configurer à partir de zéro",
  "setup.freshSetupDescription":
    "Configurez les chemins de médias, installez des fournisseurs comme qBittorrent, et ajoutez des clients et indexeurs étape par étape.",
  "setup.importSetup": "Importer depuis Sonarr / Radarr",
  "setup.importSetupDescription":
    "Intégrer votre configuration existante dans Scryer.",
  "setup.restoreSetup": "Restaurer depuis une sauvegarde",
  "setup.restoreSetupDescription":
    "Envoyez une archive de sauvegarde Scryer et restaurez cette nouvelle instance.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Chemins des médias",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Client de téléchargement",
  "setup.stepIndexer": "Indexeur",
  "setup.stepSummary": "Résumé",
  "setup.stepConnect": "Connexion",
  "setup.stepRestore": "Restauration",
  "setup.restoreTitle": "Restaurer depuis une archive de sauvegarde",
  "setup.restoreDropTargetTitle":
    "Glissez-déposez une archive de sauvegarde ici",
  "setup.restoreDropTargetFormats":
    "Seules les sauvegardes chiffrées .enc sont prises en charge.",
  "setup.restoreSelectFile": "Sélectionner un fichier",
  "setup.restoreClearFile": "Effacer la sélection",
  "setup.restoreNoFile": "Choisissez une archive de sauvegarde pour continuer.",
  "setup.restorePasswordRequired":
    "Saisissez le mot de passe de l'archive avant de continuer.",
  "setup.restoreInspect": "Inspecter l'archive",
  "setup.restoreApply": "Restaurer maintenant",
  "setup.restoreChooseAnother": "Choisir une autre archive",
  "setup.restoreSummaryTitle": "Contenu de l'archive",
  "setup.restoreConfirmDescription":
    "Cette action remplace la base de données de la nouvelle installation, écrit les secrets restaurés de l'instance et redémarre Scryer sur l'instance restaurée.",
  "setup.restoreRefusal.deadlineExceeded":
    "La restauration a dépassé sa limite d'une heure et a été arrêtée sans risque. Réessayez.",
  "setup.restoreRefusal.maintenanceActive":
    "Une restauration ou une récupération est déjà en cours. Attendez qu'elle se termine.",
  "setup.restoreRefusal.interrupted":
    "La restauration a été interrompue avant la fin. Réessayez.",
  "setup.restoreRefusal.attemptNotFound":
    "Cette tentative de restauration n'existe plus. Relancez la restauration.",
  "setup.restoreRefusal.recoveryRequired":
    "La sûreté de la restauration n'a pas pu être confirmée. Consultez les journaux du serveur avant de réessayer.",
  "setup.restoreRefusal.operationInvalid":
    "Les requêtes de restauration doivent être envoyées seules. Rechargez la page et réessayez.",
  "setup.restoreRefusal.restartFailed":
    "La restauration a été préparée, mais Scryer n'a pas pu redémarrer dessus. « Réessayer la restauration » relance le redémarrage sans préparer la sauvegarde une seconde fois ; vous pouvez aussi redémarrer Scryer pour terminer.",
  "setup.restoreCreatedAt": "Créée le",
  "setup.restoreSourceVersion": "Version source",
  "setup.restoreSourceEngine": "Moteur source",
  "setup.restoreMigrationKey": "Clé de migration source",
  "setup.restoreTotalRows": "Nombre total de lignes",
  "setup.personaTitle": "Préférences de qualité",
  "setup.personaDescription":
    "Choisissez un objectif de qualité et un focus de scoring pour chaque type de contenu.",
  "setup.facetMovies": "Films",
  "setup.facetSeries": "Séries",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Qualité",
  "setup.scoringFocus": "Persona",
  "setup.personaBalancedDesc":
    "Réglages par défaut adaptés à la plupart des configurations. Bonne qualité sans chercher les versions remux.",
  "setup.personaAudiophileDesc":
    "Fidélité maximale. Priorise BluRay, remux, audio sans perte, HDR et fichiers volumineux.",
  "setup.personaEfficientDesc":
    "Meilleure qualité par Go. Préfère x265, WEB-DL, encodes compacts.",
  "setup.personaCompatibleDesc":
    "Compatible partout. H.264 plutôt que H.265, évite Dolby Vision, large compatibilité.",
  "setup.pluginsTitle": "Installer les fournisseurs souhaités",
  "setup.pluginsDescription":
    "Certains services, comme qBittorrent, sont ajoutés en tant que plugins avant de pouvoir être configurés dans Scryer.",
  "setup.pluginsBuiltInTitle": "Déjà inclus",
  "setup.pluginsBuiltInDescription":
    "NZBGet et SABnzbd sont prêts à être configurés sans installer quoi que ce soit de supplémentaire.",
  "setup.pluginsAvailableHint":
    "Installez les plugins officiels que vous prévoyez d'utiliser sur cet hôte. Vous pourrez toujours les modifier plus tard dans les Paramètres.",
  "setup.pluginsNoneFound":
    "Aucun plugin trouvé. Actualisez le registre ou continuez avec les fournisseurs intégrés.",
  "setup.recommendedHeading": "Recommandés",
  "setup.recommendedHint":
    "Les plugins dont la plupart des installations ont besoin. Installez ceux qui correspondent à votre usage de Scryer.",
  "setup.recommendedArchiveTitle": "Extraction d'archives",
  "setup.recommendedArchiveReason":
    "À installer si vous utilisez des torrents ou téléchargez des sous-titres. Les deux arrivent souvent dans des archives RAR ou ZIP.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Sous-titres",
  "setup.recommendedSubtitlesReason":
    "À installer si Scryer gère vos sous-titres. Enhanced Sync aligne les sous-titres sur votre vidéo, OpenSubtitles couvre les films et la télévision, et Jimaku et AnimeTosho couvrent l'anime.",
  "setup.recommendedAdvancedIndexersTitle": "Indexeurs avancés",
  "setup.recommendedAdvancedIndexersReason":
    "À installer si vous utilisez les indexeurs plus complexes de Prowlarr, ceux qui reposent sur son moteur Cardigann.",
  "setup.recommendedMediaServerTitle": "Serveur multimédia",
  "setup.recommendedMediaServerReason":
    "Actualise votre serveur multimédia lorsque Scryer importe quelque chose. Choisissez celui que vous utilisez.",
  "setup.rulePacksHeading": "Packs de règles",
  "setup.rulePacksHint":
    "Des règles de scoring de la communauté qui aident Scryer à choisir la meilleure release. Vous pourrez les ajuster plus tard dans Paramètres → Règles.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Évalue les releases selon les recommandations des TRaSH Guides pour les groupes de release, l'audio, le HDR, la taille et les releases indésirables.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "À activer si vous collectionnez les anime. Privilégie les releases que SeaDex répertorie comme les meilleures disponibles.",
  "setup.rulePackUnavailable":
    "Indisponible pour le moment. Actualisez le registre pour réessayer.",
  "setup.otherPluginsHeading": "Autres plugins",
  "setup.mediaPathsTitle": "Où sont stockés vos médias ?",
  "setup.mediaPathsDescription":
    "Définissez les dossiers racine où Scryer organisera vos films et séries.",
  "setup.moviesPath": "Chemin des films",
  "setup.seriesPath": "Chemin des séries",
  "setup.animePath": "Chemin des anime",
  "setup.optional": "(optionnel)",
  "setup.browse": "Parcourir",
  "setup.addMediaFolder": "Ajouter un dossier",
  "setup.removeMediaFolder": "Retirer le dossier",
  "setup.mediaPathsNoneChosen":
    "Aucun dossier choisi : cette bibliothèque conserve donc ses dossiers actuels.",
  "setup.mediaPathNotReachable": "Pas encore accessible",
  "setup.mediaPathsNotReachableWarning":
    "Certains chemins de médias ne sont pas encore accessibles. Ils ont été enregistrés et peuvent être modifiés plus tard dans les Paramètres.",
  "setup.mediaPathsStoredRootsLoaded":
    "Les dossiers enregistrés de vos bibliothèques ont été chargés et ont remplacé la liste. Vérifiez les dossiers, puis cliquez de nouveau sur Suivant.",
  "setup.mediaPathsVerificationUnavailable":
    "Ces chemins n'ont pas pu être vérifiés. Vous pouvez continuer et les modifier plus tard dans les Paramètres.",
  "setup.downloadClientTitle": "Ajouter un client de téléchargement",
  "setup.downloadClientDescription":
    "Scryer envoie les téléchargements à votre client préféré. Les plugins installés à l'étape précédente apparaîtront ici.",
  "setup.indexerTitle": "Ajouter un indexeur",
  "setup.indexerDescription":
    "Les indexeurs fournissent la base de données de versions que Scryer interroge.",
  "setup.summaryTitle": "Tout est prêt",
  "setup.summaryDescription":
    "Voici ce que vous avez configuré. Vous pouvez modifier tout cela plus tard dans les Paramètres.",
  "setup.summaryPersona": "Persona",
  "setup.summaryMediaPaths": "Chemins des médias",
  "setup.summaryDownloadClient": "Client de téléchargement",
  "setup.summaryIndexer": "Indexeur",
  "setup.next": "Suivant",
  "setup.back": "Retour",
  "setup.finish": "Terminer la configuration",
  "setup.importOnly": "Importer uniquement",
  "setup.importAndScan": "Importer et analyser",
  "setup.connectionSuccess": "Connexion réussie",
  "setup.connectionFailed": "Échec de la connexion",
  "setup.saved": "Enregistré",
  "setup.required": "Ce champ est requis",
  "setup.skip": "Passer",
  "setup.skipSetup": "Ignorer complètement la configuration",
  "setup.skipping": "Passage…",
  "setup.findApiKey": "Trouver votre clé API",
  "setup.connectAndScan": "Connecter et analyser",
  "setup.connectError": "Échec de la connexion",
  "setup.connected": "connecté",
  "setup.notSupported": "Non pris en charge",
  "setup.importing": "Importation…",
  "setup.summaryImportedClients": "Clients de téléchargement importés",
  "setup.summaryImportedIndexers": "Indexeurs importés",
  "setup.monitorWarmupTitle":
    "Préparation de l'importation de l'état de surveillance",
  "setup.monitorWarmupDescription":
    "Scryer récupère l'état de surveillance en arrière-plan afin d'accélérer l'étape finale de l'importation.",
  "setup.monitorWarmupQueued": "En attente des détails de progression…",
  "setup.monitorWarmupLoadingIndexers": "Découverte des indexeurs",
  "setup.monitorWarmupLoadingMovies": "Chargement des films",
  "setup.monitorWarmupLoadingSeries": "Chargement des séries",
  "setup.monitorWarmupLoadingEpisodes": "Chargement des épisodes",
  "setup.monitorWarmupBuildingSnapshot": "Construction de l'instantané",
  "setup.monitorWarmupReady": "Prêt",
  "setup.monitorWarmupFailed":
    "La préparation en arrière-plan a rencontré une erreur. Scryer réessaiera lorsque vous lancerez l'importation.",
  "setup.monitorWarmupCanceled":
    "La préparation en arrière-plan a été annulée. Scryer la relancera si nécessaire.",
  "setup.importFinalizeFailed":
    "Scryer n'a pas pu terminer la préparation de l'état de surveillance pour cette importation.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr masque cette clé API. Saisissez-la manuellement pour poursuivre l’importation :",
  "setup.stepLibraries": "Bibliothèques",
  "setup.stepQuality": "Qualité",
  "setup.stepSources": "Sources",
  "setup.continue": "Continuer",
  "setup.finishImport": "Terminer l'importation",
  "setup.connectMultiTitle": "Se connecter à Sonarr, Radarr et Prowlarr",
  "setup.connectMultiDescription":
    "Ajoutez l'URL et la clé API de chaque instance dont Scryer doit importer les données. Vous pouvez en connecter plusieurs de chaque type — au moins une est requise.",
  "setup.librariesTitle": "Bibliothèques et correspondances",
  "setup.librariesDescription":
    "Créez une bibliothèque pour chaque façon dont vous souhaitez classer le contenu, puis associez-y chaque racine source.",
  "setup.qualityPersonaTitle": "Qualité et persona",
  "setup.qualityPersonaDescription":
    "Choisissez le profil de qualité et la persona de réglage pour chaque bibliothèque associée.",
  "setup.sourcesTitle": "Clients et indexeurs",
  "setup.sourcesDescription":
    "Choisissez les clients de téléchargement et les indexeurs à reprendre.",
  "setup.importReadyTitle": "Prêt à importer",
  "setup.importReadyDescription":
    "Vérifiez tout avant que Scryer ne l'importe.",
  "setup.addInstance": "Ajouter {{product}}",
  "setup.instanceName": "Nom de l'instance",
  "setup.unnamedInstance": "Instance sans nom",
  "setup.removeInstance": "Retirer l'instance",
  "setup.testing": "Test…",
  "setup.couldntConnect": "Connexion impossible",
  "setup.enterUrlAndKey": "Saisissez l'URL et la clé API pour vérifier",
  "setup.apiKeyHelpHint": "Settings → General",
  "setup.secretDraftOtherUserWarning":
    "Un autre utilisateur a un brouillon d'importation enregistré. Saisir vos propres clés ici remplacera ses identifiants enregistrés.",
  "setup.sourceRoots": "Racines sources",
  "setup.addSourceRoot": "Ajouter une racine source",
  "setup.chooseFolder": "Choisir un dossier…",
  "setup.unmappedCountOne": "1 non associée",
  "setup.unmappedCountMany": "{{count}} non associées",
  "setup.allRootsMapped":
    "Toutes les racines sources sont associées — faites-en glisser une ici pour la désassocier",
  "setup.dragRootIntoLibrary":
    "Faites glisser chaque racine dans une bibliothèque",
  "setup.dropRootsHere": "Déposez les racines ici",
  "setup.removeSourceRoot": "Retirer la racine source",
  "setup.manualRootPathAria": "Chemin manuel de la racine source",
  "setup.renameLibraryAria": "Renommer {{name}}",
  "setup.previewLoading":
    "Chargement des racines sources depuis vos instances…",
  "setup.previewError": "Impossible de charger les racines sources.",
  "setup.retry": "Réessayer",
  "setup.noCompatibleLibrary": "Aucune bibliothèque compatible pour l'instant.",
  "setup.createFacetLibrary": "Créer une bibliothèque {{facet}}",
  "setup.addLibrary": "Ajouter une bibliothèque",
  "setup.newLibraryFor": "Nouvelle bibliothèque pour…",
  "setup.cancel": "Annuler",
  "setup.renameLibrary": "Renommer",
  "setup.renameInstance": "Renommer",
  "setup.deleteLibrary": "Supprimer la bibliothèque",
  "setup.remap": "Réassocier",
  "setup.assignToLibrary": "Attribuer à une bibliothèque",
  "setup.moveToAnotherLibrary": "Déplacer vers une autre bibliothèque",
  "setup.assignSheetTitle": "Attribuer à une bibliothèque",
  "setup.moveToUnassigned": "Déplacer vers Non attribuées",
  "setup.noPathSet": "(aucun chemin défini)",
  "setup.remapTitle": "Réassocier le chemin",
  "setup.remapExplain":
    "Scryer conserve le chemin indiqué par {{instance}} comme provenance, afin de pouvoir réappliquer correctement l'état de surveillance. Si ces fichiers se trouvent à un autre chemin sur l'hôte Scryer, indiquez-le ci-dessous.",
  "setup.remapAsReported": "Tel qu'indiqué par la source",
  "setup.remapScryerHostPath": "Chemin sur l'hôte Scryer",
  "setup.remapResetToSource": "Rétablir le chemin source",
  "setup.remapSave": "Enregistrer la réassociation",
  "setup.mappedPathValidationChecking":
    "Vérification que Scryer peut accéder à chaque chemin source associé…",
  "setup.invalidMappedPathTitle":
    "Scryer ne peut pas accéder à ce chemin source associé",
  "setup.invalidMappedPathsTitle":
    "Scryer ne peut pas accéder à {{count}} chemins sources associés",
  "setup.invalidMappedPathsHelp":
    "Ces racines sont attribuées, mais leurs chemins ne sont pas visibles par Scryer. Réassociez chacune au dossier équivalent sur l'hôte Scryer avant de continuer.",
  "setup.remapInvalidRootAria": "Réassocier {{name}} depuis {{path}}",
  "setup.library": "Bibliothèque",
  "setup.qualityProfile": "Profil de qualité",
  "setup.persona": "Persona",
  "setup.qualityNoLibraries":
    "Associez au moins une racine source à une bibliothèque pour en définir la qualité.",
  "setup.persona.balanced.name": "Équilibré",
  "setup.persona.balanced.desc":
    "Une qualité solide pour une taille raisonnable",
  "setup.persona.audiophile.name": "Audiophile",
  "setup.persona.audiophile.desc":
    "Fidélité maximale, fichiers plus volumineux",
  "setup.persona.efficient.name": "Efficace",
  "setup.persona.efficient.desc":
    "Encodages plus légers, économie d'espace disque",
  "setup.persona.compatible.name": "Compatible",
  "setup.persona.compatible.desc":
    "Adapté à la lecture directe, large compatibilité",
  "setup.downloadClients": "Clients de téléchargement",
  "setup.indexers": "Indexeurs",
  "setup.merged": "FUSIONNÉ",
  "setup.from": "DEPUIS",
  "setup.passwordRequired": "Le mot de passe est obligatoire.",
  "setup.indexerApiKeyHelpLink": "Trouver la clé API de votre indexeur",
  "setup.provenanceSource": "Source",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Chargement des clients et des indexeurs…",
  "setup.duplicatesMerged": "Doublons fusionnés entre les instances",
  "setup.summaryLibraries": "Bibliothèques",
  "setup.summaryLibrariesDetail": "Films, séries et anime",
  "setup.summaryInstancesConnected": "Instances connectées",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Racines sources associées",
  "setup.summaryRootsMappedDetail": "Dirigées vers une bibliothèque Scryer",
  "setup.summaryPathsRemapped": "Chemins réassociés",
  "setup.summaryPathsRemappedDetail":
    "Provenance conservée pour l'état de surveillance",
  "setup.summaryClientsMerged": "Fusionnés entre les instances",
  "setup.summaryIndexersEnabled": "Pris en charge et activés",
  "settings.runSetupWizard": "Lancer l'assistant de configuration",
  "history.title": "Historique",
  "history.empty": "Aucun événement dans l'historique",
  "history.loadError": "L'historique n'a pas pu être chargé.",
  "history.retry": "Réessayer",
  "history.event": "Événement",
  "history.initial": "Initial",
  "history.upgrade": "Mise à niveau",
  "history.prospectiveEpisodes": "Épisodes prévus",
  "history.titleColumn": "Titre",
  "history.date": "Date",
  "history.actor": "Acteur",
  "history.allEvents": "Tous les événements",
  "history.eventTypes": "Types d'événement",
  "history.eventTypesSelected": "{{count}} types d'événement",
  "history.grabbed": "Récupéré",
  "history.downloadFailed": "Téléchargement échoué",
  "history.blocklisted": "Bloqué",
  "history.scanned": "Analysé",
  "history.imported": "Importé",
  "history.importFailed": "Échec de l'importation",
  "history.importSkipped": "Importation ignorée",
  "history.importRejectedByRule": "Rejetée par une règle",
  "history.downloadCompleted": "Téléchargé",
  "history.fileUpgraded": "Mis à niveau",
  "history.fileRecycled": "Mis à la corbeille",
  "history.fileDeleted": "Supprimé",
  "history.fileRestored": "Restauré",
  "history.markedBad": "Marqué comme défectueux",
  "history.fileRenamed": "Renommé",
  "history.titleMoved": "Déplacé",
  "history.rematched": "Réassocié",
  "history.seedingStarted": "Partage",
  "history.seedingCompleted": "Partage terminé",
  "history.subtitleDownloaded": "Sous-titre téléchargé",
  "history.subtitleFailed": "Échec du sous-titre",
  "history.subtitleDeleted": "Sous-titre supprimé",
  "history.subtitleBlocklisted": "Sous-titre bloqué",
  "history.downloadIgnored": "Ignoré",
  "history.downloadMissing": "Invisible dans le client",
  "history.actions": "Actions",
  "history.expandDetails": "Afficher les détails de l'événement",
  "history.collapseDetails": "Masquer les détails de l'événement",
  "history.collectionId": "ID de collection",
  "history.episodeCountSingle": "1 épisode",
  "history.episodeCountMultiple": "{{count}} épisodes",
  "history.unknownEvent": "Inconnu",
  "history.noMore": "Plus d'événements",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Charger plus",
  "history.placement": "Placement",
  "history.placementHardLink": "Lien physique créé",
  "history.placementCopy": "Copié",
  "history.placementSymlink": "Lien symbolique créé",
  "history.placementRenamed": "Déplacé en place",
  "history.placementAlreadyPresent": "Déjà dans la bibliothèque",
  "history.linkFallbackFailed": "Copié, car le lien physique a échoué",
  "history.linkFallbackNotPossible":
    "Copié, car un lien physique est impossible ici",
  "history.linkFallbackUnverifiable":
    "Copié, car le lien physique n'a pas pu être vérifié",
  "history.linkFallbackError": "erreur {{code}}",
  "indexerErrors.title": "Historique des erreurs d'indexeur",
  "indexerErrors.scopedTitle": "{{indexer}} — historique des erreurs",
  "indexerErrors.history": "Historique des erreurs",
  "indexerErrors.refresh": "Actualiser",
  "indexerErrors.retry": "Réessayer",
  "indexerErrors.loading": "Chargement des erreurs d'indexeur…",
  "indexerErrors.loadingResponse": "Chargement de la réponse capturée…",
  "indexerErrors.loadMore": "Charger plus",
  "indexerErrors.noMore": "Aucune autre réponse capturée",
  "indexerErrors.loadError":
    "L'historique des erreurs d'indexeur n'a pas pu être chargé.",
  "indexerErrors.detailLoadError":
    "La réponse capturée n'a pas pu être chargée.",
  "indexerErrors.detailMissing":
    "Cette réponse capturée n'est plus disponible.",
  "indexerErrors.empty":
    "Aucune erreur d'indexeur enregistrée au cours des 30 derniers jours.",
  "indexerErrors.retentionNotice":
    "Les erreurs d'indexeur sont conservées 30 jours. Les réponses HTTP incluent les en-têtes et le corps capturés ; les échecs de transport ne conservent que les diagnostics.",
  "indexerErrors.occurred": "Survenue",
  "indexerErrors.indexer": "Indexeur",
  "indexerErrors.operation": "Opération",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Classification",
  "indexerErrors.message": "Message",
  "indexerErrors.contentType": "Type de contenu",
  "indexerErrors.providerCode": "Code du fournisseur {{code}}",
  "indexerErrors.expand": "Développer la réponse capturée",
  "indexerErrors.collapse": "Réduire la réponse capturée",
  "indexerErrors.response": "Réponse HTTP capturée",
  "indexerErrors.noHttpResponse":
    "Aucune réponse HTTP n'a été reçue ; cet échec de transport ne comporte que des détails de diagnostic.",
  "indexerErrors.headers": "En-têtes de la réponse",
  "indexerErrors.noHeaders": "Aucun en-tête de réponse n'a été capturé.",
  "indexerErrors.body": "Corps de la réponse",
  "indexerErrors.formatted": "Formaté",
  "indexerErrors.raw": "Brut",
  "indexerErrors.redacted": "[masqué avant stockage]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Aperçu limité au premier Mio sur {{size}}. Téléchargez le corps complet pour inspecter tous les octets capturés.",
  "indexerErrors.emptyBody": "Le corps de la réponse est vide.",
  "indexerErrors.binaryBody":
    "Cette réponse de {{size}} n'est pas en UTF-8 valide. Téléchargez-la pour inspecter les octets capturés.",
  "indexerErrors.downloadFullBody": "Télécharger le corps complet",
  "settings.autoBackupsTitle": "Sauvegardes automatiques",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Les sauvegardes automatiques ont été désactivées",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Les sauvegardes automatiques nécessitent désormais une clé de sauvegarde enregistrée. Ouvrez Sauvegardes pour définir une clé et les réactiver.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Ouvrir Sauvegardes",
  "settings.autoBackupsTime": "Heure de la sauvegarde quotidienne",
  "settings.autoBackupsHour": "Heure",
  "settings.autoBackupsMinute": "Minute",
  "settings.autoBackupsNextRun": "Prochaine sauvegarde automatique",
  "settings.autoBackupsNextRunNeedsKey":
    "Désactivée (enregistrez d'abord le mot de passe)",
  "settings.autoBackupsKeyLabel": "Clé de sauvegarde automatique",
  "settings.autoBackupsKeyHelpLabel":
    "À propos de la clé de sauvegarde automatique",
  "settings.autoBackupsSetKey": "Définir la clé de sauvegarde automatique",
  "settings.autoBackupsKeyAlreadySetHint": "(clé de sauvegarde déjà définie)",
  "settings.autoBackupsKeyCleared": "Clé de sauvegarde effacée.",
  "settings.autoBackupsClearKeyTitle": "Effacer la clé de sauvegarde ?",
  "settings.autoBackupsClearKeyConfirm":
    "La clé de sauvegarde automatique enregistrée sera supprimée. Les sauvegardes existantes créées avec elle en auront toujours besoin pour être restaurées.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "La clé de sauvegarde automatique enregistrée sera supprimée et les sauvegardes automatiques seront désactivées jusqu'à l'enregistrement d'une nouvelle clé. Les sauvegardes existantes créées avec elle en auront toujours besoin pour être restaurées.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Clé de sauvegarde effacée. Les sauvegardes automatiques sont désactivées jusqu'à l'enregistrement d'une nouvelle clé.",
  "settings.autoBackupsKeyHelp":
    "Laissez le champ vide pour conserver la clé enregistrée. Saisissez une nouvelle valeur d'au moins {{count}} caractères hors espaces pour la remplacer.",
  "settings.autoBackupsKeyRequired":
    "Les sauvegardes automatiques nécessitent une clé de sauvegarde enregistrée d'au moins {{count}} caractères hors espaces.",
  "settings.autoBackupsKeyTooShort":
    "Les clés de sauvegarde automatique doivent comporter au moins {{count}} caractères hors espaces.",
  "settings.autoBackupsShowKey": "Afficher la clé de sauvegarde automatique",
  "settings.autoBackupsHideKey": "Masquer la clé de sauvegarde automatique",
  "settings.autoBackupsSaved":
    "Paramètres de sauvegarde automatique enregistrés.",
  "settings.backupLocationTitle": "Emplacement des sauvegardes",
  "settings.backupLocationCustomPath": "Dossier de sauvegarde",
  "settings.backupLocationBrowse": "Parcourir",
  "settings.backupLocationEffectivePath":
    "Les sauvegardes sont enregistrées dans",
  "settings.backupLocationReset": "Utiliser la valeur par défaut",
  "settings.backupLocationResetTitle":
    "Utiliser le dossier de sauvegarde par défaut ?",
  "settings.backupLocationResetConfirm":
    "Les nouvelles sauvegardes seront enregistrées dans {{path}}. Les sauvegardes existantes restent où elles sont et sont masquées tant que vous ne revenez pas à l'ancien emplacement.",
  "settings.backupLocationPickerTitle": "Sélectionner le dossier de sauvegarde",
  "settings.backupLocationSaved": "Emplacement des sauvegardes enregistré.",
  "settings.backupsEmpty": "Aucune sauvegarde créée pour l'instant.",
  "settings.backupsCreate": "Créer une sauvegarde",
  "settings.backupsCreateTitle": "Créer une archive de sauvegarde",
  "settings.backupsCreateDescription":
    "Protégez cette sauvegarde par un mot de passe. Le même mot de passe sera demandé lors de la restauration.",
  "settings.backupsConfirmPassword": "Confirmer le mot de passe",
  "settings.backupsPasswordMismatch": "Les mots de passe ne correspondent pas",
  "settings.backupsQueued": "Création de la sauvegarde lancée en arrière-plan.",
  "settings.backupsDeletedCount": "{{count}} sauvegarde(s) supprimée(s).",
  "settings.backupsDeleteFailedCount":
    "Impossible de supprimer {{count}} sauvegarde(s).",
  "settings.backupsCreating": "Création",
  "settings.backupsReady": "Prête",
  "settings.backupsInvalid": "Non valide",
  "settings.backupsFailed": "Échec",
  "settings.backupsEncrypted": "Chiffrée",
  "settings.backupsPlaintext": "Non chiffrée",
  "settings.backupsManual": "Manuelle",
  "settings.backupsAutomatic": "Automatique",
  "settings.backupsDownload": "Télécharger",
  "settings.backupsDelete": "Supprimer",
  "settings.backupsDeleteConfirm":
    "Supprimer cette archive de sauvegarde du serveur ? Les copies déjà téléchargées ne seront pas affectées.",
  "settings.backupsDeleteSelected": "Supprimer la sélection",
  "settings.backupsDeleteSelectedConfirm":
    "Supprimer du serveur les {{count}} archives de sauvegarde sélectionnées ? Les copies déjà téléchargées ne seront pas affectées.",
  "settings.backupsSelect": "Sélectionner {{name}}",
  "settings.backupsSelectAll": "Sélectionner toutes les sauvegardes",
  "settings.unsavedBackupChangesTitle":
    "Paramètres de sauvegarde non enregistrés",
  "settings.unsavedBackupChangesConfirm":
    "Vous avez des modifications non enregistrées dans les paramètres de sauvegarde. Quitter sans enregistrer ?",
  "settings.recycleBin": "Corbeille",
  "settings.recycleBinEnabled": "Activer la corbeille",
  "settings.recycleBinEnabledHelp":
    "Les fichiers multimédias supprimés et remplacés sont déplacés dans la corbeille avant suppression définitive.",
  "settings.recycleBinEnabledReadonly":
    "L’état de la corbeille est contrôlé par les utilisateurs autorisés à gérer la configuration.",
  "settings.recycleBinPath": "Dossier de la corbeille",
  "settings.recycleBinPathPlaceholder":
    ".scryer-recycle dans chaque racine de bibliothèque",
  "settings.recycleBinPathHelp":
    "Laissez vide pour utiliser un dossier .scryer-recycle dans chaque racine de bibliothèque. Un dossier personnalisé doit être un chemin absolu situé hors de toutes les racines de bibliothèque.",
  "settings.recycleBinPathFilesystemWarning":
    "Gardez le dossier sur le même système de fichiers que vos médias. Sur un autre système de fichiers, la mise à la corbeille copie chaque fichier puis supprime l'original, ce qui est plus lent et casse les liens physiques partagés avec votre client de téléchargement.",
  "settings.recycleBinSection": "Gérer les fichiers multimédias recyclés",
  "settings.recycleBinLibraryFilter": "Bibliothèques",
  "settings.recycleBinEmpty": "La corbeille est vide.",
  "settings.recycleBinNoManageableLibraries":
    "Aucune bibliothèque n’est disponible pour la gestion des éléments de la corbeille.",
  "settings.recycleBinRestore": "Restaurer",
  "settings.recycleBinDelete": "Supprimer",
  "settings.recycleBinEmptyAll": "Corbeille vide",
  "settings.recycleBinEmptyConfirm":
    "Supprimer définitivement {{count}} éléments de la vue actuelle de la corbeille ? Cela ne peut pas être annulé.",
  "settings.recycleBinReason": "Raison",
  "settings.recycleBinSize": "Taille",
  "settings.recycleBinRecycled": "Recyclé",
  "settings.recycleBinScheduledDeletion": "Suppression planifiée",
  "settings.recycleBinFilterPlaceholder":
    "Filtrer par nom de fichier ou de titre",
  "settings.recycleBinFilterAria":
    "Filtrer les fichiers de la corbeille par nom de fichier ou de titre",
  "settings.recycleBinSelectedCount": "{{count}} sélectionné(s)",
  "settings.recycleBinRestoreSelected": "Restaurer la sélection",
  "settings.recycleBinDeleteSelected": "Supprimer la sélection",
  "settings.recycleBinClearSelection": "Effacer la sélection",
  "settings.recycleBinNoFilterMatches":
    "Aucun fichier de la corbeille ne correspond à ce filtre.",
  "settings.recycleBinSelectAllFiltered":
    "Sélectionner tous les fichiers filtrés de la corbeille",
  "settings.recycleBinSelectTitle": "Sélectionner {{title}}",
  "settings.recycleBinSelectFile": "Sélectionner {{name}}",
  "settings.recycleBinUnassociatedFiles": "Fichiers non associés",
  "settings.recycleBinHistory": "Historique du titre associé",
  "settings.recycleBinHistoryFor": "Afficher l'historique associé de {{name}}",
  "settings.recycleBinHistoryEmpty":
    "Aucun historique associé n'est disponible dans cette instance. Le titre ou les événements sont peut-être absents, ou l'entrée est antérieure à la conservation des liens de fichiers et d'acquisition.",
  "settings.recycleBinHistoryTruncated":
    "Ce résumé affiche jusqu'à 50 événements associés parmi les 5 000 derniers événements d'acquisition et de fichier du titre. L'historique associé plus ancien n'est peut-être pas inclus.",
  "settings.recycleBinFileCountOne": "{{count}} fichier",
  "settings.recycleBinFileCountOther": "{{count}} fichiers",
  "settings.recycleBinBatchLimit":
    "Sélectionnez au maximum {{count}} fichiers de la corbeille à la fois.",
  "settings.recycleBinRestoreQueuedOne":
    "Restauration de {{count}} fichier de la corbeille mise en file d'attente.",
  "settings.recycleBinRestoreQueuedOther":
    "Restauration de {{count}} fichiers de la corbeille mise en file d'attente.",
  "settings.recycleBinDeleteQueuedOne":
    "Suppression de {{count}} fichier de la corbeille mise en file d'attente.",
  "settings.recycleBinDeleteQueuedOther":
    "Suppression de {{count}} fichiers de la corbeille mise en file d'attente.",
  "settings.recycleBinRestoreSelectedTitle":
    "Restaurer des fichiers de la corbeille",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} destination est occupée. Choisissez de conserver les deux fichiers ou de déplacer le fichier actuel dans la corbeille avant la restauration.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} destinations sont occupées. Choisissez de conserver les deux fichiers ou de déplacer le fichier actuel dans la corbeille avant la restauration.",
  "settings.recycleBinRestoreDescriptionOne":
    "Restaurer {{count}} fichier sélectionné à son chemin d'origine.",
  "settings.recycleBinRestoreDescriptionOther":
    "Restaurer {{count}} fichiers sélectionnés à leurs chemins d'origine.",
  "settings.recycleBinRestoreBadFileOne":
    "1 élément est un fichier marqué comme défectueux pour son titre.",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} éléments sont des fichiers marqués comme défectueux pour leurs titres.",
  "settings.recycleBinRestoreClearBadFiles":
    "Les restaurer quand même et retirer leur marque. Cela nécessite la permission de gérer ces titres.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Supprimer définitivement {{count}} fichier sélectionné de la corbeille. Cette action est irréversible.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Supprimer définitivement {{count}} fichiers sélectionnés de la corbeille. Cette action est irréversible.",
  "settings.recycleBinKeepBothAndRestore": "Conserver les deux et restaurer",
  "settings.recycleBinReplaceExistingAndRestore":
    "Remplacer l'existant et restaurer",
  "settings.recycleBinKeepBoth": "Conserver les deux",
  "settings.recycleBinKeepBothDescription":
    "Restaurer les fichiers en conflit avec un suffixe -restored.",
  "settings.recycleBinReplaceExisting": "Remplacer l'existant",
  "settings.recycleBinReplaceExistingDescription":
    "Déplacer chaque fichier actuel dans la corbeille, puis restaurer le fichier sélectionné à sa place.",
  "status.recycleBinSettingsSaved": "Paramètres de la corbeille enregistrés.",
  "settings.recycleBinPathExistingItems":
    "Changer de dossier déplace les éléments déjà recyclés vers le nouveau dossier. Un élément qui ne peut pas être déplacé reste dans l'ancien dossier et est listé ici après l'enregistrement.",
  "settings.recycleBinRetentionDays":
    "Conserver les fichiers de la corbeille pendant (jours)",
  "settings.recycleBinRetentionDaysHelp":
    "Les fichiers de la corbeille sont supprimés définitivement après ce nombre de jours.",
  "settings.recycleBinRetentionDaysInvalid":
    "Saisissez un nombre entier de jours entre {{min}} et {{max}}.",
  "settings.recycleBinEffectivePaths":
    "Les fichiers supprimés vont actuellement dans :",
  "settings.recycleBinNoEffectivePaths":
    "Aucune racine de bibliothèque n'est encore configurée.",
  "settings.recycleBinValidationError":
    "Le nettoyage automatique est suspendu jusqu'à ce que ce problème soit corrigé : {{error}}",
  "settings.recycleBinRelocatedOne":
    "{{count}} élément recyclé déplacé vers le nouveau dossier.",
  "settings.recycleBinRelocatedOther":
    "{{count}} éléments recyclés déplacés vers le nouveau dossier.",
  "settings.recycleBinRelocationFailedOne":
    "{{count}} élément recyclé n'a pas pu être déplacé :",
  "settings.recycleBinRelocationFailedOther":
    "{{count}} éléments recyclés n'ont pas pu être déplacés :",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Paramètres de la corbeille enregistrés, mais certains éléments recyclés n'ont pas pu être déplacés.",
  "appUpgrade.title": "Mise à niveau de l’application",
  "appUpgrade.subtitle": "Version et gestion des mises à niveau",
  "appUpgrade.upgradeNow": "Mettre à niveau",
  "appUpgrade.confirmTitle": "Mettre l’application à niveau ?",
  "appUpgrade.confirmDescription": "Mettre à niveau vers {{version}} ?",
  "appUpgrade.confirmAction": "Démarrer la mise à niveau",
  "appUpgrade.restartNotice": "Scryer redémarrera pendant cette mise à niveau.",
  "appUpgrade.uacNotice": "Windows affichera une invite locale d’élévation.",
  "appUpgrade.startFailed": "Impossible de démarrer la mise à niveau.",
  "appUpgrade.targetChanged":
    "La mise à niveau disponible a changé. Vérifiez-la et réessayez.",
  "appUpgrade.loading": "Chargement de l’état de mise à niveau…",
  "appUpgrade.currentVersion": "Version actuelle",
  "appUpgrade.availableVersion": "Version disponible",
  "appUpgrade.noUpdate": "Aucune mise à niveau disponible",
  "appUpgrade.installationKind": "Type d’installation",
  "appUpgrade.managementOwner": "Gestionnaire de mise à niveau",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Opérateur",
  "appUpgrade.eligibility": "Éligibilité à la mise à niveau",
  "appUpgrade.eligibility.eligible":
    "Cette installation peut être mise à niveau dans l’application.",
  "appUpgrade.eligibility.managed_by_docker":
    "Cette installation est gérée par Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "Cette installation est gérée par Homebrew.",
  "appUpgrade.eligibility.managed_by_winget":
    "Cette installation est gérée par winget.",
  "appUpgrade.eligibility.windows_supervised":
    "Cette installation Windows est gérée de l’extérieur.",
  "appUpgrade.eligibility.disabled_by_operator":
    "Les mises à niveau intégrées sont désactivées par l’opérateur.",
  "appUpgrade.eligibility.unsupported_layout":
    "Cette configuration d’installation n’est pas prise en charge.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "Le répertoire d’installation n’est pas accessible en écriture.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS exécute Scryer depuis une copie temporaire. Déplacez Scryer dans le dossier Applications et ouvrez-le depuis là.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer s'exécute depuis un volume en lecture seule. Faites glisser Scryer dans le dossier Applications et ouvrez-le depuis là.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "Cette application n'a pas été lancée par l'app Scryer ; elle ne peut donc pas redémarrer après une mise à jour.",
  "appUpgrade.eligibility.unknown":
    "L’éligibilité à la mise à niveau est indisponible.",
  "appUpgrade.rebootRequired":
    "Redémarrez Windows pour terminer cette mise à niveau.",
  "appUpgrade.activeRun": "Mise à niveau en cours",
  "appUpgrade.latestRun": "Dernière mise à niveau",
  "appUpgrade.runStatusLabel": "État : {{status}}",
  "appUpgrade.runStatus.queued": "En attente",
  "appUpgrade.runStatus.discovering": "Préparation",
  "appUpgrade.runStatus.running": "En cours",
  "appUpgrade.runStatus.completed": "Terminée",
  "appUpgrade.runStatus.warning": "Terminée avec des avertissements",
  "appUpgrade.runStatus.failed": "Échouée",
  "appUpgrade.phase.checking": "Vérification",
  "appUpgrade.phase.downloading": "Téléchargement",
  "appUpgrade.phase.verifying": "Validation",
  "appUpgrade.phase.staging": "Préparation",
  "appUpgrade.phase.applying": "Application",
  "appUpgrade.phase.awaiting_elevation": "En attente d’élévation",
  "appUpgrade.phase.restarting": "Redémarrage",
  "appUpgrade.phase.reboot_required": "Redémarrage requis",
  "appUpgrade.phase.unknown": "En cours",
  "appUpgrade.downloadProgress": "{{downloaded}} sur {{total}} téléchargés",
  "appUpgrade.downloadedBytes": "{{downloaded}} téléchargés",
  "appUpgrade.operatorGuidance": "Mise à niveau gérée par l’opérateur",
  "appUpgrade.guidance.winget":
    "Exécutez cette commande dans un terminal élevé.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Téléchargez la nouvelle image et recréez le conteneur avec votre configuration de déploiement.",
  "appUpgrade.guidance.homebrew": "Exécutez cette commande dans un terminal.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "Les mises à niveau intégrées sont désactivées par une variable d’environnement.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Utilisez la méthode de mise à niveau fournie par l’opérateur de cette installation.",
  "appUpgrade.installationKind.portable": "Portable",
  "appUpgrade.installationKind.directMsi": "MSI direct",
  "appUpgrade.installationKind.macosAppBundle": "Application macOS",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows supervisé",
  "appUpgrade.installationKind.disabled": "Désactivé",
  "appUpgrade.installationKind.unsupported": "Non pris en charge",
  "appUpgrade.success": "Mis à niveau vers {{version}}",
  "appUpgrade.failed": "La mise à niveau a échoué.",
  // ── Lifecycle rules ──
  "settings.lifecycleRules": "Règles de cycle de vie",
  "nav.rules": "Règles",
  "settings.rulesScoring": "Règles de notation",
  "settings.lifecycleNavRules": "Règles",
  "settings.lifecycleNavTry": "Essayer une règle",
  "settings.lifecycleNavHistory": "Historique",
  "settings.lifecycleRuleAction": "Action",
  "settings.lifecycleActionSequence": "Séquence d'actions",
  "settings.lifecycleSequenceObserveOnly": "Simulation uniquement",
  "settings.lifecycleSequenceHistoryWaiting":
    "en attente d'une étape précédente",
  "settings.lifecycleSequenceHistorySearchRequested": "recherche demandée",
  "settings.lifecycleSequenceHistorySearchAccepted": "acceptée",
  "settings.lifecycleSequenceHistoryJob": "tâche {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Arrêter la surveillance",
  "settings.lifecycleSequenceStepDeleteFiles": "Supprimer les fichiers",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Changer le profil de qualité",
  "settings.lifecycleSequenceStepSearch": "Rechercher",
  "settings.lifecycleSequenceStepAddTags": "Ajouter des étiquettes",
  "settings.lifecycleSequenceStepRemoveTags": "Retirer des étiquettes",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles":
    "Supprimer le titre et les fichiers",
  "settings.lifecycleRuleView": "Voir",
  "settings.lifecycleRuleViewTitle": "Voir la règle intégrée",
  "settings.lifecycleRuleSystemOwnedNote":
    "Cette règle est fournie avec Scryer et ne peut pas être modifiée. Changez son état depuis la liste des règles.",
  "settings.lifecycleSwitchEnabled": "Cycle de vie",
  "settings.lifecycleSwitchEnabledHelp":
    "Évaluer les règles et afficher leurs candidats sur cette instance.",
  "settings.lifecycleSwitchActionsPaused": "Suspendre toutes les actions",
  "settings.lifecycleSwitchActionsPausedHelp":
    "Pendant la suspension, les règles activées continuent d'enregistrer des candidats, mais rien n'est retiré de la surveillance, modifié ni supprimé.",
  "settings.lifecycleSwitchesLocked":
    "La lecture des commutateurs du cycle de vie nécessite la permission des paramètres système. Demandez à un administrateur si les règles de cycle de vie sont activées et si les actions sont suspendues.",
  "settings.lifecycleSwitchesUpdated": "Paramètres du cycle de vie mis à jour.",
  "settings.lifecycleUnpauseConfirmTitle":
    "Reprendre les actions du cycle de vie ?",
  "settings.lifecycleUnpauseConfirmBody":
    "Les règles activées agiront sur leurs candidats à mesure que chaque délai de grâce s'écoule, y compris les règles qui suppriment des fichiers.",
  "settings.lifecycleUnpauseConfirmAction": "Reprendre les actions",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Les règles de cycle de vie ne sont pas activées sur cette instance ; aucun candidat n'est donc affiché.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Toutes les règles sont désactivées ; rien n'est donc évalué. Passez d'abord une règle en Simulation.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} supprime des fichiers. Une fois activée, elle agit sur les candidats ci-dessous à mesure que chaque délai de grâce s'écoule, sauf si les actions sont suspendues.",
  "settings.lifecycleArmDestructiveTitle":
    "Activer une règle qui supprime des fichiers ?",
  "settings.lifecycleRuleGraceDays": "Jours de grâce",
  "settings.lifecycleRuleGraceDaysHelp":
    "Jours après la première correspondance de la règle avant que l'action ne s'exécute (aucune action ne s'exécute pour l'instant).",
  "settings.lifecycleRuleScheduleHelp":
    "Chaque règle s'exécute selon sa propre planification. Une exécution évalue la règle, puis applique ses candidats dont le délai de grâce est écoulé. Modifier la planification conserve l'état de la règle. Les heures quotidiennes, hebdomadaires et cron utilisent l'heure locale du serveur.",
  "settings.lifecycleRuleScheduleManualHelp":
    "Cette règle ne s'exécute jamais d'elle-même. Lancez-la depuis Exécutions et historique.",
  "settings.lifecycleRuleLibraries": "Portée des bibliothèques",
  "settings.lifecycleRuleLibrariesHelp":
    "Ne cochez aucune bibliothèque pour appliquer la règle à toute la collection.",
  "settings.lifecycleRuleLibrariesAll": "Toutes les bibliothèques",
  "settings.lifecycleRuleCreate": "Créer une règle de cycle de vie",
  "settings.lifecycleRuleUpdate": "Mettre à jour la règle de cycle de vie",
  "settings.lifecycleRuleCopy": "Copier comme nouvelle règle",
  "settings.lifecycleRuleCreateNew": "Créer une nouvelle règle de cycle de vie",
  "settings.lifecycleRuleValidationRequired":
    "Le nom, la source du filtre et une action sont requis.",
  "settings.lifecycleRuleConfirmDiscardTitle":
    "Abandonner les modifications non enregistrées ?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "L'éditeur de règles de cycle de vie contient des modifications non enregistrées qui seront perdues.",
  "settings.lifecycleRuleDeleting":
    "Supprimer la règle de cycle de vie {{name}} ?",
  "settings.noLifecycleRulesFound":
    "Aucune règle de cycle de vie pour l'instant.",
  "settings.lifecycleActionDoNothing": "Ne rien faire",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Ne plus suivre la portée, conserver les fichiers",
  "settings.lifecycleActionDeleteTitleAndFiles":
    "Supprimer le titre et ses fichiers",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Ne plus suivre le titre, supprimer tous les fichiers",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Ne plus suivre la série, supprimer les fichiers existants",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Ne plus suivre la portée, supprimer ses fichiers",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Ne plus suivre la saison, supprimer ses fichiers, puis supprimer la série si elle est vide",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Ne plus suivre la saison, puis ne plus suivre la série si elle est vide",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Changer le profil de qualité et lancer une recherche s'il a changé",
  "settings.lifecyclePreviewTitle": "Aperçu",
  "settings.lifecyclePreviewSubtitle":
    "Exécutez le filtre sur des titres réels. L'aperçu est en lecture seule : il indique ce qui correspondrait et ne modifie rien.",
  "settings.lifecyclePreviewLibrary": "Bibliothèque",
  "settings.lifecyclePreviewLibraryPlaceholder":
    "Sélectionner une bibliothèque",
  "settings.lifecyclePreviewLimit": "Titres",
  "settings.lifecyclePreviewLimitHelp": "Jusqu'à {{max}} titres par exécution.",
  "settings.lifecyclePreviewRun": "Lancer l'aperçu",
  "settings.lifecyclePreviewRunning": "Aperçu en cours...",
  "settings.lifecyclePreviewNoTitles": "Aucun titre n'a été évalué.",
  "settings.lifecyclePreviewColOutcome": "Résultat",
  "settings.lifecyclePreviewColReasons": "Codes de raison",
  "settings.lifecyclePreviewOutcomeMatch": "CORRESPOND",
  "settings.lifecyclePreviewOutcomeNoMatch": "AUCUNE CORRESPONDANCE",
  "settings.lifecyclePreviewOutcomeUnknown": "INCONNU",
  "settings.lifecyclePreviewOutcomeError": "ERREUR",
  "settings.lifecyclePreviewMeta": "Évalué {{time}} · filtre {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Règle",
  "settings.lifecyclePreviewRuleSelectPlaceholder":
    "Sélectionner une règle enregistrée",
  "settings.lifecycleRuleUpdated": "Règle de cycle de vie mise à jour.",
  "settings.lifecycleRuleCreated":
    "Règle de cycle de vie créée et enregistrée désactivée.",
  "settings.lifecycleRuleDeleted": "Règle de cycle de vie {{name}} supprimée.",
  "settings.lifecycleRuleState": "État",
  "settings.lifecycleRuleStateHelp":
    "Les règles désactivées ne sont jamais évaluées. La simulation enregistre les candidats sans agir. Les règles activées agissent sur leurs candidats une fois chaque délai de grâce écoulé.",
  "settings.lifecycleRuleStateUpdated": "{{name}} mis à jour.",
  "settings.lifecycleRuleStateDisabled": "Désactivée",
  "settings.lifecycleRuleStateDisabledHelp": "Jamais évaluée.",
  "settings.lifecycleRuleStateDryRun": "Simulation",
  "settings.lifecycleRuleStateDryRunHelp":
    "Enregistre les candidats ; n'effectue aucune action.",
  "settings.lifecycleRuleStateEnabled": "Activée",
  "settings.lifecycleRuleStateEnabledHelp":
    "Agit sur les candidats une fois leur délai de grâce écoulé.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Modifiée depuis son activation. Examinez les candidats et réactivez-la.",
  "settings.lifecycleRuleSystemOwned": "Intégrée",

  // ── Règles de cycle de vie — état de l'instance ──

  // ── Règles de cycle de vie — verrous de l'instance ──

  // ── Règles de cycle de vie — mode et armement ──
  "settings.lifecycleArmDestructiveLoading":
    "Comptage des candidats déjà retenus par cette règle…",
  "settings.lifecycleArmDestructiveCount":
    "{{count}} candidats pourraient être traités.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "Cette règle ne retient actuellement aucun candidat pouvant être traité.",
  "settings.lifecycleArmDestructiveCountChanged":
    "Le nombre a changé pendant votre lecture : cette règle en retient maintenant {{count}}. Vérifiez le chiffre et confirmez à nouveau.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Je comprends que cette règle peut supprimer les fichiers de {{count}} titres.",
  "settings.lifecycleArmDestructiveConfirm": "Activer",
  "settings.lifecycleCandidatesTitle": "Départs prochains",
  "settings.lifecycleCandidatesSubtitle":
    "Titres correspondant à une règle, les plus proches de l'échéance en premier. Aucune action n'a encore été effectuée sur ces titres.",

  // ── Règles de cycle de vie — candidats ──
  "settings.lifecycleCandidatesFilterRule": "Règle",
  "settings.lifecycleCandidatesFilterState": "État",
  "settings.lifecycleCandidatesFilterLibrary": "Bibliothèque",
  "settings.lifecycleCandidatesAllRules": "Toutes les règles",
  "settings.lifecycleCandidatesAllStates": "Tous les états",
  "settings.lifecycleCandidatesAllLibraries": "Toutes les bibliothèques",
  "settings.lifecycleCandidatesColRule": "Règle",
  "settings.lifecycleCandidatesColState": "État",
  "settings.lifecycleCandidatesColFirstMatched": "Première correspondance",
  "settings.lifecycleCandidatesColDue": "Échéance",
  "settings.lifecycleCandidatesHeldSince": "En attente depuis {{time}}",
  "settings.lifecycleCandidatesEmpty":
    "Aucun candidat ne correspond à ces filtres.",
  "settings.lifecycleCandidateExclude": "Exclure ce titre",
  "settings.lifecycleCandidateStateObserving": "En observation",
  "settings.lifecycleCandidateStatePendingAction": "Action en attente",
  "settings.lifecycleCandidateStateDue": "Échu",
  "settings.lifecycleCandidateStateExecuting": "En cours d'exécution",
  "settings.lifecycleCandidateStateSucceeded": "Réussi",
  "settings.lifecycleCandidateStateFailed": "Échoué",
  "settings.lifecycleCandidateStateCanceled": "Annulé",
  "settings.lifecycleCandidateStateExcluded": "Exclu",
  "settings.lifecycleCandidateStateBlocked": "Bloqué",
  "settings.lifecycleCountdownDueNow": "Échu maintenant",
  "settings.lifecycleCountdownInMinutes": "dans {{count}} min",
  "settings.lifecycleCountdownInHours": "dans {{count}} h",
  "settings.lifecycleCountdownInDays": "dans {{count}} j",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} min de retard",
  "settings.lifecycleCountdownOverdueHours": "{{count}} h de retard",
  "settings.lifecycleCountdownOverdueDays": "{{count}} j de retard",

  // ── Règles de cycle de vie — exécutions et historique ──
  "settings.lifecycleRunScope": "Portée",
  "settings.lifecycleRunScopeAll": "Toutes les règles",
  "settings.lifecycleRunEvaluationNow": "Évaluer maintenant",
  "settings.lifecycleRunEvaluationRunning": "Évaluation…",
  "settings.lifecycleRunActionsNow": "Exécuter les actions maintenant",
  "settings.lifecycleRunActionsRunning": "Exécution des actions…",
  "settings.lifecycleRunActionsNeedsRule":
    "Choisissez une règle ci-dessus pour l'appliquer maintenant.",
  "settings.lifecycleRunActionsHeldHelp":
    "Agir maintenant évalue d'abord la règle, comme chaque exécution planifiée, et réexamine donc les titres retenus. Un titre ajouté par l'évaluation qui est déjà échu, par exemple avec une règle sans délai de grâce, est traité dans la même exécution, suppressions comprises.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Choisissez la règle à appliquer. Les règles n'agissent que pour elles-mêmes ; agir maintenant nécessite donc une seule règle.",
  "settings.lifecycleRunStarted": "Exécution démarrée.",
  "settings.lifecycleRunNotStarted": "Rien n'a démarré : {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Exécutions d'évaluation",
  "settings.lifecycleEvaluationRunsEmpty":
    "Aucune exécution d'évaluation enregistrée pour l'instant.",
  "settings.lifecycleActionRunsTitle": "Exécutions d'action",
  "settings.lifecycleActionRunsEmpty":
    "Aucune exécution d'action enregistrée pour l'instant.",
  "settings.lifecycleRunColStarted": "Démarrée",
  "settings.lifecycleRunColStatus": "État",
  "settings.lifecycleRunColCounts": "Décomptes",
  "settings.lifecycleRunColDuration": "Durée",
  "settings.lifecycleRunCounts":
    "{{evaluated}} évalués · {{matched}} correspondants · {{noMatch}} sans correspondance · {{unknown}} inconnus · {{errors}} erreurs",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "rév. {{revision}}",
  "settings.lifecycleRunStatusRunning": "En cours",
  "settings.lifecycleRunStatusSucceeded": "Réussie",
  "settings.lifecycleRunStatusFailed": "Échouée",
  "settings.lifecycleRunStatusHeld": "En attente",
  "settings.lifecycleRunStatusAlreadySatisfied": "Déjà satisfaite",
  "settings.lifecycleRunStatusSkipped": "Ignorée",
  "settings.lifecycleActionRunColAttempt": "Tentative",

  // ── Règles de cycle de vie — exclusions ──
  "settings.lifecycleExclusionsTitle": "Exclusions",
  "settings.lifecycleExclusionsSubtitle":
    "Titres sur lesquels une règle de cycle de vie ne doit jamais agir. Une exclusion globale s'applique à toutes les règles.",
  "settings.lifecycleExclusionsEmpty": "Aucune exclusion.",
  "settings.lifecycleExclusionColScope": "Portée",
  "settings.lifecycleExclusionColReason": "Motif",
  "settings.lifecycleExclusionColCreated": "Ajoutée",
  "settings.lifecycleExclusionScopeGlobal": "Toutes les règles",
  "settings.lifecycleExclusionRemove": "Retirer l'exclusion",
  "settings.lifecycleExclusionRemoved": "Exclusion de {{title}} retirée.",
  "settings.lifecycleExclusionRemoving": "Retirer l'exclusion de {{title}} ?",
  "settings.lifecycleExcludeTitle": "Exclure des règles de cycle de vie",
  "settings.lifecycleExcludeBody":
    "{{title}} sera exclu à partir de la prochaine évaluation, et son candidat passera à exclu.",
  "settings.lifecycleExcludeScope": "Portée",
  "settings.lifecycleExcludeScopeGlobal": "Toutes les règles",
  "settings.lifecycleExcludeReason": "Motif",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Pourquoi ce titre est exclu (facultatif)",
  "settings.lifecycleExcludeConfirm": "Exclure",
  "settings.lifecycleExcluded": "{{title}} exclu des règles de cycle de vie.",
  "settings.refLifecycleTitle": "Référence des entrées du cycle de vie",
  "settings.refLifecycleIntro":
    "Chaque règle de cycle de vie reçoit un objet input par sujet : input.subject identifie ce qui est évalué, input.library indique où il se trouve, input.facts contient l'instantané des données, et l'enveloppe d'évaluation se trouve sur input lui-même. Une donnée est une valeur simple, et la clé est simplement absente lorsqu'il n'y a rien à signaler — écrivez donc input.facts.monitored, et non une vérification d'état. Si une règle lit une donnée que Scryer n'a pas pu observer pour ce sujet, Scryer retient le sujet pour vous ; vous n'avez jamais à écrire cette protection vous-même.",
  "settings.refLifecycleOutputTitle": "Sortie de la règle",
  "settings.refLifecycleOutputIntro":
    "Une règle indique quoi faire en définissant actions, ainsi que unknown et reasons, facultatifs. Un sujet correspond lorsqu'au moins une action s'applique à lui. Une décision qui n'a pas exactement cette forme est rejetée plutôt que convertie.",
  "settings.refLifecycleOutputUnknown":
    "unknown — booléen. Définissez-le lorsque la règle elle-même ne voit pas assez d'éléments pour décider ; unknown l'emporte toujours sur une correspondance. Les données que Scryer n'a pas pu observer sont déjà prises en charge pour vous ; ceci ne concerne donc que vos propres appréciations.",
  "settings.refLifecycleOutputReasons":
    "reasons — une liste ou un ensemble de 32 codes machine courts au maximum, de 120 caractères au plus chacun, expliquant la décision. Ils sont stockés sur le candidat et affichés dans l'aperçu.",
  "settings.refLifecycleOutputNoPackage":
    "N'écrivez ni ligne package ni ligne import. Scryer ajoute les deux lorsqu'il stocke la règle et les retire pour l'éditeur.",
  "settings.refLifecycleSectionInput": "— L'enveloppe d'évaluation",
  "settings.refLifecycleInputSchemaVersion":
    "Version du document d'entrée du cycle de vie pour laquelle cette règle est écrite",
  "settings.refLifecycleInputEvaluationTime":
    "Instant RFC3339 capturé une fois par exécution, afin que chaque sujet soit comparé à la même horloge. Utilisez-le pour les calculs de dates — time.now_ns() existe, mais un même sujet pourrait alors être décidé différemment lors d'une nouvelle tentative.",
  "settings.refLifecycleSectionSubject":
    "— Le titre, la saison ou l'épisode évalué",
  "settings.lifecycleFileSummary": "{{count}} fichiers · {{size}}",
  "settings.lifecycleTestTitle": "Choisissez un titre à tester",
  "settings.lifecyclePreviewExcluded": "Exclu des actions",
  "settings.lifecyclePreviewEstimatedDue":
    "En cas de correspondance maintenant : {{time}}",
  "settings.lifecyclePreviewDue": "Fin du délai de grâce : {{time}}",
  "settings.lifecyclePreviewSubject": "Sujet du test",
  "settings.lifecyclePreviewSample": "Échantillon de la bibliothèque",
  "settings.lifecycleRuleTemplate": "Modèle",
  "settings.lifecycleRuleTemplatePlaceholder": "Partir d'un modèle",
  "settings.lifecycleFileDeleted": "Supprimé",
  "settings.lifecycleFilePending": "En attente",
  "settings.lifecycleFileColPath": "Fichier",
  "settings.lifecycleFileResults": "Résultats par fichier",
  "settings.lifecycleFileProgress":
    "{{completed}} supprimé(s) · {{remaining}} restant(s)",
  "settings.refLifecycleSubjectId":
    "Identifiant Scryer du titre, de la collection ou de l'épisode pour la portée sélectionnée",
  "settings.refLifecycleCollectionId":
    "Identifiant de la collection de saison parente pour les sujets saison et épisode, s'il est connu",
  "settings.refLifecycleSubjectKind":
    "Granularité évaluée : title, season ou episode",
  "settings.refLifecycleSubjectTitleId":
    "Identifiant Scryer du titre auquel appartient le sujet",
  "settings.refLifecycleSubjectSeasonNumber":
    "Numéro de saison pour les sujets saison et épisode, s'il est connu",
  "settings.refLifecycleSubjectEpisodeId":
    "Identifiant de l'épisode ; présent uniquement pour les sujets épisode",
  "settings.refLifecycleSubjectFacet":
    "Type de média du titre (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Libellé d'affichage du titre, de la saison ou de l'épisode",
  "settings.refLifecycleSubjectYear":
    "Année de sortie du titre, si elle est connue",
  "settings.refLifecycleSectionLibrary":
    "— La bibliothèque où se trouve le sujet",
  "settings.refLifecycleLibraryId":
    "Identifiant de la bibliothèque contenant le sujet",
  "settings.refLifecycleLibraryName": "Nom d'affichage de cette bibliothèque",
  "settings.refLifecycleSectionQualityProfile":
    "— Le profil de qualité concerné par cette évaluation",
  "settings.refLifecycleQualityProfileId":
    "ID du profil de qualité, s'il est connu",
  "settings.refLifecycleQualityProfileName":
    "Nom du profil de qualité, s'il est connu",
  "settings.refLifecycleQualityProfileMain":
    "Indique s'il s'agit du profil de qualité principal du titre",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" décide des actions sur tout le titre, tous fichiers confondus ; "quality_profile" décide des actions de fichiers, de recherche, de profil de qualité et de sous-titres pour les seuls fichiers de ce profil',
  "settings.refLifecycleSectionSeason": "Saison (têtes de saison uniquement)",
  "settings.refLifecycleSeasonId": "ID de la saison en cours de décision.",
  "settings.refLifecycleSeasonFacts":
    "Les données propres à la saison, lues par les têtes de saison comme delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Enveloppes d'observation des données de la saison.",
  "settings.refLifecycleSectionEpisode": "Épisode (têtes d'épisode uniquement)",
  "settings.refLifecycleEpisodeId": "ID de l'épisode en cours de décision.",
  "settings.refLifecycleEpisodeNumber":
    "Numéro de l'épisode dans sa saison, s'il est connu.",
  "settings.refLifecycleEpisodeFacts":
    "Les données propres à l'épisode, lues par les têtes d'épisode comme delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Enveloppes d'observation des données de l'épisode.",
  "settings.refLifecycleFactsStorageRoots":
    "Une entrée pour chaque racine configurée sur laquelle se trouvent les fichiers du sujet, avec l'espace libre de cette racine. Inconnue si l'une de ces racines ne peut pas être lue.",
  "settings.refLifecycleSectionStorageRoots": "Racine de stockage",
  "settings.refLifecycleStorageRootId": "ID de la racine configurée.",
  "settings.refLifecycleStorageRootPath": "Chemin de la racine configurée.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Octets libres sur le volume de la racine.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Nombre total d'octets du volume de la racine.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Espace libre sur le volume de la racine, en pourcentage de son total.",
  "settings.refLifecycleFactsStorageRootsValue":
    "Les racines sur lesquelles se trouvent les fichiers du sujet, si elles sont connues.",
  "settings.refLifecycleSectionFacts":
    "— L'instantané des données ; chaque donnée est une valeur simple, et la clé est absente lorsque la donnée est absente ou n'a pas pu être observée",
  "settings.refLifecycleFactsMonitored": "Indique si le sujet est surveillé",
  "settings.refLifecycleFactsTags":
    "Étiquettes définies par l'utilisateur héritées du titre parent, en minuscules, issues du registre d'étiquettes qu'un administrateur gère dans les paramètres ; les entrées réservées scryer: des paramètres sont exclues",
  "settings.refLifecycleFactsQualityProfileId":
    "Profil de qualité hérité du titre parent",
  "settings.refLifecycleFactsAddedAt":
    "Date d'ajout du sujet à la bibliothèque",
  "settings.refLifecycleFactsAddedByUserId":
    "Utilisateur qui a ajouté le sujet ; absent lorsqu'une analyse ou la découverte l'a créé",
  "settings.refLifecycleFactsAddedByUsername":
    "Nom de l'utilisateur qui a ajouté le sujet",
  "settings.refLifecycleFactsRequested":
    "Indique si une demande de média a créé le sujet",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Utilisateurs qui ont demandé le sujet : l'auteur de la demande et les éventuels demandeurs supplémentaires",
  "settings.refLifecycleFactsRequestedByUsernames": "Noms de ces demandeurs",
  "settings.refLifecycleFactsRequestedAt":
    "Date de la première demande du titre",
  "settings.refLifecycleFactsFirstImportedAt":
    "Date de la première importation d'un fichier pour le sujet",
  "settings.refLifecycleFactsLastUpgradedAt":
    "Date de la dernière mise à niveau du sujet. Pas encore collectée, elle est donc toujours inconnue.",
  "settings.refLifecycleFactsHasFile":
    "Indique si le sujet a au moins un fichier sur le disque",
  "settings.refLifecycleFactsFileCount":
    "Nombre de fichiers du sujet sur le disque",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Taille cumulée sur le disque des fichiers du sujet",
  "settings.refLifecycleFactsFiles":
    "Les fichiers du sujet, avec les détails du média par fichier",
  "settings.refLifecycleFactsEpisodeCount":
    "Nombre d'épisodes couverts par le sujet",
  "settings.refLifecycleFactsEpisodeFileCount":
    "Nombre de ces épisodes qui ont un fichier",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "Nombre de ces épisodes qui sont surveillés",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "Nombre de ces épisodes non surveillés parce que la politique filler ou récapitulatif les ignore",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Rang de l'épisode par date de diffusion au sein de sa série",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Rang de la saison selon son épisode téléchargé éligible le plus récent",
  "settings.refLifecycleFactsActiveDownloads":
    "Indique si le sujet a un téléchargement en cours. Pas encore collectée, elle est donc toujours inconnue.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Utilisateurs qui ont regardé le sujet. Pour une saison ou une série entière, seuls les utilisateurs qui en ont regardé tous les épisodes diffusés, y compris ceux dont le fichier manque. Les épisodes à venir sont exclus ; les dates de diffusion non résolues ou les signaux incomplets sont inconnus. Une saison ou une série sans épisode diffusé n'est jamais terminée.",
  "settings.refLifecycleFactsLastWatchedAt":
    "Date de la dernière lecture du sujet par quiconque",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Noms des utilisateurs qui ont regardé le sujet",
  "settings.refLifecycleFactsWatchedByUsers":
    "Chaque utilisateur qui a regardé le sujet, avec sa dernière lecture et le nombre de fois qu'il l'a lu",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Indique si au moins un des demandeurs du sujet l'a lu",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Indique si tous les demandeurs du sujet l'ont lu",
  "settings.refLifecycleFactsRequestLeaseState":
    "État global des baux de demande du sujet : none, dormant, active ou expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "Date d'expiration du dernier bail actif sur le sujet",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "Nombre de baux de demande qui retiennent encore le sujet",
  "move.dialogTitle": "Déplacer des titres",
  "move.destinationLibrary": "Bibliothèque de destination",
  "move.destinationRoot": "Racine de destination",
  "move.destinationRootPlaceholder": "Choisir une racine",
  "move.actionHeading": "Déplacer vers…",
  "move.actionDescription":
    "Déplacez les fichiers de ce titre vers un autre dossier racine ou vers une autre bibliothèque.",
  "move.actionButton": "Déplacer vers…",
  "move.kindRootHeading": "Déplacer vers une autre racine",
  "move.kindLibraryHeading": "Déplacer vers une autre bibliothèque",
  "move.noOtherRoots":
    "Cette bibliothèque n'a aucun autre dossier racine vers lequel déplacer. Ajoutez-en un à la bibliothèque ou déplacez le titre vers une autre bibliothèque.",
  "move.back": "Retour",
  "move.next": "Suivant",
  "move.destinationNoSelection": "Aucun titre sélectionné.",
  "move.destinationMixedSourceLibraries":
    "La sélection couvre plusieurs bibliothèques ; déplacez une bibliothèque à la fois.",
  "move.destinationCrossLibraryNotice":
    "Ces titres quittent leur bibliothèque actuelle et rejoignent {{library}}.",
  "move.transferIntoLibrary": "Transféré vers {{library}}.",
  "move.sameNameWarning":
    "{{library}} contient déjà un titre nommé « {{title}} ». Scryer ne fusionne jamais d'après le nom : ce transfert laissera donc deux titres portant ce nom.",
  "move.ambiguousDestinationHelp":
    "Plusieurs titres de la bibliothèque de destination partagent l'identité de ce titre, et Scryer ne devinera pas lequel. Résolvez d'abord l'identité dans la bibliothèque de destination, puis déplacez ce titre de nouveau.",
  "move.ambiguousCandidateShared": "Partage {{identities}}",
  "move.mergeStatement":
    "Fusionne avec « {{title}} ». Les deux ne font plus qu'un seul titre : l'identité de ce titre est absorbée et les réglages de « {{title}} » l'emportent.",
  "move.mergeSummaryHeading": "Ce que fait cette fusion",
  "move.mergeNoDetails": "Cette fusion ne reporte rien d'autre.",
  "move.mergeBlockedHeading":
    "Cette fusion ne peut pas s'exécuter : ces enregistrements ne peuvent pas être reportés.",
  "move.mergeCarried":
    "{{files}} fichier(s) multimédia et {{history}} entrées d'historique l'accompagnent.",
  "move.mergeDropped":
    "{{count}} autre(s) enregistrement(s) du titre fusionné ne sont pas repris et disparaissent avec lui.",
  "move.mergeRoleChangesHeading":
    "{{demotions}} fichier(s) deviennent des copies supplémentaires",
  "move.mergeRoleChangesHeadingPlain": "Rôles des fichiers",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "« {{title}} » a déjà un fichier principal pour ces épisodes. Les fichiers entrants sont conservés comme copies supplémentaires ; rien de ce qui existe n'est remplacé.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "« {{title}} » a déjà un fichier principal. Le fichier entrant est conservé comme copie supplémentaire ; rien de ce qui existe n'est remplacé.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Un autre fichier de ce déplacement est déjà le principal pour ces épisodes, ceux-ci sont donc conservés comme copies supplémentaires.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Un autre fichier de ce déplacement est déjà le principal, celui-ci est donc conservé comme copie supplémentaire.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "Ces fichiers figurent ici sous deux épisodes qui n'en font qu'un à la destination. Chacun n'y figure qu'une fois.",
  "move.mergeRoleUnnamedFile": "fichier {{id}}",
  "move.catalogOnlyFastPath":
    "Ces titres n'ont aucun fichier sur le disque : il s'agit d'une réaffectation de catalogue seulement, rien ne bouge et aucun mode n'est requis.",
  "move.selectDestinationPrompt":
    "Choisissez une racine de destination pour voir le plan.",
  "move.previewLoading": "Construction du plan…",
  "move.gatheringInfo": "Collecte des informations…",
  "move.methodManaged": "Scryer déplace les fichiers",
  "move.methodManual": "Je déplacerai les fichiers moi-même",
  "move.manualLoading": "Chargement des instructions de dossier…",
  "move.manualInstructions":
    "Déplacez les fichiers, puis revenez et cliquez sur Suivant.",
  "move.changeDestination": "Changer de destination",
  "move.manualMappingChanged":
    "Les emplacements du catalogue ont changé. Vérifiez les dossiers mis à jour avant de cliquer à nouveau sur Suivant.",
  "move.manualStructure":
    "Utilisez les dossiers de destination ci-dessous en conservant les noms de fichiers et les répertoires relatifs. Suivant met à jour le catalogue en considérant que vous avez déplacé les fichiers ; Scryer ne les vérifiera ni ne les modifiera.",
  "move.manualSource": "Dossier actuel",
  "move.manualDestination": "Déplacer vers le dossier",
  "move.retryInstructions": "Recharger les instructions",
  "move.previewFailed": "Échec de l'aperçu du déplacement.",
  "move.planChanged":
    "Le plan a changé depuis votre aperçu. Consultez le nouveau plan avant de confirmer.",
  "move.rePreview": "Prévisualiser à nouveau",
  "move.summaryTitles": "Titres",
  "move.summaryFiles": "Fichiers",
  "move.summarySize": "Taille totale",
  "move.sampledItems": "échantillon",
  "move.blockedHeading":
    "{{count}} titre(s) ne peuvent pas encore être déplacés",
  "move.blockedHelp":
    "Désélectionnez-les pour déplacer le reste, ou attendez la fin de leur traitement.",
  "move.deselect": "Désélectionner",
  "move.deselectedCount": "{{count}} titre(s) retirés de ce déplacement.",
  "move.restoreSelection": "Restaurer la sélection",
  "move.titleFileSummary": "{{files}} fichier(s) · {{size}}",
  "move.freeSpaceRequired":
    "Nécessite {{required}} sur la destination ; {{available}} libres.",
  "move.freeSpaceUnknown": "inconnu",
  "move.freeSpaceInsufficient": "La destination n'a pas assez d'espace libre.",
  "move.startRefusedNoSpace":
    "La destination n'a pas assez d'espace libre pour ce déplacement. Libérez de l'espace ou déplacez moins de titres, puis réessayez.",
  "move.freeSpaceNotProbed": "Le volume de destination n'a pas pu être mesuré.",
  "move.freeSpaceRecycleOtherVolume":
    "La corbeille est sur un autre volume et nécessite {{required}}.",
  "move.typedConfirmationPrompt": "Saisissez la phrase pour confirmer",
  "move.confirm": "Démarrer le déplacement",
  "move.startFailed": "Échec du démarrage du déplacement.",
  "move.operationLoading": "Chargement de l'opération…",
  "move.operationLoadFailed": "Échec du chargement de l'opération.",
  "move.operationMissing": "Cette opération n'existe plus.",
  "move.operationProgress":
    "Titres {{titles}} · Fichiers {{files}} · {{bytes}}",
  "move.transferShowMore": "Afficher plus",
  "move.groupShowing": "{{shown}} affichés sur {{total}}",
  "move.groupShowMore": "Afficher {{count}} de plus",
  "move.transferFilesForTitle": "Afficher les fichiers de {{title}}",
  "move.transferFilePath": "Fichier",
  "move.transferCopyProgress": "Placement",
  "move.transferPlacementAwaitingComparison": "En attente de comparaison",
  "move.transferVerifyProgress": "Vérification",
  "move.transferNoFiles": "Aucun transfert de fichier pour ce titre.",
  "move.transferFileState.QUEUED": "En file d'attente",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "En attente du stockage · vérification toutes les 2 min",
  "move.transferFileState.DUPLICATE": "Doublon (pas de copie)",
  "move.transferFileState.MOVING": "Déplacement",
  "move.transferFileState.VERIFYING": "Vérification",
  "move.transferFileState.COMPARING": "Comparaison des fichiers",
  "move.transferFileState.RECORDING": "Enregistrement du résultat",
  "move.transferFileState.DONE": "Terminé",
  "move.transferFileState.FAILED": "Erreur",
  "move.transferFileState.BLOCKED": "Bloqué",
  "move.transferFileState.CANCELED": "Annulé",
  "move.transferFileState.NOT_PROCESSED": "Non traité",
  "move.transferShowLess": "Afficher moins",
  "move.transferOverallProgress": "Progression globale",
  "move.transferEstimating": "Estimation…",
  "move.transferDisconnected": "Reconnexion…",
  "move.transferEta": "Environ {{minutes}} min restantes",
  "move.transferColumnTitle": "Titre",
  "move.transferColumnStatus": "Statut",
  "move.transferColumnFiles": "Fichiers terminés/total",
  "move.transferColumnCurrentFile": "Fichier en cours",
  "move.transferColumnProgress": "Progression",
  "move.transferRange": "{{from}}–{{to}} sur {{total}}",
  "move.transferPrevious": "Précédent",
  "move.transferNext": "Suivant",
  "move.transferActive":
    "{{copying}} en déplacement · {{verifying}} en vérification",
  "move.transferActiveRecording":
    "{{copying}} en déplacement · {{verifying}} en vérification · {{recording}} en enregistrement",
  "move.transferTitleRecording": "Enregistrement des résultats",
  "move.transferDetailPending": "Aucun détail supplémentaire disponible.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} dédupliqué face à {{to}}",
  "move.cancelAction": "Annuler l'opération",
  "move.cancelRequested":
    "Annulation demandée ; l'opération s'arrête au titre suivant.",
  "move.cancelNotPossible": "Cette opération est déjà terminée.",
  "move.cancelFailed": "Échec de la demande d'annulation.",
  "move.cancelDraining": "Arrêt au titre suivant",
  "move.resumeAction": "Reprendre",
  "move.resumeRequested": "Reprise depuis le dernier point vérifié.",
  "move.resumeNotPossible": "Cette opération ne peut pas être reprise.",
  "move.resumeFailed": "Échec de la reprise de l'opération.",
  "move.retryAction": "Réessayer",
  "move.retryRequested":
    "Nouvelle tentative à partir du dernier point de contrôle vérifié.",
  "move.retryNotPossible": "Cette opération ne peut pas être réessayée.",
  "move.retryFailed": "Échec de la nouvelle tentative de l'opération.",
  "move.abandonAction": "Abandonner",
  "move.abandonRequested":
    "Abandonnée. Ses titres et ses racines sont libérés ; les titres terminés restent inchangés, et Réessayer déplacera le reste une fois le stockage revenu.",
  "move.abandonNotPossible": "Cette opération est déjà arrêtée.",
  "move.abandonFailed": "Échec de l'abandon de l'opération.",
  "move.stalledNoRunner": "Aucun exécutant",
  "move.stalledGuidance":
    "Aucun exécutant ne traite cette opération. Si le stockage est revenu, appuyez sur Reprendre. S'il ne reviendra pas, appuyez sur Abandonner pour libérer ses titres et ses racines ; Réessayer sera ensuite disponible.",
  "move.planAgainAction": "Replanifier",
  "move.planAgainTitleAction": "Replanifier ce titre",
  "move.planAgainFailed":
    "Impossible d'ouvrir la boîte de dialogue de déplacement.",
  "move.planAgainCatalogBlocked":
    "{{count}} titre(s) sont exclus de Replanifier, car la mise à jour de leur catalogue ne s'est pas terminée après la vérification des fichiers ; Réessayer les termine.",
  "move.reason.ownership_conflict":
    "Une autre opération détient encore certains de ces titres ou racines. Attendez qu'elle se termine (ou annulez-la), puis réessayez.",
  "move.reason.storage_error":
    "Un fichier n'a pas pu être lu ou écrit. Rien n'a été supprimé de la source. Corrigez le problème de stockage (espace libre, permissions, montage), puis réessayez ; les fichiers déjà vérifiés ne sont pas recopiés.",
  "move.reason.verification_mismatch":
    "Un fichier copié ne correspondait pas à sa source. La source n'est pas modifiée et la copie n'est pas considérée comme fiable. Réessayez ; si le même fichier échoue de nouveau, vérifiez le disque de destination.",
  "move.reason.stale_plan":
    "Quelque chose a changé sous le plan après la prévisualisation. Les titres terminés sont cohérents. Replanifiez le déplacement pour continuer avec une nouvelle prévisualisation.",
  "move.reason.merge_unavailable":
    "Ce titre ne peut plus être fusionné dans sa destination. Corrigez le titre de destination (ou désélectionnez-le), puis replanifiez le déplacement.",
  "move.reason.catalog_write_failed":
    "Les fichiers ont été copiés et vérifiés, mais la mise à jour du catalogue a échoué. Rien n'a été supprimé de la source. Réessayez pour terminer la mise à jour du catalogue ; ne planifiez pas de nouveau déplacement pour ce titre avant qu'elle ne réussisse.",
  "move.reason.source_cleanup_failed":
    "Le déplacement s'est terminé, mais l'ancienne copie n'a pas pu être supprimée. Réessayez pour la supprimer, ou vérifiez que le titre se lit depuis son nouvel emplacement et supprimez vous-même l'ancien dossier.",
  "move.reason.stranded":
    "Cette opération a été acceptée mais ne s'est jamais exécutée. Réessayez-la ou replanifiez le déplacement.",
  "move.reason.canceled":
    "Annulée entre deux titres. Les titres terminés restent inchangés ; réessayez pour déplacer le reste.",
  "move.reason.abandoned":
    "Abandonnée. Les titres terminés restent inchangés. Réessayez une fois le stockage revenu.",
  "move.reason.root_unavailable":
    "Une racine nécessaire à cette opération n'est pas disponible. Reprenez une fois qu'elle est de nouveau montée, ou abandonnez l'opération pour libérer ses titres.",
  "move.class.ROOT_MOVE": "Déplacement vers la racine de destination",
  "move.class.CROSS_LIBRARY_TRANSFER": "Transfert vers une autre bibliothèque",
  "move.class.CATALOG_ONLY":
    "Catalogue seulement (aucun fichier sur le disque)",
  "move.class.NO_OP": "Déjà à destination",
  "move.class.NEEDS_RESOLUTION": "Nécessite une décision",
  "move.class.INCOMPATIBLE": "Ne peut pas aller là",
  "move.planKind.MOVE": "Déplacements",
  "move.planKind.RENAME": "Renommages",
  "move.planKind.MERGE": "Fusions",
  "move.planKind.DEDUP": "Fusion possible de fichiers identiques",
  "move.planKind.CATALOG_CHANGE": "Modifications du catalogue",
  "move.planKind.ROLE_CHANGE": "Changements de rôle",
  "move.planKind.NO_OP": "Sans effet",
  "move.planKind.BLOCKED": "Bloqués",
  "move.planKind.UNMANAGED_CONTENT": "Contenu non géré",
  "move.planKind.WARNING": "Avertissements",
  "move.operationState.QUEUED": "En file d'attente",
  "move.operationState.PREPARING": "Préparation",
  "move.operationState.MOVING": "Déplacement",
  "move.operationState.VERIFYING": "Vérification",
  "move.transferDismiss": "Fermer",
  "move.operationState.RECONCILING": "Réconciliation",
  "move.operationState.CLEANING_UP": "Nettoyage",
  "move.operationState.COMPLETED": "Terminé",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Terminé avec avertissements",
  "move.operationState.CANCELED": "Annulé",
  "move.operationState.FAILED": "Échoué",
  "move.checkpointState.PENDING": "En attente",
  "move.checkpointState.MOVING": "Déplacement",
  "move.checkpointState.VERIFYING": "Vérification",
  "move.checkpointState.RECONCILING": "Réconciliation",
  "move.checkpointState.CLEANING_UP": "Nettoyage",
  "move.checkpointState.COMPLETED": "Terminé",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Terminé avec avertissements",
  "move.checkpointState.SKIPPED": "Ignoré",
  "move.checkpointState.BLOCKED": "Bloqué",
  "move.checkpointState.FAILED": "Échoué",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Récupération du dossier du titre (originaux conservés)",
  "move.operationType.FOLDER_REASSIGNMENT": "Réaffectation de dossier",
  "move.operationType.ROOT_MOVE": "Déplacement de racine",
  "move.operationType.ROOT_CHANGE": "Changement de racine",
  "move.operationType.ROOT_CONSOLIDATION": "Consolidation de racines",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "Transfert entre bibliothèques",
  "move.toastPreparing": "Préparation…",
  "move.toastTitlesProgress": "{{current}} / {{total}} titres",
  "move.toastDoneSubtitle": "Déplacement terminé · {{count}} titres",
  "move.toastWarningsSubtitle":
    "Terminé avec avertissements · {{count}} titres",
  "move.toastWarningsChip": "Certains titres sont à vérifier dans Activité.",
  "move.toastFailedSubtitle": "Déplacement échoué",
  "move.toastCanceledSubtitle": "Déplacement annulé",
  "move.startedHeading": "Le déplacement a démarré. Suivez-le dans Activité.",
  "move.viewInActivity": "Voir dans Activité",
  "rootChange.rowAction": "Changer la racine",
  "rootChange.unavailableWhileUnsaved":
    "Enregistrez ou annulez d'abord les modifications de racines en attente.",
  "rootChange.dialogTitle": "Changer la racine",
  "rootChange.dialogDescription":
    "Tout ce qui se trouve sur {path} est déplacé. Une opération sur toute la racine ne peut laisser aucun titre de côté.",
  "rootChange.destinationHeading": "Où va cette racine",
  "rootChange.destinationNewPath": "Un nouveau chemin",
  "rootChange.destinationNewPathHelp":
    "La racine conserve son identité et ses affectations de titres ; seul son chemin change.",
  "rootChange.destinationExistingRoot":
    "Une autre racine de cette bibliothèque",
  "rootChange.destinationExistingRootHelp":
    "Cette racine est fusionnée dans celle que vous choisissez, et sa configuration est retirée.",
  "rootChange.destinationNoOtherRoots":
    "Cette bibliothèque n'a pas d'autre racine dans laquelle fusionner.",
  "rootChange.destinationPathPlaceholder": "/mnt/nouveau-disque/films",
  "rootChange.planChanged":
    "Le plan a changé depuis votre aperçu. Refaites un aperçu avant de confirmer.",
  "rootChange.previewFailed":
    "Impossible de prévisualiser ce changement de racine.",
  "rootChange.previewing": "Lecture de toute la racine.",
  "rootChange.preview": "Aperçu",
  "rootChange.confirm": "Démarrer",
  "rootChange.startFailed": "Impossible de démarrer ce changement de racine.",
  "rootChange.startedHeading":
    "Le changement de racine a démarré. Suivez-le dans Activité.",
  "rootChange.viewInActivity": "Voir dans Activité",
  "rootChange.identityKeepsRoot":
    "Cette racine conserve son identité et l'ensemble de ses {titles} affectations de titres.",
  "rootChange.identityKeepsDefault":
    "Elle reste la racine par défaut de cette bibliothèque.",
  "rootChange.identityLosesDefault":
    "Elle n'est plus la racine par défaut de cette bibliothèque.",
  "rootChange.consolidationStatement":
    "Les {titles} titres de cette racine sont déplacés vers la racine que vous avez choisie.",
  "rootChange.consolidationRetiresConfiguration":
    "La configuration de la racine source est retirée une fois que tout est arrivé et que toute la mise à la corbeille est terminée.",
  "rootChange.defaultTransfers":
    "La racine de destination devient celle par défaut de cette bibliothèque : les nouveaux contenus y arriveront.",
  "rootChange.defaultStays":
    "La racine par défaut de cette bibliothèque ne change pas.",
  "rootChange.accountingHeading": "Chaque titre de cette racine",
  "rootChange.accountingAssigned": "Affectés",
  "rootChange.accountingRelocating": "Déplacés",
  "rootChange.accountingCatalogOnly": "Catalogue seul",
  "rootChange.accountingBlocked": "Bloqués",
  "rootChange.accountingDoesNotClose":
    "Les comptes ne correspondent pas au total. Ne confirmez pas ce plan.",
  "rootChange.blockedTitlesHeading":
    "{count} titres ne peuvent pas entrer dans cette opération.",
  "rootChange.blockedTitlesNoExclude":
    "Réparez-les avant de démarrer. Une opération sur toute la racine ne peut laisser aucun titre de côté.",
  "rootChange.groupsHeading": "Ce que fait cette consolidation",
  "rootChange.group.movingIntoUnusedFolders": "Vers des dossiers libres",
  "rootChange.group.mergingWithDestinationTitles": "Fusion",
  "rootChange.group.folderNameCollisions": "Nom de dossier pris",
  "rootChange.group.mediaCollisions": "Nom de média pris",
  "rootChange.group.dedupEligibleFiles": "Peut-être identiques",
  "rootChange.group.companionCollisions": "Nom de fichier associé pris",
  "rootChange.group.untrackedSourceEntries": "Non suivis à la source",
  "rootChange.renamedFoldersHeading": "Dossiers qui changent de nom",
  "rootChange.renamedFoldersSampled":
    "Seuls les premiers dossiers sont listés ici.",
  "rootChange.contentHeading": "Ce qui se trouve sur cette racine",
  "rootChange.contentManaged": "Médias suivis",
  "rootChange.contentCompanions": "Fichiers associés",
  "rootChange.contentUnknown": "Inexpliqué",
  "rootChange.contentSampled": "Seules les premières entrées sont listées ici.",
  "rootChange.unknownContentHelp":
    "{bytes} de contenu que rien ne suit. Il n'est jamais déplacé, jamais supprimé, et il maintient l'ancien emplacement en place.",
  "rootChange.retirementHeading": "L'ancien emplacement ensuite",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Seuls les répertoires vides sont supprimés : {count} d'entre eux.",
  "rootChange.retirementVerificationFirst":
    "Rien n'est supprimé à la source avant que sa copie de destination soit vérifiée.",
  "rootChange.retirementRetainedHeading": "Conservés avec leur contenu :",
  "rootChange.retirementBlockedHeading":
    "L'ancien emplacement reste jusqu'à ce que ceci soit résolu :",
  "rootChange.retirementPermitted":
    "Rien n'empêche de retirer l'ancien emplacement.",
  "rootChange.verificationStatement":
    "{files} fichiers ({bytes}) sont vérifiés intégralement à destination avant qu'une source ne soit mise à la corbeille.",
  "rootChange.insufficientSpace":
    "La destination ne dispose pas des {required} nécessaires.",
  "rootChange.typedConfirmationPrompt": "Saisissez la phrase pour confirmer",
  "rootChange.reason.root_identity_retained":
    "La racine conserve son identité ; seul son chemin change.",
  "rootChange.reason.catalog_only_root_change":
    "Aucun fichier suivi : il s'agit d'une réaffectation de catalogue.",
  "rootChange.reason.title_blocked_for_root_change":
    "Ce titre ne peut pas encore entrer dans le changement de racine.",
  "rootChange.reason.unknown_root_content":
    "Contenu à la racine qu'aucun titre n'explique.",
  "rootChange.reason.source_retirement_blocked":
    "L'ancien emplacement ne peut pas encore être retiré.",
  "rootChange.reason.file_outside_title_folder":
    "Un fichier suivi situé hors du dossier de son titre.",
  "rootChange.reason.hardlinked_source":
    "Le fichier source a d'autres liens physiques, qui ne suivent pas le déplacement.",
  "rootChange.reason.roots_consolidated":
    "Chaque titre de cette racine est déplacé vers la racine de destination.",
  "rootChange.reason.default_root_transferred":
    "La racine de destination devient celle par défaut de cette bibliothèque.",
  "rootChange.reason.moves_into_unused_folder":
    "Se déplace dans un dossier que rien n'occupe.",
  "rootChange.reason.merges_with_destination_title":
    "Fusionne avec un titre de destination avec lequel il partage une identité.",
  "rootChange.reason.folder_name_uniqued":
    "Le nom de dossier est pris à destination : celui-ci est donc renommé.",
  "rootChange.reason.catalog_only_consolidation":
    "Aucun fichier suivi : il s'agit d'une réaffectation de catalogue.",
  "rootChange.reason.destination_folder_exists":
    "Le dossier de destination existe déjà.",
  "rootChange.retirementBlocker.blocked_titles":
    "Certains titres ne peuvent pas entrer dans l'opération.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Contenu à la source que rien n'explique.",
  "rootChange.refusal.root_change_path_not_absolute":
    "Indiquez un chemin absolu.",
  "rootChange.refusal.root_change_paths_overlap":
    "Le nouveau chemin est à l'intérieur de l'ancien, ou l'inverse.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "Cette racine est un lien symbolique. Pointez-la d'abord vers le répertoire réel.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "Cette racine n'est pas lisible pour le moment : son contenu ne peut pas être planifié.",
  "rootChange.refusal.root_change_destination_not_empty":
    "Le nouveau chemin contient déjà du contenu. Choisissez un répertoire vide ou nouveau.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "Le répertoire parent du nouveau chemin n'existe pas.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "Ce chemin est déjà configuré comme racine d'une autre bibliothèque.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "Ce chemin chevauche la corbeille personnalisée : il ne doit ni contenir la corbeille ni se trouver à l'intérieur.",
  "rootChange.refusal.root_change_mode_not_supported":
    "Un changement de racine déplace toujours les fichiers ; « les fichiers sont déjà là » n'est pas proposé ici.",
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Indiquez un chemin absolu.",
  "rootChange.refusal.root_consolidation_same_root":
    "Une racine ne peut pas être fusionnée dans elle-même.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "L'une de ces racines est à l'intérieur de l'autre.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "Cette racine est un lien symbolique. Pointez-la d'abord vers le répertoire réel.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "Cette racine n'est pas lisible pour le moment : son contenu ne peut pas être planifié.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "La racine de destination n'est pas lisible pour le moment : ce qu'elle contient déjà ne peut pas être pris en compte.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    "Une consolidation déplace toujours les fichiers ; « les fichiers sont déjà là » n'est pas proposé ici.",
  "indexerSearch.queryPlaceholder":
    "Rechercher une release sur tous les indexeurs…",
  "indexerSearch.scope.indexers": "Indexeurs",
  "indexerSearch.scope.indexersAll": "Tous ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} sélectionnés",
  "indexerSearch.scope.indexersAllOption": "Tous les indexeurs",
  "indexerSearch.scope.categories": "Catégories",
  "indexerSearch.advanced": "Avancé",
  "indexerSearch.advanced.minSize": "Taille min.",
  "indexerSearch.advanced.maxSize": "Taille max.",
  "indexerSearch.advanced.minSeeders": "Seeders min.",
  "indexerSearch.advanced.maxAge": "Âge max.",
  "indexerSearch.advanced.limit": "Limite de résultats",
  "indexerSearch.page.next": "Page suivante",
  "indexerSearch.page.localSort":
    "Le tri et les filtres s'appliquent à cette page. Chaque nouvelle page suit l'ordre du serveur, du plus récent au plus ancien.",
  "indexerSearch.page.pending":
    "Certains indexeurs recherchent encore. Continuez pour vérifier s'il y a d'autres résultats.",
  "indexerSearch.error.capacity":
    "Le cache de recherche est plein. Lancez une nouvelle recherche une fois les autres recherches terminées.",
  "indexerSearch.error.cursor":
    "Un indexeur a répété son curseur de page et ne peut pas poursuivre cette recherche.",
  "indexerSearch.error.offset":
    "Cette suite de recherche n'est pas valide. Relancez la recherche.",
  "indexerSearch.error.cancelled": "Cette recherche a été annulée.",
  "indexerSearch.error.expired": "Cette page a expiré. Relancez la recherche.",
  "indexerSearch.error.limited":
    "Tous les indexeurs sélectionnés sont en pause. Réessayez plus tard.",
  "indexerSearch.error.unavailable":
    "Aucun indexeur sélectionné n'a pu répondre à cette recherche.",
  "indexerSearch.unit.gib": "Gio",
  "indexerSearch.unit.days": "jours",
  "indexerSearch.unit.perIndexer": "par indexeur",
  "indexerSearch.saveSearch": "Enregistrées",
  "indexerSearch.saveCurrentSearch": "Enregistrer la recherche actuelle",
  "indexerSearch.savedSearchesEmpty":
    "Aucune recherche enregistrée pour l'instant.",
  "indexerSearch.health.releases": "{{count}} releases",
  "indexerSearch.health.indexers": "{{answered}}/{{total}} indexeurs",
  "indexerSearch.health.elapsed": "{{seconds}} s",
  "indexerSearch.health.stillSearching":
    "{{count}} sur {{total}} cherchent encore",
  "indexerSearch.health.failed": "échec",
  "indexerSearch.health.coolingDown": "en pause",
  "indexerSearch.health.partial": "{{count}} · partiel",
  "indexerSearch.health.skipped": "ignoré",
  "indexerSearch.skipReason.indexerDisabled": "L'indexeur est désactivé",
  "indexerSearch.skipReason.temporarilyDisabled": "Désactivé temporairement",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Désactivé temporairement jusqu'à {{time}}",
  "indexerSearch.skipReason.backedOff": "En pause après des échecs récents",
  "indexerSearch.skipReason.backedOffUntil": "En pause jusqu'à {{time}}",
  "indexerSearch.skipReason.noTextSearch":
    "Ne prend pas en charge la recherche textuelle",
  "indexerSearch.skipReason.queryBudget": "Budget de requêtes dépassé",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Budget de requêtes dépassé jusqu'à {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Budget de requêtes dépassé, peut être interrogé à nouveau dans {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Recherche partielle : son budget de requêtes a arrêté les requêtes restantes. Les résultats des requêtes envoyées sont conservés.",
  "indexerSearch.caps.fresh": "Capacités issues d'un instantané en cache",
  "indexerSearch.caps.managed": "Capacités issues de l'indexeur géré",
  "indexerSearch.caps.refreshed": "Capacités actualisées",
  "indexerSearch.caps.stale": "Utilisation des capacités précédentes",
  "indexerSearch.caps.permissive":
    "Capacités inconnues ; tentative de la recherche demandée",
  "indexerSearch.caps.provider": "Capacités déclarées par le fournisseur",
  "indexerSearch.caps.unknown": "Source des capacités indisponible",
  "indexerSearch.caps.refreshFailed": "Échec de l'actualisation des capacités",
  "indexerSearch.caps.refreshDeferred": "Actualisation des capacités différée",
  "indexerSearch.caps.refreshUnavailable":
    "Actualisation des capacités indisponible",
  "indexerSearch.caps.retryAfter":
    "Délai de nouvelle tentative du fournisseur : {{seconds}} secondes",
  "indexerSearch.health.retryFailed": "Relancer les échecs",
  "indexerSearch.refine.title": "Affiner",
  "indexerSearch.refine.reset": "Réinitialiser",
  "indexerSearch.facet.protocol": "Protocole",
  "indexerSearch.facet.resolution": "Résolution",
  "indexerSearch.facet.source": "Source",
  "indexerSearch.facet.videoCodec": "Codec vidéo",
  "indexerSearch.facet.audioCodec": "Codec audio",
  "indexerSearch.facet.audioChannels": "Canaux audio",
  "indexerSearch.facet.audio": "Audio et HDR",
  "indexerSearch.facet.flags": "Indicateurs",
  "indexerSearch.facet.indexer": "Indexeur",
  "indexerSearch.facet.size": "Taille",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "Envoi ×{{factor}}",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} Gio",
  "indexerSearch.results.matched": "{{count}} affichées",
  "indexerSearch.sort.label": "Tri",
  "indexerSearch.column.release": "Release",
  "indexerSearch.column.indexer": "Indexeur",
  "indexerSearch.column.size": "Taille",
  "indexerSearch.column.age": "Âge",
  "indexerSearch.column.peers": "Pairs",
  "indexerSearch.row.select": "Sélectionner la release",
  "indexerSearch.row.grab": "Capturer",
  "indexerSearch.row.download": "Télécharger le fichier",
  "indexerSearch.download.unavailable":
    "Cette version est un lien magnet et n'a aucun fichier à télécharger",
  "indexerSearch.row.expand": "Afficher les détails",
  "indexerSearch.row.collapse": "Masquer les détails",
  "indexerSearch.row.grabs": "{{count}} captures",
  "indexerSearch.row.swarm":
    "{{seeders}} seeders · {{leechers}} leechers · {{peers}} pairs",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Détail de la release",
  "indexerSearch.detail.publishDate": "Publiée",
  "indexerSearch.detail.releaseGroup": "Groupe de release",
  "indexerSearch.detail.openOnIndexer": "Ouvrir sur l'indexeur",
  "indexerSearch.detail.notAvailable": "Non communiqué",
  "indexerSearch.detail.leechers": "Leechers",
  "indexerSearch.detail.volumeFactors": "Facteur de téléchargement / d'envoi",
  "indexerSearch.detail.minimumSeedRatio": "Ratio de partage minimal",
  "indexerSearch.detail.minimumSeedTime": "Durée de partage minimale",
  "indexerSearch.age.hours": "{{count}} h",
  "indexerSearch.age.days": "{{count}} j",
  "indexerSearch.age.months": "{{count}} mo",
  "indexerSearch.age.years": "{{count}} a",
  "indexerSearch.footer.selected": "{{count}} sélectionnées",
  "indexerSearch.footer.grabSelected": "Capturer la sélection",
  "indexerSearch.footer.downloadSelected": "Télécharger {{count}}",
  "indexerSearch.empty.prompt":
    "Saisissez une requête et interrogez vos indexeurs.",
  "indexerSearch.empty.searching": "Recherche sur les indexeurs…",
  "indexerSearch.empty.noResults": "Aucune release correspondante.",
  "grabDialog.title.one": "Récupérer la release",
  "grabDialog.title.many": "Récupérer {{count}} releases",
  "grabDialog.summary.mix": "MIX",
  "grabDialog.summary.mixed": "{{count}} releases sélectionnées",
  "grabDialog.assign.label": "Affecter à un titre",
  "grabDialog.assign.placeholder": "Rechercher un titre de la bibliothèque…",
  "grabDialog.assign.count": "{{shown}} sur {{total}} titres",
  "grabDialog.assign.loading": "Recherche des titres…",
  "grabDialog.assign.empty": "Aucun titre de la bibliothèque ne correspond.",
  "grabDialog.gap.missing": "{{count}} manquants",
  "grabDialog.gap.complete": "Complet",
  "grabDialog.gap.wanted": "Souhaité",
  "grabDialog.season": "Saison",
  "grabDialog.episode": "Épisode",
  "grabDialog.episodic.help":
    "Laissez les deux champs vides et Scryer lira la saison et l'épisode dans le nom de la release.",
  "grabDialog.episodic.incomplete":
    "Renseignez la saison et l'épisode ensemble, ou laissez les deux vides.",
  "grabDialog.assign.suggested": "Titres suggérés",
  "grabDialog.routing.loading": "Résolution des clients de téléchargement…",
  "grabDialog.routing.single": "1 release",
  "grabDialog.routing.group": "{{count}} releases",
  "grabDialog.category": "Catégorie",
  "grabDialog.category.default": "Valeur par défaut du client",
  "grabDialog.footer.partial": "{{count}} envoyées",
  "grabDialog.cta.grab": "Récupérer",
  "grabDialog.client": "Client de téléchargement",
  "grabDialog.client.placeholder": "Choisir un client de téléchargement",
  "grabDialog.client.none": "Aucun client de téléchargement n'est activé.",
  "grabDialog.option.replace":
    "Remplacer le fichier existant par cette release",
  "grabDialog.option.acknowledge":
    "Je comprends que cette release est rejetée par {{codes}}",
  "grabDialog.conflict": "{{name}} a déjà un téléchargement en cours.",
  "grabDialog.status.unlinked": "{{name}} envoyée à {{client}}",
  "grabDialog.status.failed": "{{name}} : {{reason}}",
  "grabDialog.error.expired":
    "Cette release ne fait plus partie d'une recherche active. Relancez la recherche.",
  "grabDialog.error.additionalScope":
    "{{name}} couvre plus d'un épisode et ne peut donc pas être mis en file comme fichier supplémentaire. Seuls un film ou un épisode unique le peuvent.",

  // ── Règles de demandes ──────────────────────────────────────────────
  "settings.requestRules": "Règles de demandes",
  "settings.noRequestRulesFound": "Aucune règle de demande pour l'instant.",
  "settings.requestRulesDefault":
    "Sans règle activée, les demandes des membres disposant de la validation automatique sont approuvées et toutes les autres attendent un examen.",
  "settings.requestRuleEnabledUpdated": "{{name}} mis à jour.",
  "settings.requestRuleRequesterFieldsHint":
    "Cette règle lit des champs du demandeur et nécessite la permission Gérer les permissions pour être enregistrée.",
  "settings.requestRuleLibraries": "Bibliothèques",
  "settings.requestRuleLibrariesAll": "Toutes les bibliothèques",
  "settings.requestRuleLibrariesHelp":
    "Laissez toutes les cases décochées pour appliquer cette règle aux demandes de toutes les bibliothèques.",
  "settings.requestRuleCopy": "Copier la règle",
  "settings.requestRuleCreate": "Créer la règle",
  "settings.requestRuleUpdate": "Mettre à jour la règle",
  "settings.requestRuleCreateNew": "Nouvelle règle de demande",
  "settings.requestRuleCreated":
    "Règle de demande créée. Elle est désactivée tant que vous ne l'armez pas.",
  "settings.requestRuleUpdated": "Règle de demande mise à jour.",
  "settings.requestRuleDeleted": "Règle de demande {{name}} supprimée.",
  "settings.requestRuleDeleting":
    "Supprimer la règle de demande {{name}} ? Les décisions consignées sont conservées.",
  "settings.requestRuleValidationRequired":
    "Une règle de demande a besoin d'un nom et d'un filtre.",
  "settings.requestRuleConfirmDiscardTitle":
    "Abandonner les modifications non enregistrées ?",
  "settings.requestRuleConfirmDiscardDescription":
    "Le filtre présent dans l'éditeur n'a pas été enregistré. Continuer le remplace.",
  "settings.requestPreviewTitle": "Essayer cette règle sur une demande",
  "settings.requestPreviewSubtitle":
    "Exécute un filtre sur une demande que vous décrivez. Rien n'est envoyé et rien n'est consigné.",
  "settings.requestPreviewRuleSelect": "Règle",
  "settings.requestPreviewRuleSelectPlaceholder": "Choisir une règle",
  "settings.requestPreviewUser": "Demandeur",
  "settings.requestPreviewUserPlaceholder": "Choisir un compte",
  "settings.requestPreviewLibrary": "Bibliothèque",
  "settings.requestPreviewLibraryPlaceholder": "Choisir une bibliothèque",
  "settings.requestPreviewProfile": "Profil de qualité",
  "settings.requestPreviewProfilePlaceholder": "Choisir un profil",
  "settings.requestPreviewMonitor": "Suivi",
  "settings.requestPreviewLease": "Conserver pendant",
  "settings.requestPreviewLeaseDays": "Jours",
  "settings.requestPreviewMedia": "Média",
  "settings.requestPreviewMediaPlaceholder": "Rechercher un titre",
  "settings.requestPreviewMediaSelected": "Utilise {{title}}.",
  "settings.requestPreviewRun": "Lancer l'aperçu",
  "settings.requestPreviewRunning": "En cours…",
  "settings.requestPreviewMetadataPartial": "Métadonnées incomplètes",
  "settings.requestPreviewShowInput": "Afficher l'entrée vue par le filtre",
  "settings.requestPreviewHideInput": "Masquer l'entrée",
  "settings.requestPreviewInputUnavailable":
    "Le document d'entrée n'a pas pu être relu.",
  "settings.requestPreviewUndefinedTags":
    "Définissez-les dans Paramètres › Étiquettes avant de pouvoir les appliquer.",
  "settings.requestDecisionsTitle": "Décisions récentes",
  "settings.requestNavRules": "Règles",
  "settings.requestNavTry": "Essayer une demande",
  "settings.requestNavDecisions": "Décisions",
  "settings.requestDecisionsOutcomeFilter": "Issue",
  "settings.requestDecisionsOutcomeAll": "Toute issue",
  "settings.requestDecisionsColTime": "Évaluée",
  "settings.requestDecisionsColOutcome": "Issue",
  "settings.requestDecisionsColVotes": "Votes",
  "settings.requestDecisionsColReasons": "Motifs",
  "settings.requestDecisionsEmpty": "Aucune décision consignée pour l'instant.",
  "settings.requestDecisionsPolicySaid": "Les règles ont dit {{outcome}}.",
  "settings.requestDecisionNoVotes": "Aucune règle n'a voté.",
  "settings.requestDecisionOtherRules": "Autres règles évaluées : {{count}}",
  "settings.requestDecisionHeld": "retenue",
  "settings.requestTemplateGallery": "Règles de départ",
  "settings.requestTemplateGalleryTagNote":
    "Un modèle qui émet une étiquette nécessite que cette étiquette soit définie dans Paramètres › Étiquettes ; les étiquettes non définies sont ignorées lorsqu'une demande est décidée.",
  "settings.requestTemplateApply": "Charger dans l'éditeur",
  "settings.requestTemplatePersonTargetedBadge": "Nomme des personnes",
  "settings.requestTemplateNamedRequestersTitle":
    "Demandeurs nommés, médias tout public",
  "settings.requestTemplateNamedRequestersDescription":
    "Approuve les demandes de trois personnes nommées lorsque la classification est tout public, et étiquette les plus familiaux d'entre eux. Les noms sont des exemples : utilisez le sélecteur de compte pour les remplacer avant d'enregistrer.",
  "settings.requestTemplateShortLeaseTitle": "Baux courts d'une personne",
  "settings.requestTemplateShortLeaseDescription":
    "Approuve les demandes d'une personne nommée lorsqu'elle demande à garder le média deux semaines ou moins. Une demande de conservation permanente ne comporte pas de nombre de jours ; elle n'est donc pas approuvée ici.",
  "settings.requestTemplateLowResolutionTitle": "Demandes en basse résolution",
  "settings.requestTemplateLowResolutionDescription":
    "Approuve les demandes d'une personne nommée lorsque le profil de qualité choisi plafonne à 720p ou moins.",
  "settings.requestTemplateDenyAdultTitle": "Refuser le contenu pour adultes",
  "settings.requestTemplateDenyAdultDescription":
    "Refuse toute demande de média que les métadonnées marquent comme pour adultes, et en enregistre la raison. Ne nomme personne ; s'applique donc à tous les demandeurs.",
  "settings.requestTemplateMonthlyQuotaTitle": "Quota mensuel d'approbations",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Envoie une demande en examen dès que le demandeur a obtenu cinq approbations au cours des trente derniers jours. Ne refuse jamais ; demande à une personne de regarder.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Retenir les demandes de liste des membres en politique d'approbation",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Envoie une demande de liste en examen lorsque le propriétaire de la liste est soumis à la politique de liste « Approbation ». Les demandes manuelles ne sont pas touchées.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Refuser les demandes de liste personnelle au-delà de 1080p",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Refuse une demande issue de la liste personnelle d'un membre lorsque son profil de qualité dépasse 1080p. Les listes publiques et les demandes manuelles ne sont pas touchées.",
  "settings.refReqTitle": "Référence des entrées des demandes",
  "settings.refReqIntro":
    "Une règle de demande lit un document décrivant la demande, la personne qui l'a faite, la bibliothèque visée et ce que Scryer sait du média. Les données sont des valeurs simples. Une donnée que Scryer n'a pas pu observer est simplement absente, et une règle qui lit une donnée absente retient la demande pour une personne au lieu de deviner — vous n'avez jamais à écrire cette protection vous-même.",
  "settings.refReqOutputTitle": "Ce que définit une règle de demande",
  "settings.refReqOutputIntro":
    "Une règle doit définir un vote, une valeur qui façonne l'approbation, ou add_tags ; une règle qui n'en définit aucun est refusée à l'enregistrement. Les têtes avec valeur prennent des littéraux simples avec :=.",
  "settings.refReqOutputApprove":
    "approve — la demande peut être accordée sans qu'une personne la voie.",
  "settings.refReqOutputDeny":
    "deny — la demande est refusée. Entre les règles, un refus l'emporte sur tous les autres votes ; au sein d'une règle, manual l'emporte sur deny.",
  "settings.refReqOutputManual":
    "manual — la demande est confiée à une personne, sauf si une autre règle la refuse. Une règle en erreur ou retenue compte comme manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — étiquettes pour le titre, appliquées uniquement en cas d\'approbation.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" — approuver avec ce profil de qualité au lieu de celui demandé.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — approuver avec ce bail. 0 conserve le titre indéfiniment ; sinon de 1 à 3650 jours.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — approuver avec cette surveillance : MONITORED ou UNMONITORED pour les films ; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS ou NONE pour les séries et les anime.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — approuver en ne surveillant que ces saisons, pour les séries et les anime. Remplace la surveillance demandée et ne peut pas être combiné avec set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] et set_preferred_audio_languages := ["jpn", "eng"] — remplacent les listes de langues audio demandées.',
  "settings.refReqOutputNotify": 'notify := "…" — envoyer cette notification.',
  "settings.refReqOutputShapingOutcome":
    "Une demande approuvée automatiquement reçoit ces valeurs. Une demande mise en attente d'examen les présente à l'approbateur comme suggestions, et une demande refusée ne les mentionne que dans sa trace. Lorsque deux règles définissent des valeurs différentes pour la même chose, la demande est mise en attente d'examen.",
  "settings.refReqOutputNoSchedule":
    "Les règles de demande n'ont pas de planification : elles s'exécutent à chaque demande et lors de la vérification préalable du demandeur.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — codes stables présentés au demandeur.',
  "settings.refReqOutputNoPackage":
    "N'écrivez ni ligne package ni ligne import. Scryer génère les deux et les retire lorsqu'il transmet le filtre à cet éditeur.",
  "search.keepFor": "Conserver pendant",
  "search.keepForForever": "Pour toujours",
  "search.keepForDays": "{{count}} jours",
  "search.keepForCustom": "Un nombre de jours…",
  "search.keepForCustomLabel": "Jours de conservation",
  "search.keepForHelp":
    "Combien de temps Scryer conserve ce média pour vous. Une fois le délai écoulé, une règle de cycle de vie peut le supprimer ; « pour toujours » n'expire jamais.",
  "requests.preflightAutoApprove":
    "Cette demande sera approuvée automatiquement",
  "requests.preflightManualReview": "Cette demande nécessite une approbation",
  "requests.preflightDeny": "Cette demande serait refusée : {{reasons}}",
  "requests.preflightTags": "Elle recevra les étiquettes {{tags}}.",
  "requests.shapingTitle": "Une approbation serait modifiée en",
  "requests.shapingSetBy": "défini par {{rule}}",
  "requests.shapingConflict":
    "{{head}} : les règles définissent des valeurs différentes, une personne décide donc",
  "requests.shapingSuggested": "Suggéré par la règle {{rule}}",
  "requests.shapingLeaseDays": "{{count}} jours",
  "requests.shapingSeasons": "Saisons {{seasons}}",
  "requests.fallbackShapingConflict":
    "Des règles définissent des valeurs différentes pour la même chose ; une personne décide donc.",
  "requests.fallbackShapingInvalid":
    "Les règles approuveraient, mais une valeur qu'elles définissent ne peut pas s'appliquer à cette demande ; une personne décide donc.",
  "requests.fallbackReportConflict":
    "Les règles de signalement ne sont pas d'accord sur ce signalement ; une personne décide donc.",
  "settings.refReqSectionReport":
    "— Le signalement de fichier défectueux sur lequel statue une règle de signalement ; absent pour une demande de média",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality ou other",
  "settings.refReqReportRemediation":
    "Ce que l'auteur du signalement a demandé : mark_bad ou recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed lorsque le fichier provient d'une récupération connue, sinon unknown",
  "settings.refReqReportHasDetails":
    "Indique si l'auteur du signalement a décrit le problème",
  "settings.refReqReportTitleId": "Le titre du fichier signalé",
  "settings.refReqReportMediaFileId":
    "Le fichier signalé ; les chemins ne sont pas exposés",
  "settings.refReqReportAffectedEpisodeIds":
    "Épisodes contenus dans le fichier signalé",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Liens série-film desservis par le fichier signalé",
  "settings.refReqSectionReportFacts":
    "— Ce que Scryer sait de l'auteur du signalement et du média",
  "settings.refReqSectionReportObservations":
    "— Indique si chaque donnée du signalement est connue",
  "settings.refReqReportFactsReporterRequestedMedia":
    "Vrai lorsqu'une demande approuvée de l'auteur du signalement a créé le titre et couvrait le média signalé",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "La valeur de la donnée lorsqu'elle est connue",
  "settings.requestPreviewReportReview":
    "Envoyer cet exemple de signalement le laisserait en attente d'examen.",
  "settings.requestPreviewReportReject":
    "Envoyer cet exemple de signalement le rejetterait.",
  "settings.requestPreviewReportMarkBad":
    "Envoyer cet exemple de signalement marquerait le fichier comme défectueux. Une suppression et une recherche demandées attendraient toujours un opérateur.",
  "requests.preflightReason": "Motif : {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer n'a pas pu lire toutes les informations sur ce titre ; une personne décidera donc.",
  "requests.leaseForever": "Conservé indéfiniment",
  "requests.leaseRequested": "{{count}} jours demandés",
  "requests.leaseDormant":
    "{{count}} jours à partir de la première importation",
  "requests.leaseActive": "Conservé jusqu'au {{date}}",
  "requests.leaseExpired": "Bail expiré",
  "requests.leaseReleased": "Bail libéré",
  "requests.decisionTitle": "Comment cela a été décidé",
  "requests.decisionPolicySaid":
    "Les règles ont indiqué {{outcome}} ; autre chose a décidé de la demande.",
  "requests.decisionVotes": "Votes des règles",
  "requests.decisionNothingToShow":
    "Aucune règle ne s'est prononcée sur cette demande.",
  "requests.decisionOutcomeAutoApprove": "Approuvée par une règle",
  "requests.decisionOutcomeManualReview": "Envoyée en examen",
  "requests.decisionOutcomeDeny": "Refusée par une règle",
  "requests.denyReason": "Refusée pour le motif suivant : {{reasons}}",
  "requests.policyTagsLabel": "Recevrait les étiquettes",
  "requests.voteApprove": "approuver",
  "requests.voteDeny": "refuser",
  "requests.voteManual": "examen",
  "requests.voteAbstain": "sans avis",
  "requests.voteNone": "aucun vote",
  "requests.voteFailed": "échec de l'exécution",
  "requests.fallbackRuleManual":
    "Une règle a demandé qu'une personne examine ceci.",
  "requests.fallbackHeld":
    "Une règle n'a pas pu décider, car une donnée qu'elle lit était inconnue.",
  "requests.fallbackError":
    "L'exécution d'une règle a échoué ; la demande a donc été confiée à une personne.",
  "requests.fallbackErrorRules":
    "L'exécution de {{rules}} a échoué ; la demande a donc été confiée à une personne.",
  "requests.fallbackNoRuleMatched":
    "Aucune règle ne correspond à cette demande.",
  "requests.fallbackLibraryPermission":
    "Approuvée par la permission « Approuver automatiquement les demandes » du demandeur.",
  "requests.approvedLease": "Conserver pendant",
  "requests.approvedLeaseKeepForever": "Indéfiniment, comme demandé",
  "requests.approvedLeaseKeepRequested": "{{count}} jours, comme demandé",
  "requests.approvedAudioLanguages": "Langues audio",
  "requests.approvedTags": "Étiquettes",
  "requests.approvedTagsHelp":
    "Appliquées au titre lors de l'approbation. Préremplies avec ce que les règles ont émis ; ajoutez ou retirez toute étiquette définie par un administrateur dans Paramètres > Étiquettes.",
  "requests.approvedTagsNone": "Aucune étiquette ne sera appliquée.",
  "requests.claimsShow": "Rétention",
  "requests.claimsHide": "Masquer la rétention",
  "requests.claimsEmpty": "Rien ne retient ce titre.",
  "requests.claimExpiresAt": "Retenu jusqu'au {{date}}",
  "requests.claimDurationDays":
    "{{count}} jours, à partir de la première importation",
  "requests.claimReleasedReason": "Libéré : {{reason}}",
  "requests.claimStateDormant": "En attente d'importation",
  "requests.claimStateActive": "Rétention en cours",
  "requests.claimStateExpired": "Expiré",
  "requests.claimStateReleased": "Libéré",
  "requests.claimStateConverted": "Remplacé",
  "requests.claimExtend": "Prolonger",
  "requests.claimExtendTitle": "Prolonger cette rétention",
  "requests.claimExtendUntil": "Retenir jusqu'au",
  "requests.claimMakePermanent": "Conserver définitivement",
  "requests.claimRelease": "Libérer",
  "requests.claimReleaseTitle": "Libérer cette rétention",
  "requests.claimReleaseReason": "Motif",
  "requests.claimReleaseReasonPlaceholder":
    "Pourquoi cette rétention est levée",
  "requests.claimReleaseReasonHelp":
    "Un motif est obligatoire ; il est enregistré avec la rétention.",
  "status.requestApprovedClaimFailed":
    "{{name}} approuvé, mais rien ne le retient : {{error}}",
  "status.claimExtended": "Rétention prolongée.",
  "status.claimMadePermanent":
    "Le titre est désormais conservé définitivement.",
  "status.claimReleased": "Rétention libérée.",
  "settings.refReqSectionInput": "— La demande en cours de décision",
  "settings.refReqInputSchemaVersion":
    "Version de la forme de ce document ; elle ne change que lorsque des champs sont ajoutés",
  "settings.refReqInputEvaluationTime":
    "Horodatage RFC3339 de l'évaluation de la demande",
  "settings.refReqSectionNow":
    "— L'horloge au moment de l'évaluation, pour les règles qui dépendent du moment d'arrivée d'une demande",
  "settings.refReqNowWeekday":
    "Jour de la semaine en UTC, en minuscules et en anglais (monday … sunday)",
  "settings.refReqNowHourUtc": "Heure de la journée en UTC, de 0 à 23",
  "settings.refReqSectionRequester":
    "— La personne qui a fait la demande. Un filtre qui lit l'un de ces champs nécessite le droit de gérer les permissions pour être enregistré",
  "settings.refReqRequesterUserId": "Identifiant du compte demandeur",
  "settings.refReqRequesterUsername": "Nom d'utilisateur du compte demandeur",
  "settings.refReqRequesterAccountKind":
    "Mode de création du compte : local, ou external_auto_provisioned pour un compte créé lors de la première connexion via un fournisseur d'identité",
  "settings.refReqRequesterAppPermissions":
    "Permissions globales de l'application détenues par le compte",
  "settings.refReqRequesterLibraryPermissions":
    "Permissions détenues par le compte sur la bibliothèque visée par la demande",
  "settings.refReqRequesterLinkedProviders":
    "Fournisseurs de serveur multimédia et d'identité liés au compte",
  "settings.refReqRequesterCreatedAt":
    "Date de création du compte ; absente pour un compte créé avant que Scryer ne l'enregistre",
  "settings.refReqRequesterLastLoginAt":
    "Date de la dernière connexion du compte ; absente lorsque Scryer n'a aucune trace de connexion",
  "settings.refReqRequesterAccountAgeDays":
    "Nombre de jours entiers depuis la création du compte ; absent lorsque la date de création l'est",
  "settings.refReqSectionLibrary": "— La bibliothèque visée par la demande",
  "settings.refReqLibraryId": "Identifiant de la bibliothèque",
  "settings.refReqLibraryName": "Nom de la bibliothèque",
  "settings.refReqLibraryFacet":
    "Type de média de la bibliothèque (movie, series ou anime)",
  "settings.refReqLibraryIsDefault":
    "Vrai lorsqu'il s'agit de la bibliothèque par défaut de ce type",
  "settings.refReqSectionRequest": "— Ce qui a été demandé",
  "settings.refReqRequestOrigin":
    "Origine de la demande : manual, public_list ou personal_list",
  "settings.refReqRequestTitle":
    "Titre tel qu'il était au moment de la demande",
  "settings.refReqRequestYear":
    "Année de sortie, si le fournisseur en connaissait une",
  "settings.refReqRequestExternalIds":
    "Identifiants des fournisseurs ; voir input.request.external_ids ci-dessous",
  "settings.refReqRequestQualityProfileId":
    "Identifiant du profil de qualité choisi par le demandeur",
  "settings.refReqRequestQualityProfileName": "Nom de ce profil",
  "settings.refReqRequestMonitorType":
    "Surveillance demandée par le demandeur, en minuscules, sans espaces, tirets ni traits de soulignement (par exemple allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "Nombre de saisons nommées par une sélection de surveillance avancée",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Numéros de saison nommés par une sélection de surveillance avancée, du plus petit au plus grand ; null en l'absence de sélection",
  "settings.refReqRequestLeaseForever":
    "Vrai lorsque le demandeur a demandé à conserver le média indéfiniment",
  "settings.refReqRequestLeaseDays":
    "Nombre de jours pendant lesquels le demandeur a demandé à le conserver ; null lorsqu'il a demandé une conservation indéfinie",
  "settings.refReqRequestRequiredAudioLanguages":
    "Langues audio que le titre doit avoir selon le demandeur. null laisse le choix à la bibliothèque ; une liste vide ne demande aucune exigence",
  "settings.refReqRequestPreferredAudioLanguages":
    "Langues audio préférées par le demandeur, dans l'ordre. null laisse le choix à la bibliothèque",
  "settings.refReqRequestList":
    "La liste qui a soumis la demande ; voir input.request.list ci-dessous. Absent pour une demande manuelle",
  "settings.refReqSectionExternalIds":
    "— Identifiants des fournisseurs dans input.request.external_ids",
  "settings.refReqSectionRequestList":
    "— La liste à l'origine d'une demande de liste, dans input.request.list. Absent pour une demande manuelle et lorsque la liste n'a pas pu être lue",
  "settings.refReqRequestListSubscriptionId": "Identifiant de la liste",
  "settings.refReqRequestListName":
    "Nom de la liste ; absent pour une liste personnelle, qui n'est jamais nommée",
  "settings.refReqRequestListScope": "public ou personal",
  "settings.refReqRequestListMode":
    "Ce que fait la liste de ses éléments : add, hold, request ou discover",
  "settings.refReqRequestListProvider": "Le fournisseur de la liste",
  "settings.refReqRequestListOwnerIsRequester":
    "Vrai lorsque le propriétaire de la liste est le demandeur",
  "settings.refReqRequestListOwnerListPolicy":
    "La politique de liste du propriétaire : auto, approval ou none ; approval lorsqu'aucune n'est enregistrée",
  "settings.refReqRequestListRank":
    "Le rang de l'élément dans la liste ; absent lorsque la liste ne le classe pas",
  "settings.refReqRequestListIsWatchlist":
    "Vrai lorsque la liste est la liste « à regarder plus tard » du propriétaire sur un compte lié",
  "settings.refReqRequestListSourceType":
    "Le type de liste chez le fournisseur, en minuscules (par exemple watchlist, plantowatch ou list)",
  "settings.refReqExternalIdsTmdb":
    "Identifiant TMDB, si le fournisseur en avait un",
  "settings.refReqExternalIdsImdb":
    "Identifiant IMDb, si le fournisseur en avait un",
  "settings.refReqExternalIdsTvdb":
    "Identifiant TVDB, si le fournisseur en avait un",
  "settings.refReqSectionFacts":
    "— Ce que Scryer sait du média et de l'historique de ce demandeur. Une donnée que Scryer n'a pas pu observer est absente, et la lecture d'une donnée absente retient la demande pour une personne",
  "settings.refReqFactsAgeRating": "Âge minimal impliqué par la classification",
  "settings.refReqFactsCertifications":
    "Toutes les classifications présentes dans les métadonnées ; voir input.facts.certifications[] ci-dessous",
  "settings.refReqFactsCertificationLabel":
    "Libellé de classification américaine (par exemple G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "Ce libellé sous forme de nombre, du plus bas au plus haut, pour que les règles puissent comparer plutôt que lister des libellés",
  "settings.refReqFactsCommonsenseRecommended":
    "Indique si Common Sense Media recommande le titre pour sa tranche d'âge",
  "settings.refReqFactsGenres": "Noms de genres du titre",
  "settings.refReqFactsCanonicalTagKeys":
    "Clés d'étiquettes canoniques Scryer du titre",
  "settings.refReqFactsThemes": "Noms de thèmes du titre",
  "settings.refReqFactsIsAdult":
    "Indique si les métadonnées marquent le titre comme pour adultes",
  "settings.refReqFactsRating": "Note combinée des métadonnées",
  "settings.refReqFactsRatingsBySource":
    "Les mêmes notes, indexées par la source qui les a fournies",
  "settings.refReqFactsTmdbVoteAverage": "Vote moyen sur TMDB",
  "settings.refReqFactsTmdbVoteCount":
    "Nombre de votes composant cette moyenne",
  "settings.refReqFactsPopularity": "Score de popularité du fournisseur",
  "settings.refReqFactsRuntimeMinutes": "Durée en minutes",
  "settings.refReqFactsOriginalLanguage": "Code de la langue d'origine",
  "settings.refReqFactsCountry": "Pays d'origine",
  "settings.refReqFactsNetwork": "Chaîne qui l'a diffusé",
  "settings.refReqFactsStudio": "Studio qui l'a produit",
  "settings.refReqFactsContentStatus":
    "Statut du contenu chez le fournisseur (par exemple Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Date de sortie, pour les films",
  "settings.refReqFactsFirstAired":
    "Date de première diffusion, pour les séries",
  "settings.refReqFactsReleaseAgeDays":
    "Nombre de jours écoulés depuis la sortie ou la première diffusion",
  "settings.refReqFactsAwardCount":
    "Nombre de récompenses enregistrées dans les métadonnées",
  "settings.refReqFactsQualityProfileTiers":
    "Noms des niveaux du profil de qualité choisi par le demandeur",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Résolution verticale la plus élevée autorisée par ce profil, en pixels",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Indique si ce profil continue les mises à niveau après une première récupération",
  "settings.refReqFactsExistsInLibraryIds":
    "Bibliothèques qui contiennent déjà ce titre",
  "settings.refReqFactsPreviousRequestCount":
    "Nombre de fois où ce titre a déjà été demandé par quiconque",
  "settings.refReqFactsPreviouslyDenied":
    "Indique si l'une de ces demandes antérieures a été refusée",
  "settings.refReqFactsPreviouslyApproved":
    "Indique si l'une de ces demandes antérieures a été approuvée",
  "settings.refReqFactsPendingRequestCount":
    "Nombre de demandes de ce demandeur encore en attente",
  "settings.refReqFactsApprovedLast30d":
    "Nombre de demandes de ce demandeur approuvées au cours des trente derniers jours",
  "settings.refReqFactsDeniedLast30d":
    "Nombre de demandes refusées au cours des trente derniers jours",
  "settings.refReqFactsTotalApproved":
    "Nombre total de demandes de ce demandeur approuvées",
  "settings.refReqFactsActiveLeaseCount":
    "Nombre de titres sur lesquels ce demandeur détient actuellement un bail",
  "settings.refReqFactsDaysSinceLastRequest":
    "Nombre de jours depuis la dernière demande de ce demandeur",
  "settings.refReqFactsLibraryTitleCount":
    "Nombre de titres de la bibliothèque visée",
  "settings.refReqFactsSeasonCount":
    "Nombre de saisons de la série, pour les séries",
  "settings.refReqFactsEpisodeCount":
    "Nombre d'épisodes réguliers de la série, pour les séries",
  "settings.refReqFactsAiredEpisodeCount":
    "Nombre de ces épisodes diffusés au jour de l'évaluation",
  "settings.refReqFactsUnairedEpisodeCount":
    "Nombre de ces épisodes pas encore diffusés",
  "settings.refReqFactsNextEpisodeAirDate":
    "Date de diffusion du prochain épisode",
  "settings.refReqFactsTheatricalReleaseDate":
    "Date de sortie en salles, pour les films",
  "settings.refReqFactsDigitalReleaseDate":
    "Date de sortie numérique, pour les films",
  "settings.refReqFactsPhysicalReleaseDate":
    "Date de sortie physique (disque), pour les films",
  "settings.refReqFactsHomeReleaseAvailable":
    "Indique si le film est sorti en numérique ou sur disque",
  "settings.refReqFactsDaysUntilRelease":
    "Nombre de jours avant la première sortie du film",
  "settings.refReqFactsOtherRequesterCount":
    "Nombre d'autres membres ayant demandé ce titre",
  "settings.refReqFactsPendingByOtherRequester":
    "Indique si la demande d'un autre membre pour ce titre est en attente",
  "settings.refReqFactsOnRequesterWatchlist":
    "Indique si le titre est dans la liste à regarder du demandeur",
  "settings.refReqFactsRequesterWatchlistDays":
    "Depuis combien de temps le titre est dans la liste à regarder du demandeur",
  "settings.refReqFactsListExcluded":
    "Indique si une exclusion de liste couvre ce titre",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "Nombre de titres ajoutés à la bibliothèque visée par les demandes de ce demandeur",
  "settings.refReqFactsStorageRootId":
    "Le dossier racine dans lequel le titre serait stocké",
  "settings.refReqFactsStorageAvailableBytes":
    "Espace libre sur cette racine, en octets",
  "settings.refReqFactsStorageTotalBytes":
    "Taille totale du système de fichiers de cette racine, en octets",
  "settings.refReqFactsStorageAvailablePercent":
    "Espace libre sur cette racine, en pourcentage",
  "settings.refReqSectionCertifications":
    "— Une entrée par classification dans input.facts.certifications",
  "settings.refReqCertCountry": "Pays qui a délivré la classification",
  "settings.refReqCertValue": "La classification elle-même (par exemple PG-13)",
  "settings.refReqCertSource": "Provenance de la classification",
  "settings.refReqSectionObservations":
    "— Les mêmes données sous forme d'enveloppes complètes, pour les règles qui doivent distinguer absent d'inconnu ou lire le motif. Lire une donnée ici la soustrait à la retenue automatique : vous prenez la responsabilité de la réponse à trois valeurs.",
  "settings.refReqObsStatus":
    "known, absent ou unknown. absent signifie que la source a répondu et qu'il n'y a aucune valeur ; unknown signifie que Scryer n'a pas pu le savoir. Testez-le avant de lire value — une donnée inconnue n'est jamais convertie en false, 0 ou chaîne vide.",
  "settings.refReqObsObservedAt":
    "Moment où la valeur a été observée, si la source a enregistré une heure",
  "settings.refReqObsReason":
    "Code machine stable expliquant pourquoi la donnée est inconnue, ou pourquoi une donnée absente n'a pas de valeur",
  "settings.refReqSectionObsCertifications":
    "— Une entrée par classification dans input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Âge minimal impliqué par la classification ; absent avec le motif no_age_rating lorsque les métadonnées n'en indiquent aucun",
  "settings.refReqFactsCertificationsValue":
    "Une entrée par classification ; voir input.observations.certifications.value[] ci-dessous",
  "settings.refReqFactsCertificationLabelValue":
    "Le libellé de classification américaine ; absent lorsque les métadonnées ne comportent aucune classification américaine",
  "settings.refReqFactsCertificationRankValue":
    "Ce libellé sous forme de nombre, du plus bas au plus haut ; absent lorsque Scryer ne classe pas ce libellé",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "Vrai lorsque Common Sense Media recommande le titre pour sa tranche d'âge",
  "settings.refReqFactsGenresValue":
    "Noms de genres, dédoublonnés ; une liste vide lorsque les métadonnées n'en nomment aucun",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Clés d'étiquettes canoniques, dédoublonnées",
  "settings.refReqFactsThemesValue": "Noms de thèmes, dédoublonnés",
  "settings.refReqFactsIsAdultValue":
    "Vrai lorsque les métadonnées marquent le titre comme pour adultes",
  "settings.refReqFactsRatingValue": "La note combinée sous forme de nombre",
  "settings.refReqFactsRatingsBySourceValue":
    "Un objet indexé par nom de source, chaque valeur étant la note de cette source",
  "settings.refReqFactsTmdbVoteAverageValue":
    "Vote moyen sur TMDB sous forme de nombre",
  "settings.refReqFactsTmdbVoteCountValue":
    "Nombre de votes composant cette moyenne",
  "settings.refReqFactsPopularityValue":
    "Le score de popularité sous forme de nombre",
  "settings.refReqFactsRuntimeMinutesValue": "Durée en minutes entières",
  "settings.refReqFactsOriginalLanguageValue":
    "Langue d'origine sous forme de code",
  "settings.refReqFactsCountryValue": "Pays d'origine",
  "settings.refReqFactsNetworkValue": "Nom de la chaîne",
  "settings.refReqFactsStudioValue": "Nom du studio",
  "settings.refReqFactsContentStatusValue":
    "La chaîne de statut du contenu du fournisseur",
  "settings.refReqFactsReleaseDateValue":
    "Date de sortie telle que la source l'indique, RFC3339 ou AAAA-MM-JJ",
  "settings.refReqFactsFirstAiredValue":
    "Date de première diffusion telle que la source l'indique, RFC3339 ou AAAA-MM-JJ",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Nombre de jours entiers depuis la sortie ou la première diffusion",
  "settings.refReqFactsAwardCountValue":
    "Nombre de récompenses enregistrées ; zéro confirmé lorsqu'il n'y en a aucune",
  "settings.refReqFactsAwards":
    "Toutes les récompenses remportées par le titre ; voir input.facts.awards[] ci-dessous",
  "settings.refReqFactsAwardsValue":
    "Une entrée par récompense remportée ; liste vide connue lorsqu'il n'en a remporté aucune. Voir input.observations.awards.value[] ci-dessous",
  "settings.refReqSectionAwards":
    "— Une entrée par récompense remportée dans input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— Une entrée par récompense remportée dans input.observations.awards.value",
  "settings.refReqAwardName": "Nom de la récompense",
  "settings.refReqAwardId":
    "Identifiant Wikidata de la récompense (par exemple Q102427)",
  "settings.refReqAwardYear":
    "Année d'obtention de la récompense, si elle est connue",
  "settings.refReqAwardRecipient":
    "Lauréat : le titre lui-même, ou la personne récompensée pour le titre",
  "settings.refReqAwardRecipientId": "Identifiant Wikidata du lauréat",
  "settings.refReqAwardGivenTo":
    "work lorsque le titre l'a remportée, person lorsqu'une personne l'a remportée pour le titre",
  "settings.refReqFactsQualityProfileTiersValue":
    "Noms des niveaux du profil choisi, dans l'ordre du profil",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Résolution verticale la plus élevée autorisée par le profil, en pixels",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "Vrai lorsque le profil continue les mises à niveau après une première récupération",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Identifiants des bibliothèques qui contiennent déjà le titre ; une liste vide si aucune ne le contient",
  "settings.refReqFactsPreviousRequestCountValue":
    "Nombre de demandes antérieures de ce titre, tous demandeurs confondus",
  "settings.refReqFactsPreviouslyDeniedValue":
    "Vrai lorsque l'une de ces demandes antérieures a été refusée",
  "settings.refReqFactsPreviouslyApprovedValue":
    "Vrai lorsque l'une de ces demandes antérieures a été approuvée",
  "settings.refReqFactsPendingRequestCountValue":
    "Nombre de demandes de ce demandeur encore en attente de décision",
  "settings.refReqFactsApprovedLast30dValue":
    "Nombre de demandes approuvées au cours des trente derniers jours, mesuré par rapport à l'heure d'évaluation",
  "settings.refReqFactsDeniedLast30dValue":
    "Nombre de demandes refusées au cours des trente derniers jours, mesuré par rapport à l'heure d'évaluation",
  "settings.refReqFactsTotalApprovedValue":
    "Nombre total de demandes de ce demandeur approuvées",
  "settings.refReqFactsActiveLeaseCountValue":
    "Nombre de titres sur lesquels ce demandeur détient actuellement un bail, baux en attente compris",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Nombre de jours entiers depuis la demande précédente du demandeur ; absent avec le motif no_previous_request s'il s'agit de sa première",
  "settings.refReqFactsLibraryTitleCountValue":
    "Nombre de titres de la bibliothèque visée",
  "settings.refReqFactsSeasonCountValue":
    "Nombre de saisons ; absent avec le motif not_a_series pour un film, inconnu avec le motif metadata_unavailable lorsque la demande ne porte aucune structure de série",
  "settings.refReqFactsEpisodeCountValue":
    "Nombre d'épisodes réguliers ; absent et inconnu comme pour season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Épisodes diffusés au moment de la demande, plus ceux programmés au plus tard le jour de l'évaluation",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count moins aired_episode_count, jamais inférieur à zéro",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "AAAA-MM-JJ du premier épisode après le jour de l'évaluation ; absent avec le motif no_scheduled_episode lorsqu'aucun n'est programmé",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "AAAA-MM-JJ ; absent avec le motif no_theatrical_release_date lorsqu'il n'y en a pas, avec le motif not_a_movie pour une série ; inconnu avec le motif not_yet_collected ou metadata_unavailable lorsque les dates n'ont pas été collectées",
  "settings.refReqFactsDigitalReleaseDateValue":
    "AAAA-MM-JJ ; absent avec le motif no_digital_release_date lorsqu'il n'y en a pas ; sinon comme theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "AAAA-MM-JJ ; absent avec le motif no_physical_release_date lorsqu'il n'y en a pas ; sinon comme theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "Vrai lorsqu'une date numérique ou physique tombe au plus tard le jour de l'évaluation",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Nombre de jours entiers avant la plus proche date connue ; absent avec le motif already_released une fois sorti, ou no_release_date lorsqu'aucune date n'est connue",
  "settings.refReqFactsOtherRequesterCountValue":
    "Nombre d'autres demandeurs distincts ; inconnu avec le motif catalog_unavailable lorsque Scryer n'a pas pu lire ses demandes",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "Vrai lorsque la demande d'un autre membre attend encore une décision ; inconnu comme pour other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "Vrai lorsqu'une liste à regarder synchronisée liée par le demandeur contient le titre ; absent avec le motif no_watchlist_linked s'il n'en a lié aucune ; inconnu avec le motif watchlist_not_synced, watchlist_stale ou list_store_unreadable lorsque les listes ne sont pas fiables",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Nombre de jours entiers depuis sa première apparition dans cette liste ; absent avec le motif not_on_a_watchlist s'il n'y figure pas ; sinon comme on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "Vrai lorsqu'une exclusion pour toutes les listes, ou pour la liste à l'origine de cette demande, nomme le titre ; inconnu avec le motif list_exclusions_unavailable lorsqu'elles n'ont pas pu être lues",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Nombre de titres de la bibliothèque visée créés à partir des demandes de ce demandeur ; inconnu avec le motif requester_titles_unavailable lorsqu'ils n'ont pas pu être comptés",
  "settings.refReqFactsStorageRootIdValue":
    "Identifiant de la racine par défaut de la bibliothèque, ou de sa première racine ; inconnu avec le motif storage_root_unavailable lorsque la bibliothèque n'en a aucune",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Octets libres lors du dernier échantillonnage de la racine par Scryer, au plus dix minutes auparavant ; observed_at indique quand. Inconnu, jamais zéro, avec le motif storage_not_sampled, storage_sample_stale ou storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Nombre total d'octets du même échantillon ; inconnu comme pour storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Octets disponibles multipliés par 100 et divisés par le nombre total d'octets, du même échantillon ; inconnu comme pour storage_available_bytes",
  // Title tags: the administrator-defined registry in Settings, the per-title
  // picker, the bulk pickers, and the catalog filter.
  "settings.titleTags": "Étiquettes",
  "settings.titleTagsExisting": "Étiquettes définies",
  "settings.titleTagsHelp":
    "Seules les étiquettes définies ici peuvent être appliquées à un titre. En renommer une réécrit chaque titre et chaque profil de délai qui la porte ; en supprimer une la retire de chaque titre.",
  "settings.titleTagsNone": "Aucune étiquette n'est encore définie.",
  "settings.titleTagsLoadError": "Impossible de charger les étiquettes.",
  "settings.titleTagLabelLabel": "Libellé",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Enregistré en minuscules, sans espaces superflus. 64 caractères au maximum.",
  "settings.titleTagDescriptionLabel": "Description",
  "settings.titleTagDescriptionPlaceholder":
    "À quoi sert cette étiquette (facultatif)",
  "settings.titleTagTitleCount": "Titres",
  "settings.titleTagCreate": "Définir une étiquette",
  "settings.titleTagCreateNew": "Définir une nouvelle étiquette",
  "settings.titleTagEdit": "Modifier l'étiquette",
  "settings.titleTagSaved": "Étiquette enregistrée.",
  "settings.titleTagSaveError": "L'étiquette n'a pas pu être enregistrée.",
  "settings.titleTagDeleteError": "L'étiquette n'a pas pu être supprimée.",
  "settings.titleTagDeleted": "{{label}} retirée de {{count}} titres.",
  "settings.titleTagDeleteConfirmTitle": "Supprimer l'étiquette",
  "settings.titleTagDeleteConfirm":
    "{{label}} est sur {{count}} titres. La supprimer la retire de tous, ainsi que de tout profil de délai qui filtre dessus. Les règles qui la nomment cessent de correspondre.",
  "settings.titleTagLabelRequired": "Saisissez un libellé pour l'étiquette.",
  "settings.titleTagLabelReserved":
    "Un libellé ne peut pas commencer par scryer:, préfixe réservé aux réglages que Scryer écrit lui-même.",
  "settings.titleTagLabelTooLong":
    "Un libellé ne peut pas dépasser 64 caractères.",
  "settings.titleTagLabelInvalid":
    "Un libellé ne peut pas contenir de caractères de contrôle.",
  "settings.titleTagRenameSummary":
    "Renommée en {{label}}. {{titles}} titres, {{seriesMovies}} films de série et {{delayProfiles}} profils de délai réécrits.",
  "settings.titleTagRenameWarning":
    "Les sources de règles ne sont jamais réécrites : {{count}} références de règles nomment encore l'ancien libellé {{label}} et cesseront de correspondre : {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} jeux de règles de cycle de vie",
  "settings.titleTagReferenceReleaseRuleSets":
    "{{count}} jeux de règles de release",
  "settings.titleTagReferenceManagedTagFilters":
    "{{count}} filtres d'étiquettes gérés",
  "settings.titleTagReferenceRequestRuleSets":
    "{{count}} jeux de règles de demande",
  "title.tagsLabel": "Étiquettes",
  "title.tagsNone": "Aucune étiquette",
  "title.tagsAdd": "Ajouter une étiquette…",
  "title.tagsRemove": "Retirer {{label}}",
  "title.tagsEmptyRegistry":
    "Aucune étiquette n'est encore définie. Un administrateur les définit dans Paramètres > Étiquettes.",
  "title.bulkAddTags": "Ajouter des étiquettes",
  "title.bulkAddedQualityProfiles": "Profils de qualité ajoutés",
  "title.bulkQualityProfileSkipped": "{{count}} titres inchangés : {{reason}}",
  "title.bulkQualityProfileSkippedOther":
    "La modification ne s'applique pas à eux.",
  "title.bulkRemoveTags": "Retirer des étiquettes",
  "title.catalogFilters.themes": "Thèmes",
  "title.catalogFilters.selectThemes": "Sélectionner des thèmes...",
  "title.catalogFilters.userTags": "Étiquettes",
  "title.catalogFilters.selectUserTags": "Sélectionner des étiquettes...",
  "title.catalogFilters.incompleteFiles": "Manquant ou partiel",
  "title.catalogFilters.onDiskFiles": "Complet ou à vérifier",
  "title.catalogFilters.presenceMissing": "Manquant",
  "title.catalogFilters.presenceMissingHint": "Rien du tout sur le disque.",
  "title.catalogFilters.presencePartial": "Partiel",
  "title.catalogFilters.presencePartialHint":
    "Certains fichiers sur le disque, et certains épisodes surveillés diffusés sans fichier. Les films ne comportent qu'un seul fichier ; ils ne sont donc jamais partiels.",
  "title.catalogFilters.presenceComplete": "Complet",
  "title.catalogFilters.presenceCompleteHint":
    "Tout ce qui est surveillé est sur le disque : chaque épisode surveillé déjà diffusé a un fichier, ou le fichier du film est présent.",
  "title.catalogFilters.needsAttention": "À vérifier",
  "title.catalogFilters.needsAttentionHint":
    "Contient un fichier dont l'analyse a échoué ou qui doit être examiné ; il faut donc s'en occuper avant qu'il soit utilisable.",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "Films de série",
  "settings.lifecycleActionAddTags": "Ajouter des tags",
  "settings.lifecycleActionRemoveTags": "Retirer des tags",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Marqué pour suppression",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    "Attention : ce modèle supprime le titre et ses fichiers. Il correspond à tout ce qui porte l'étiquette \"remove\", après une semaine de grâce ; étiqueter un titre à la main suffit donc à déclencher la suppression, et retirer l'étiquette dans la semaine l'annule. Définissez d'abord \"remove\" dans Paramètres > Étiquettes.",
  "settings.lifecycleTemplateFlagForReviewTitle": "Marquer pour révision",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Ajoute l'étiquette needs-review à tout ce qui a été importé il y a plus d'un an, pour qu'une personne décide quoi en faire. Rien n'est supprimé.",

  "mediaFile.allInfo": "Infos",
  "mediaFile.noAnalysis":
    "Aucune analyse native enregistrée pour ce fichier pour le moment.",
  "mediaInfo.sectionFile": "Fichier",
  "mediaInfo.sectionVideo": "Vidéo",
  "mediaInfo.sectionAudio": "Pistes audio",
  "mediaInfo.sectionSubtitles": "Pistes de sous-titres",
  "mediaInfo.sectionCaptions": "Services de sous-titrage",
  "mediaInfo.sectionRelease": "Release",
  "mediaInfo.sectionChapters": "Chapitres",
  "mediaInfo.sectionAttachments": "Pièces jointes",
  "mediaInfo.path": "Chemin",
  "mediaInfo.size": "Taille",
  "mediaInfo.container": "Conteneur",
  "mediaInfo.duration": "Durée",
  "mediaInfo.chapterCount": "Chapitres",
  "mediaInfo.scanStatus": "État de l'analyse",
  "mediaInfo.role": "Rôle",
  "mediaInfo.added": "Ajouté",
  "mediaInfo.originalPath": "Chemin d'origine",
  "mediaInfo.releaseHash": "Hachage de la release",
  "mediaInfo.resolution": "Résolution",
  "mediaInfo.videoCodec": "Codec",
  "mediaInfo.profile": "Profil",
  "mediaInfo.bitDepth": "Profondeur de bits",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Fréquence d'images",
  "mediaInfo.videoBitrate": "Débit vidéo",
  "mediaInfo.pixelFormat": "Format de pixel",
  "mediaInfo.fieldOrder": "Ordre des trames",
  "mediaInfo.aspectRatio": "Format d'image",
  "mediaInfo.rotation": "Rotation",
  "mediaInfo.color": "Primaires / transfert / matrice de couleur",
  "mediaInfo.contentLight": "Luminosité du contenu MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Luminance de l'écran de mastering",
  "mediaInfo.dolbyVision": "Profil Dolby Vision",
  "mediaInfo.sceneName": "Nom de scène",
  "mediaInfo.releaseGroup": "Groupe de release",
  "mediaInfo.sourceType": "Source",
  "mediaInfo.parsedResolution": "Résolution analysée",
  "mediaInfo.parsedVideoCodec": "Codec vidéo analysé",
  "mediaInfo.parsedAudioCodec": "Codec audio analysé",
  "mediaInfo.edition": "Édition",
  "mediaInfo.indexer": "Indexeur",
  "mediaInfo.grabbedTitle": "Release récupérée",
  "mediaInfo.grabbedAt": "Récupéré le",
  "mediaInfo.acquisitionScore": "Score d'acquisition",
  "mediaInfo.sectionReleaseListing": "Annonce de la release",
  "mediaInfo.listingPublishedAt": "Publiée",
  "mediaInfo.listingAgeAtGrab": "Âge à la récupération",
  "mediaInfo.listingAgeDay": "{{count}} jour",
  "mediaInfo.listingAgeDays": "{{count}} jours",
  "mediaInfo.listingThumbsUp": "Votes positifs",
  "mediaInfo.listingThumbsDown": "Votes négatifs",
  "mediaInfo.listingPasswordProtected": "Protégée par mot de passe",
  "mediaInfo.listingIndexerLanguages": "Langues de l'indexeur",
  "mediaInfo.listingCapturedAt": "Capturée le",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Langue",
  "mediaInfo.colCodec": "Codec",
  "mediaInfo.colProfile": "Profil",
  "mediaInfo.colChannels": "Canaux",
  "mediaInfo.colBitrate": "Débit",
  "mediaInfo.colSampleRate": "Fréquence d'échantillonnage",
  "mediaInfo.colSampleDepth": "Profondeur d'échantillonnage",
  "mediaInfo.colRoles": "Rôles",
  "mediaInfo.colName": "Nom",
  "mediaInfo.inferredLanguageFootnote":
    "Déduit du nom de la piste, car la piste n'a pas de champ de langue.",
  "mediaInfo.colForced": "Forcé",
  "mediaInfo.colDefault": "Par défaut",
  "mediaInfo.colStart": "Début",
  "mediaInfo.colEnd": "Fin",
  "mediaInfo.colTitle": "Titre",
  "mediaInfo.colType": "Type",
  "mediaInfo.colSize": "Taille",
  "mediaInfo.roleDefault": "Par défaut",
  "mediaInfo.roleForced": "Forcé",
  "mediaInfo.roleOriginal": "Original",
  "nav.lists": "Listes",
  "lists.commandDescription":
    "Suivre des listes et classements publics et ajouter leurs titres automatiquement.",
  "lists.tab.public": "Listes publiques",
  "lists.tab.exclusions": "Exclusions",
  "lists.exclusions.commandDescription":
    "Titres qu'aucune liste ne peut ajouter.",
  "lists.action.retry": "Réessayer",
  "lists.action.syncAll": "Tout synchroniser",
  "lists.action.syncNow": "Synchroniser maintenant",
  "lists.action.unfollow": "Ne plus suivre",
  "lists.url.label": "Suivre une liste par URL",
  "lists.url.placeholder": "Collez l'URL d'une liste ou d'un classement",
  "lists.url.submit": "Vérifier la liste",
  "lists.url.help":
    "Collez l'adresse d'une liste d'un fournisseur pris en charge.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "Scryer ne peut pas suivre cette adresse. Consultez le catalogue des fournisseurs ci-dessous pour les listes prises en charge.",
  "lists.followed.heading": "Listes suivies",
  "lists.followed.empty": "Aucune liste publique n'est encore suivie.",
  "lists.followed.emptyManager":
    "Aucune liste publique pour l'instant. Collez une URL ci-dessus ou choisissez-en une dans le catalogue ci-dessous.",
  "lists.table.list": "Liste",
  "lists.table.coverage": "Couverture",
  "lists.table.mode": "Mode",
  "lists.table.lastSync": "Dernière synchronisation",
  "lists.table.neverSynced": "Pas encore synchronisée",
  "lists.catalog.heading": "Parcourir les listes",
  "lists.catalog.providers": "Fournisseurs de listes",
  "lists.catalog.empty": "Aucun fournisseur de listes n'est installé.",
  "lists.catalog.follow": "Suivre",
  "lists.catalog.followed": "Suivie",
  "lists.catalog.every": "Synchronisée toutes les {{interval}}",
  "lists.catalog.auth.memberAccount": "Compte membre",
  "lists.catalog.auth.serverKey": "Clé API du serveur",
  "lists.interval.minutes": "{{count}} min",
  "lists.interval.hours": "{{count}} h",
  "lists.interval.days": "{{count}} j",
  "lists.kind.movie": "Films",
  "lists.kind.series": "Séries",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Ajouter",
  "lists.mode.hold": "Mettre en attente de validation",
  "lists.mode.request": "Demander",
  "lists.mode.discover": "Afficher seulement dans Découvrir",
  "lists.modeHelp.add":
    "Ajoute les nouveaux titres avec la surveillance choisie pour chaque type. Les titres surveillés sont recherchés, les autres non.",
  "lists.modeHelp.hold":
    "Crée une demande en attente pour chaque nouveau titre afin que quelqu'un la valide.",
  "lists.modeHelp.request": "Demande les nouveaux titres pour un membre.",
  "lists.modeHelp.discover":
    "Enregistre les titres de la liste sans rien ajouter.",
  "lists.mode.discoverUnavailable":
    "Disponible lorsque les listes apparaîtront dans Découvrir.",
  "lists.onLeave.keep": "Garder le titre",
  "lists.onLeave.log": "Le journaliser",
  "lists.onLeave.unmonitor": "Ne plus surveiller le titre",
  "lists.onLeave.tag": "Étiqueter le titre",
  "lists.syncState.ok": "Synchronisée",
  "lists.syncState.new": "Pas encore synchronisée",
  "lists.syncState.waiting": "En attente de synchronisation",
  "lists.syncState.fail": "Échec de synchronisation",
  "lists.syncState.off": "En pause",
  "lists.membershipState.inLibrary": "Dans la bibliothèque",
  "lists.membershipState.added": "Ajouté",
  "lists.membershipState.requested": "Demandé",
  "lists.membershipState.held": "En attente de validation",
  "lists.membershipState.rejected": "Refusé",
  "lists.membershipState.filtered": "Filtré",
  "lists.membershipState.excluded": "Exclu",
  "lists.membershipState.unresolved": "Aucune correspondance",
  "lists.membershipState.blockedPermission": "Non autorisé",
  "lists.membershipState.discover": "Découvrir seulement",
  "lists.membershipState.pending": "En attente",
  "lists.reason.mediaTypeNotIncluded":
    "Cette liste n'est pas configurée pour conserver ce type de titre.",
  "lists.reason.noRoute":
    "Aucune bibliothèque n'est choisie pour ce type de titre.",
  "lists.reason.duplicateTarget":
    "Une autre entrée de cette liste correspond au même titre.",
  "lists.reason.specials":
    "Les épisodes spéciaux ne sont pas conservés depuis cette liste.",
  "lists.reason.filler": "Exclu par le paramètre des épisodes de remplissage.",
  "lists.reason.recap": "Exclu par le paramètre des récapitulatifs.",
  "lists.reason.rating": "Sa note est inférieure au minimum.",
  "lists.reason.missingRating": "Il n'a pas de note à comparer au minimum.",
  "lists.reason.genre": "Il a un genre ou un thème que cette liste exclut.",
  "lists.reason.missingGenre":
    "Ses genres ne sont pas encore connus ; le filtre de genre ne peut donc pas le laisser passer.",
  "lists.reason.adult": "C'est un titre pour adultes, que cette liste exclut.",
  "lists.reason.missingAdult":
    "On ne sait pas encore s'il s'agit d'un titre pour adultes ; le filtre adulte ne peut donc pas le laisser passer.",
  "lists.reason.releaseYear": "Son année de sortie est hors de la plage.",
  "lists.reason.missingReleaseYear": "Son année de sortie n'est pas connue.",
  "lists.reason.format":
    "Son format ne fait pas partie de ceux que cette liste conserve.",
  "lists.reason.language":
    "Sa langue d'origine ne fait pas partie de celles que cette liste conserve.",
  "lists.reason.missingLanguage": "Sa langue d'origine n'est pas connue.",
  "lists.reason.streamingService":
    "Il est disponible sur l'un de vos services de streaming.",
  "lists.reason.unreleased": "Il n'est pas encore sorti.",
  "lists.reason.missingReleaseDate": "Sa date de sortie n'est pas connue.",
  "lists.reason.directorCredit": "Ce n'est pas un crédit de réalisation.",
  "lists.reason.sequelWithoutBase":
    "C'est la suite d'un titre absent de la bibliothèque.",
  "lists.reason.ambiguousSeriesMovie":
    "Il pourrait correspondre à plusieurs films d'une série ; il n'a donc pas été associé.",
  "lists.reason.notPermitted":
    "Le propriétaire de la liste n'est pas autorisé à l'ajouter ou à le demander.",
  "lists.reason.refused": "Son ajout a été refusé.",
  "lists.reason.notFound": "Il est introuvable au moment de l'ajout.",
  "lists.reason.actionFailed":
    "Son ajout a échoué. La prochaine synchronisation réessaiera.",
  "lists.reason.requestRejected": "La demande le concernant a été refusée.",
  "lists.runOutcome.succeeded": "Réussie",
  "lists.runOutcome.failed": "Échouée",
  "lists.runOutcome.skipped": "Ignorée",
  "lists.counts.inLibrary": "Dans la bibliothèque",
  "lists.counts.added": "Ajoutés",
  "lists.counts.requested": "Demandés",
  "lists.counts.held": "En attente",
  "lists.counts.filtered": "Filtrés",
  "lists.counts.excluded": "Exclus",
  "lists.counts.unresolved": "Aucune correspondance",
  "lists.counts.empty": "Rien de synchronisé pour l'instant",
  "lists.follow.title": "Suivre la liste",
  "lists.follow.editTitle": "Modifier la liste",
  "lists.follow.submit": "Suivre la liste",
  "lists.follow.sourceHeading": "Détails de la liste",
  "lists.follow.order": "Ordre de la liste",
  "lists.follow.orderHint": "Les titres sont lus dans la liste dans cet ordre.",
  "lists.follow.orderUnset": "Ordre par défaut",
  "lists.follow.order.rank": "Classement propre à la liste",
  "lists.follow.order.added": "Date d'ajout",
  "lists.follow.order.released": "Date de sortie",
  "lists.follow.name": "Nom",
  "lists.follow.kinds": "Inclure",
  "lists.follow.modeHeading": "Quand un nouveau titre apparaît",
  "lists.follow.routesHeading": "Destination des titres",
  "lists.follow.filtersHeading": "Filtres",
  "lists.follow.syncHeading": "Synchronisation",
  "lists.follow.maxPerSync": "Titres maximum par synchronisation",
  "lists.follow.maxPerSyncPlaceholder": "Sans limite",
  "lists.follow.onLeave": "Quand un titre quitte la liste",
  "lists.follow.problem.name": "Donnez un nom à la liste.",
  "lists.follow.problem.kinds": "Incluez au moins un type de titre.",
  "lists.follow.problem.mode": "Choisissez ce qui arrive aux nouveaux titres.",
  "lists.follow.problem.route":
    "Choisissez une bibliothèque pour chaque type inclus.",
  "lists.follow.problem.maxPerSync": "La limite doit être d'au moins 1.",
  "lists.follow.problem.params":
    "Renseignez les détails obligatoires de la liste.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary":
    "Vous ne gérez aucune bibliothèque pour ce type de titre.",
  "lists.filter.rating": "Note minimale",
  "lists.filter.ratings": "Notes",
  "lists.filter.all": "Toutes",
  "lists.filter.any": "Au moins une",
  "lists.filter.match": "Respecter les notes minimales",
  "lists.filter.canonical": "Genres/thèmes exclus",
  "lists.filter.searchCanonical": "Rechercher des genres et des thèmes…",
  "lists.filter.vocabularyError":
    "Les genres et thèmes canoniques ne sont pas disponibles.",
  "lists.filter.retry": "Réessayer",
  "lists.filter.unavailable": "Indisponible : {{label}}",
  "lists.filter.unresolved": "À corriger : {{label}}",
  "lists.filter.excludeAdult": "Exclure les titres pour adultes",
  "lists.filter.excludeAdultHelp":
    "Exclut les titres marqués comme pour adultes. Un titre dont les détails ne sont pas encore connus est exclu jusqu'à ce qu'ils le soient.",
  "title.tagsCreateSelect": "Créer « {{label}} » et sélectionner",
  "title.tagsSearch": "Rechercher ou créer une étiquette…",
  "lists.filter.ratingScale": "Source de la note",
  "lists.filter.ratingPlaceholder": "Toutes",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Année de sortie",
  "lists.filter.yearFrom": "De",
  "lists.filter.yearTo": "À",
  "lists.filter.excludeGenres": "Ignorer des genres",
  "lists.filter.excludeGenresPlaceholder": "horreur, documentaire",
  "lists.filter.languages": "Langues originales",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Titres sortis uniquement",
  "lists.filter.releasedOnlyHelp":
    "Ignore les titres pas encore sortis. Ils sont revérifiés à chaque synchronisation.",
  "lists.preview.heading": "Aperçu",
  "lists.preview.nextSyncHeading": "La prochaine synchronisation ajouterait",
  "lists.preview.run": "Aperçu",
  "lists.preview.failed": "Impossible d'afficher l'aperçu de cette liste.",
  "lists.preview.total": "Sur la liste",
  "lists.preview.inLibrary": "Dans la bibliothèque",
  "lists.preview.wouldAdd": "Seraient ajoutés",
  "lists.preview.filtered": "Filtrés",
  "lists.preview.excluded": "Exclus",
  "lists.preview.unresolved": "Sans correspondance",
  "lists.preview.unresolvedHelp":
    "{{count}} titres n'ont pas encore de correspondance. Ils sont réessayés à chaque synchronisation.",
  "lists.preview.wouldAddHeading":
    "Titres que la prochaine synchronisation ajouterait",
  "lists.preview.nothingToAdd": "Rien de nouveau à ajouter pour le moment.",
  "lists.detail.coverage": "Couverture",
  "lists.detail.settings": "Paramètres",
  "lists.detail.interval": "Calendrier",
  "lists.detail.nextSync": "Prochaine synchronisation",
  "lists.detail.noCap": "Sans limite",
  "lists.detail.openAtProvider": "Ouvrir chez le fournisseur",
  "lists.detail.pausedUntil":
    "Le fournisseur a demandé à Scryer de ralentir. La synchronisation reprend après {{time}}.",
  "lists.detail.titles": "Titres ({{count}})",
  "lists.detail.title": "Titre",
  "lists.detail.state": "État",
  "lists.detail.noTitles": "Aucun titre enregistré pour l'instant.",
  "lists.detail.sourceRank": "Rang source",
  "lists.detail.pageRange": "Entrées {{from}}–{{to}} sur {{total}}",
  "lists.detail.previousPage": "Précédent",
  "lists.detail.nextPage": "Suivant",
  "lists.detail.history": "Historique de synchronisation",
  "lists.detail.noRuns": "Aucune synchronisation pour l'instant.",
  "lists.detail.olderRuns": "Afficher les synchronisations plus anciennes",
  "lists.detail.runCounts":
    "{{total}} sur la liste · {{added}} ajoutés · {{held}} en attente",
  "lists.unfollow.title": "Ne plus suivre {{name}} ?",
  "lists.unfollow.description":
    "Scryer arrête de synchroniser cette liste. Les titres restent dans votre bibliothèque et les demandes en attente restent dans Demandes.",
  "lists.status.followed": "Vous suivez {{name}}.",
  "lists.status.updated": "{{name}} enregistrée.",
  "lists.status.unfollowed": "Vous ne suivez plus {{name}}.",
  "lists.status.syncQueued": "Synchronisation de {{name}}.",
  "lists.status.syncAllQueued": "Synchronisation de toutes les listes.",
  "lists.refusal.alreadyFollowed": "Cette liste est déjà suivie.",
  "lists.refusal.sourceRequired":
    "Choisissez un fournisseur et une liste, ou collez un lien.",
  "lists.refusal.linkNotRecognized":
    "Ce lien n'est pas une liste que Scryer peut suivre.",
  "lists.refusal.providerNotInstalled":
    "Ce fournisseur de listes n'est pas installé.",
  "lists.refusal.providerUnavailable":
    "Ce fournisseur de listes est indisponible pour le moment.",
  "lists.refusal.sourceNotOffered":
    "Ce fournisseur ne propose pas cette liste.",
  "lists.refusal.chartUnavailable": "Ce classement n'est plus disponible.",
  "lists.refusal.memberAccountOnly":
    "Cette liste nécessite le compte personnel d'un membre et ne peut pas être suivie pour tout le monde.",
  "lists.refusal.modeNotAllowed":
    "Cette action n'est pas disponible pour ce type de liste.",
  "lists.refusal.kindsRequired": "Choisissez au moins un type de titre.",
  "lists.refusal.routeLibraryRequired":
    "Choisissez une bibliothèque pour chaque type de titre.",
  "lists.refusal.routeLibraryNotFound":
    "Une bibliothèque choisie n'existe plus.",
  "lists.exclusions.addHeading": "Exclure un titre",
  "lists.exclusions.titleLabel": "Titre",
  "lists.exclusions.titlePlaceholder": "Rechercher un titre",
  "lists.exclusions.yearLabel": "Année",
  "lists.exclusions.kindLabel": "Type",
  "lists.exclusions.idsLabel": "ID externes",
  "lists.exclusions.idsHelp":
    "Séparés par des virgules, sous la forme source:id.",
  "lists.exclusions.scopeLabel": "S'applique à",
  "lists.exclusions.scopeAll": "Toutes les listes",
  "lists.exclusions.scopeList": "Seulement {{name}}",
  "lists.exclusions.add": "Exclure",
  "lists.exclusions.added": "{{name}} est exclu des listes.",
  "lists.exclusions.removed": "Les listes peuvent de nouveau ajouter {{name}}.",
  "lists.exclusions.empty": "Aucun titre n'est exclu.",
  "lists.exclusions.created": "Ajouté",
  "lists.exclusions.remove": "Retirer l'exclusion de {{name}}",
  "lists.exclusions.removeTitle": "Retirer l'exclusion de {{name}} ?",
  "lists.exclusions.removeDescription":
    "Les listes pourront de nouveau ajouter ce titre lors de leur prochaine synchronisation.",
  "lists.exclusions.deleteCheckbox": "Exclure aussi des listes",
  "lists.exclusions.deleteNoIds":
    "{{name}} a été supprimé, mais n'a pas d'ID externe pour l'exclure des listes.",
  "lists.exclusions.deleteFailed":
    "{{name}} a été supprimé, mais l'exclusion des listes a échoué. Ajoutez l'exclusion depuis la page Listes.",
  "lists.exclusions.bulkDeleteNoIds":
    "{{count}} des titres supprimés n'ont aucun identifiant externe à exclure des listes.",
  "lists.exclusions.bulkDeleteFailed":
    "L'exclusion de {{count}} des titres supprimés des listes a échoué. Ajoutez ces exclusions sur la page Listes.",
  "lists.policy.heading": "Politique de listes des membres",
  "lists.policy.help":
    "Détermine comment les listes personnelles des membres deviennent des demandes.",
  "lists.policy.empty": "Aucun membre à afficher.",
  "lists.policy.member": "Membre",
  "lists.policy.requests30d": "Demandes de listes (30 jours)",
  "lists.policy.policy": "Politique",
  "lists.policy.policyFor": "Politique de listes de {{name}}",
  "lists.policy.value.auto": "Validation automatique",
  "lists.policy.value.approval": "Validation requise",
  "lists.policy.value.none": "Listes non autorisées",
  "settings.refLifecycleFactsListsAddedByList":
    "Indique si une liste, et non une personne, a ajouté l'élément à la bibliothèque",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Indique si une liste activée, publique ou personnelle, contient encore l'élément",
  "settings.refLifecycleFactsListsNames":
    "Noms des listes publiques activées qui contiennent encore l'élément",
  "settings.refLifecycleFactsListsLeftAll":
    "Indique si chaque liste ayant contenu l'élément l'a retiré",
  "settings.refLifecycleFactsListsLeftAt":
    "Date à laquelle la dernière liste a retiré l'élément",
  "settings.refLifecycleFactsListsLastListName":
    "La liste publique que l'élément a quittée le plus récemment",
  "settings.refLifecycleFactsListsEnabledIds":
    "Identifiants des listes activées, publiques ou personnelles, qui contiennent encore le sujet",
  "settings.refLifecycleFactsListsPublicCount":
    "Nombre de listes publiques qui contiennent encore le sujet",
  "settings.refLifecycleFactsListsPersonalCount":
    "Nombre de listes personnelles qui contiennent encore le sujet",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "Date à laquelle une liste qui contient encore le sujet l'a listé pour la première fois",
  "settings.refLifecycleFactsListsLastSeenAt":
    "Date à laquelle une liste qui contient encore le sujet l'a listé pour la dernière fois",
  "settings.refLifecycleFactsListsDaysOnList":
    "Nombre de jours entiers depuis qu'une liste qui contient encore le sujet l'a listé pour la première fois",
  "settings.refLifecycleFactsListsBestRank":
    "Le meilleur rang (le plus bas) attribué au sujet par une liste qui le contient encore",
  "settings.refLifecycleFactsListsOnLeave":
    "Ce que font les listes activées qui contiennent le sujet lorsqu'elles le retirent",
  "settings.refLifecycleFactsListsLeftHandled":
    "Indique si l'action au départ a été appliquée pour chaque départ de liste",
  "settings.refLifecycleFactsListsMembershipStates":
    "États du sujet dans les listes qui le contiennent encore",
  "settings.refLifecycleFactsRequestOrigin":
    "Origine de la demande qui a créé le titre",
  "settings.refLifecycleFactsRequestListName":
    "La liste publique qui a demandé le titre",
  "settings.refLifecycleObsStatus":
    "known, absent ou unknown. absent signifie que la source a répondu et qu'il n'y a aucune valeur ; unknown signifie que Scryer n'a pas pu le savoir. Testez-le avant de lire value — une donnée inconnue n'est jamais convertie en false, 0 ou chaîne vide.",
  "settings.refLifecycleSectionObservations":
    "— Les mêmes données sous forme d'enveloppes complètes, pour les règles qui doivent distinguer absent d'inconnu ou lire le motif. Lire une donnée ici la soustrait à la retenue automatique : vous prenez la responsabilité de la réponse à trois valeurs.",
  "settings.refLifecycleSectionObsFiles":
    "— Une entrée par fichier dans input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "Moment où la valeur a été observée, si la source a enregistré une heure",
  "settings.refLifecycleObsReason":
    "Code machine stable expliquant pourquoi la donnée est inconnue, ou pourquoi une donnée absente n'a pas de valeur",
  "settings.refLifecycleFactsMonitoredValue":
    "Vrai lorsque le sujet est surveillé",
  "settings.refLifecycleFactsTagsValue":
    "Noms d'étiquettes définies par l'utilisateur, en minuscules, issus du registre d'étiquettes de l'administrateur ; jamais les entrées réservées scryer: des paramètres",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Identifiant du profil de qualité attribué",
  "settings.refLifecycleFactsAddedAtValue":
    "Horodatage RFC3339 de l'ajout du sujet",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Identifiant de l'utilisateur qui a ajouté le sujet ; le motif est title_added_by_system lorsque personne ne l'a fait",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Nom d'utilisateur de cet utilisateur ; inconnu avec le motif user_not_found lorsque le compte n'existe plus",
  "settings.refLifecycleFactsRequestedValue":
    "Vrai lorsqu'au moins une demande de média a créé le sujet ; faux confirmé sinon",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Identifiants des demandeurs, dédoublonnés ; une liste vide lorsque le sujet n'a pas été demandé",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Noms d'utilisateur des demandeurs ; inconnu avec le motif user_not_found lorsque l'un de ces comptes n'existe plus",
  "settings.refLifecycleFactsRequestedAtValue":
    "Heure RFC 3339 de la plus ancienne demande ayant créé le titre ; absente avec le motif title_not_requested lorsqu'aucune demande ne l'a créé",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "Horodatage RFC3339 de la première importation",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Toujours inconnu avec le motif not_yet_collected : Scryer n'enregistre pas encore les mises à niveau, donc une règle qui le lit est retenue",
  "settings.refLifecycleFactsHasFileValue":
    "Vrai lorsqu'au moins un fichier est sur le disque",
  "settings.refLifecycleFactsFileCountValue":
    "Nombre de fichiers sur le disque",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Taille cumulée de ces fichiers en octets",
  "settings.refLifecycleFactsFilesValue":
    "Une entrée par fichier ; voir input.observations.files.value[] ci-dessous",
  "settings.refLifecycleFactsEpisodeCountValue":
    "Nombre d'épisodes dans la portée",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Nombre de ces épisodes qui ont un fichier",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Nombre de ces épisodes qui sont surveillés",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Nombre de ces épisodes laissés non surveillés par la politique filler ou récapitulatif ; toujours 0 pour un titre qui n'est pas un anime",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "Le rang 1 est l'épisode éligible téléchargé, diffusé et non spécial le plus récent. À date de diffusion égale, les numéros de saison et d'épisode départagent, puis les identifiants stables.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "Le rang 1 est la saison contenant l'épisode éligible téléchargé, diffusé et non spécial le plus récent. Les fichiers protégés occupent toujours un rang.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Toujours inconnu avec le motif not_yet_collected : l'état des téléchargements n'est pas encore lu, donc une règle qui le lit est retenue",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Identifiants de tous ceux qui l'ont lu, triés et dédoublonnés ; une liste vide signifie que personne ne l'a lu. Pour une saison ou une série, une personne n'est comptée qu'après en avoir regardé tous les épisodes diffusés, y compris ceux dont le fichier manque. Les épisodes à venir sont exclus ; un historique d'épisode manquant ou des dates de diffusion non résolues sont inconnus. Les données de visionnage sont inconnues lorsqu'aucun serveur multimédia n'est connecté (no_media_server_connection), lorsqu'une connexion n'a jamais été synchronisée sans erreur (signal_sync_never_succeeded), lorsque la dernière synchronisation sans erreur date de plus de 48 heures (signals_stale), lorsque personne ne possède de compte de serveur multimédia lié et vérifié (no_linked_participants), lorsque des comptes liés existent mais qu'aucune synchronisation ne les a encore lus (participants_not_yet_swept), et lorsqu'une lecture ne peut pas être attribuée à un utilisateur Scryer (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Noms d'utilisateur de watched_by_user_ids, dans le même ordre ; inconnus dès que ces identifiants le sont, et inconnus avec le motif user_not_found lorsque l'un de ces comptes n'existe plus",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "Une entrée par utilisateur de watched_by_user_ids, dans le même ordre, agrégée sur tous les serveurs multimédias observés ; inconnu dès que watched_by_usernames l'est",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "Horodatage RFC3339 de la lecture la plus récente ; absent avec le motif never_watched lorsque personne ne l'a lu, et inconnu avec le motif play_time_missing lorsqu'une lecture n'a pas d'heure enregistrée",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "Vrai lorsqu'au moins un demandeur l'a lu ; faux connu pour une saison ou une série sans épisode diffusé ; absent avec le motif title_not_requested lorsque personne n'a demandé le sujet, et inconnu avec le motif requester_not_linked lorsqu'un demandeur n'a pas de compte de serveur multimédia lié, ou requester_not_yet_swept lorsque le compte lié d'un demandeur n'a pas encore été lu par une synchronisation",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "Vrai lorsque tous les demandeurs l'ont lu ; faux connu pour une saison ou une série sans épisode diffusé ; absent avec le motif title_not_requested lorsque personne n'a demandé le sujet, et inconnu avec le motif requester_not_linked lorsqu'un demandeur n'a pas de compte de serveur multimédia lié, ou requester_not_yet_swept lorsque le compte lié d'un demandeur n'a pas encore été lu par une synchronisation",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none lorsqu'aucun bail de demande n'a jamais été écrit pour le sujet, dormant lorsqu'un bail attend la première importation, active pendant qu'un bail court, et expired une fois que tous les baux sont arrivés à terme. Un bail libéré ou converti est retiré plutôt qu'épuisé ; il ne rend donc pas l'état expired. L'expiration est mesurée par rapport à l'heure d'évaluation : un bail apparaît donc comme expiré dès que sa fenêtre se ferme.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "Horodatage RFC3339 de la dernière expiration parmi les baux actifs ; absent avec le motif no_live_lease lorsque rien ne retient le sujet",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Nombre de baux qui retiennent encore le sujet, baux dormants compris",
  "settings.refLifecycleFactsListsAddedByListValue":
    "Vrai quand une synchronisation de liste a créé le titre ; inconnu avec le motif list_store_unreadable si le stockage des listes n'a pas pu être lu",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "Vrai tant qu'au moins une liste activée contient l'élément",
  "settings.refLifecycleFactsListsNamesValue":
    "Noms de listes publiques uniquement, triés ; la liste personnelle d'un membre n'est jamais nommée",
  "settings.refLifecycleFactsListsLeftAllValue":
    "Vrai dès que chaque liste ayant contenu l'élément l'a retiré ; faux tant qu'une liste le contient ou s'il n'a jamais été sur une liste",
  "settings.refLifecycleFactsListsLeftAtValue":
    "Horodatage RFC3339 ; absent avec le motif not_left_every_list tant qu'une liste contient l'élément",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Nom de cette liste publique ; absent avec le motif no_public_list_left si l'élément n'a jamais quitté de liste publique",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "Identifiants de listes, triés ; jamais un nom de liste",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Nombre de listes publiques, activées ou en pause",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Nombre de listes personnelles, activées ou en pause",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "Horodatage RFC3339 ; absent avec le motif not_on_a_list lorsqu'aucune liste ne contient le sujet",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "Horodatage RFC3339 ; absent avec le motif not_on_a_list lorsqu'aucune liste ne contient le sujet",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Nombre de jours entiers jusqu'à l'heure d'évaluation ; absent avec le motif not_on_a_list lorsqu'aucune liste ne contient le sujet",
  "settings.refLifecycleFactsListsBestRankValue":
    "Numéro de rang ; absent avec le motif no_list_rank lorsqu'aucune liste contenant le sujet ne le classe",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Valeurs triées parmi keep, log, unmonitor et tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "Vrai une fois chaque départ traité ; absent avec le motif no_list_left lorsqu'aucune liste n'a retiré le sujet",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "États triés, comme in_library, added, requested ou held",
  "settings.refLifecycleFactsRequestOriginValue":
    "L'une des valeurs manual, public_list ou personal_list ; absent avec le motif title_not_requested lorsqu'aucune demande n'a créé le titre",
  "settings.refLifecycleFactsRequestListNameValue":
    "Nom de cette liste publique ; absent avec le motif no_public_request_list pour les demandes manuelles et de liste personnelle, car une liste personnelle n'est jamais nommée",
  "settings.refLifecycleSectionFiles":
    "— Une entrée par fichier dans input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Taille du fichier en octets",
  "settings.refLifecycleFileQuality":
    "Qualité détectée du fichier (par exemple 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Codec vidéo du fichier (par exemple H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "Vrai lorsque les métadonnées du média déclarent une vidéo 3D. Faux signifie non détecté, y compris pour les fichiers pas encore analysés.",
  "settings.refLifecycleFileVideoWidth": "Largeur vidéo en pixels",
  "settings.refLifecycleFileVideoHeight": "Hauteur vidéo en pixels",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Durée en minutes, telle que fournie par le fournisseur de métadonnées",
  "settings.refLifecycleFactsOriginalLanguage": "Langue d'origine du titre",
  "settings.refLifecycleFactsSeriesStatus":
    "Statut d'une série tel que fourni par le fournisseur de métadonnées, comme continuing ou ended",
  "settings.refLifecycleFactsFirstAired":
    "Date de première diffusion de la série (AAAA-MM-JJ)",
  "settings.refLifecycleFactsNetwork": "Chaîne qui diffuse la série",
  "settings.refLifecycleFactsStudio": "Studio qui a produit le titre",
  "settings.refLifecycleFactsCountry": "Pays d'origine",
  "settings.refLifecycleFactsPopularity":
    "Score de popularité du fournisseur de métadonnées",
  "settings.refLifecycleFactsReleaseDate":
    "Date de sortie d'un film (AAAA-MM-JJ)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Nombre de jours entiers depuis l'ajout du sujet",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Flux vidéo le plus haut parmi les fichiers du sujet, en pixels",
  "settings.refLifecycleFactsSeasonCount":
    "Nombre de saisons de la série, hors spéciaux",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Nombre d'épisodes réguliers de la série déjà diffusés",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Nombre d'épisodes réguliers de la série pas encore diffusés",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Nombre d'épisodes diffusés et surveillés de la série sans fichier",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Épisodes diffusés ayant un fichier, en pourcentage des épisodes diffusés",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Numéro de la dernière saison de la série",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Date de diffusion de l'épisode le plus récemment diffusé de la série (AAAA-MM-JJ)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Date de diffusion du prochain épisode prévu de la série (AAAA-MM-JJ)",
  "settings.refLifecycleFactsGenres":
    "Noms de genres issus des métadonnées enregistrées du titre",
  "settings.refLifecycleFactsRating": "Le résumé de note enregistré du titre",
  "settings.refLifecycleFactsRatings":
    "Toutes les notes externes derrière le résumé de note",
  "settings.refLifecycleFactsPlayCountTotal":
    "Lectures du sujet par tous les comptes sur tous les serveurs multimédias activés, additionnées ; ne nomme personne",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Utilisateurs dont la liste à regarder contient le titre",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Noms d'utilisateur des utilisateurs dont la liste à regarder contient le titre",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Indique si la liste à regarder d'un utilisateur contient le titre",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Indique si la liste à regarder de l'un des demandeurs du titre le contient",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "Date à laquelle Scryer a vu le titre pour la première fois dans une liste à regarder",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Fournisseurs dont les listes à regarder contiennent actuellement le titre",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Utilisateurs qui ont marqué le sujet comme favori sur Jellyfin ou Emby",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Noms d'utilisateur des utilisateurs qui ont marqué le sujet comme favori sur Jellyfin ou Emby",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Indique si un utilisateur a marqué le sujet comme favori sur Jellyfin ou Emby",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Indique si l'un des demandeurs du titre a marqué le sujet comme favori sur Jellyfin ou Emby",
  "settings.refLifecycleFactsSeasonProgress":
    "Une entrée par saison dans la portée, indiquant où en sont ses spectateurs, hors spéciaux",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Saison de l'épisode le plus avancé qu'un des demandeurs du titre a lu ou lit actuellement",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Numéro de l'épisode le plus avancé qu'un des demandeurs du titre a lu ou lit actuellement, au sein de sa saison",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Part des épisodes diffusés de cette saison la plus avancée que le demandeur a lus, de 0 à 100 ; inconnue lorsque la saison contient un épisode dont la diffusion ne peut pas être déterminée",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Saison de l'épisode qu'un demandeur a lu ou lit le plus récemment",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Numéro de l'épisode qu'un demandeur a lu ou lit le plus récemment, au sein de sa saison",
  "settings.refLifecycleFactsWatchProgressByUser":
    "Une entrée par utilisateur lié ayant lu un épisode dans la portée, indiquant où il en est",
  "settings.refLifecycleFileAudioCodec":
    "Codec audio du flux audio principal du fichier",
  "settings.refLifecycleFileAudioChannels": "Nombre de canaux audio",
  "settings.refLifecycleFileAudioBitrateKbps": "Débit audio en kbit/s",
  "settings.refLifecycleFileVideoBitrateKbps": "Débit vidéo en kbit/s",
  "settings.refLifecycleFileVideoBitDepth": "Profondeur de bits vidéo",
  "settings.refLifecycleFileVideoHdrFormat":
    "Format HDR de la vidéo, comme HDR10 ou Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— Une entrée par note externe dans input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— Une entrée par note externe dans input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— Une entrée par spectateur dans input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— Une entrée par spectateur dans input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID de l'utilisateur Scryer.",
  "settings.refLifecycleWatcherUsername":
    "Nom d'utilisateur de l'utilisateur Scryer",
  "settings.refLifecycleWatcherLastPlayedAt":
    "Date de sa dernière lecture du sujet ; null lorsqu'une de ses lectures n'a pas d'heure",
  "settings.refLifecycleWatcherPlayCount":
    "Nombre de fois qu'il a lu le sujet, additionné sur tous les serveurs multimédias",
  "settings.refLifecycleSectionSeasonProgress":
    "— Une entrée par saison dans input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— Une entrée par saison dans input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— Une entrée par spectateur dans input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— Une entrée par spectateur dans input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "Le numéro de saison",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Épisodes de la saison déjà diffusés ; null lorsqu'un de ses épisodes a une diffusion qui ne peut pas être déterminée",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "Le plus grand nombre d'épisodes diffusés de la saison qu'un demandeur a lus ; null lorsque personne n'a demandé le titre ou que le nombre d'épisodes diffusés est null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "L'épisode le plus élevé de la saison qu'un demandeur a lu ou lit actuellement, quelle que soit sa date de diffusion ; null si aucun ne l'a fait",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Épisodes diffusés de la saison qu'un utilisateur lié a lus ; null lorsque le nombre d'épisodes diffusés est null",
  "settings.refLifecycleWatchProgressUserId": "ID de l'utilisateur Scryer.",
  "settings.refLifecycleWatchProgressUsername":
    "Nom d'utilisateur de l'utilisateur Scryer",
  "settings.refLifecycleWatchProgressIsRequester":
    "Indique si l'utilisateur a demandé le titre",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Épisodes de la portée que l'utilisateur a lus, diffusés ou non",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Saison de l'épisode le plus avancé que l'utilisateur a lu ou lit actuellement",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Numéro de l'épisode le plus avancé que l'utilisateur a lu ou lit actuellement, au sein de sa saison",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Saison de la lecture la plus récente de l'utilisateur, épisode en cours de lecture compris ; null lorsqu'une de ses lectures n'a pas d'heure",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Numéro d'épisode de la lecture la plus récente de l'utilisateur, épisode en cours de lecture compris ; null lorsqu'une de ses lectures n'a pas d'heure",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "Date à laquelle l'utilisateur a lu pour la dernière fois un épisode de la portée, ou a été vu en train d'en lire un ; null lorsqu'une de ses lectures n'a pas d'heure",
  "settings.refLifecycleRatingSource": "Source de la note",
  "settings.refLifecycleRatingValue":
    "La note sur l'échelle propre à la source, lorsque la source en fournit une",
  "settings.refLifecycleRatingNormalized":
    "La note sur l'échelle commune de Scryer, comparable entre les sources",
  "settings.refLifecycleRatingVotes":
    "Nombre de votes derrière la note, lorsque la source en fournit un",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Durée en minutes ; absente lorsque le fournisseur de métadonnées n'a fourni aucune valeur",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Langue d'origine ; absente lorsque le fournisseur de métadonnées n'a fourni aucune valeur",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Statut de la série tel que fourni par le fournisseur ; absent pour un film, ou lorsque le fournisseur n'a fourni aucune valeur",
  "settings.refLifecycleFactsFirstAiredValue":
    "Date de première diffusion (AAAA-MM-JJ), une date et non un horodatage ; absente pour un film, ou lorsque le fournisseur n'a fourni aucune valeur",
  "settings.refLifecycleFactsNetworkValue":
    "Nom de la chaîne ; absent lorsque le fournisseur n'a fourni aucune valeur",
  "settings.refLifecycleFactsStudioValue":
    "Nom du studio ; absent lorsque le fournisseur n'a fourni aucune valeur",
  "settings.refLifecycleFactsCountryValue":
    "Pays d'origine ; absent lorsque le fournisseur n'a fourni aucune valeur",
  "settings.refLifecycleFactsPopularityValue":
    "Score de popularité ; absent lorsque le fournisseur n'a fourni aucune valeur",
  "settings.refLifecycleFactsReleaseDateValue":
    "Date de sortie (AAAA-MM-JJ) : la date de sortie la plus ancienne que Scryer connaît pour le film, de tout type et sur tout marché. Absente pour une série, ou lorsque les dates de sortie récupérées n'en contiennent aucune ; inconnue avec le motif not_yet_collected tant que le film n'a pas de date et que ses dates de sortie n'ont pas été récupérées",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Nombre de jours entiers depuis l'ajout du sujet, calculé par rapport à l'horloge d'évaluation",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Hauteur en pixels du flux vidéo le plus haut parmi les fichiers ; absente lorsqu'aucun fichier n'en indique. Inconnue avec le motif not_yet_collected tant que chaque fichier du titre n'a pas une analyse terminée, y compris un fichier dont l'analyse a échoué ou doit être examinée",
  "settings.refLifecycleFactsSeasonCountValue":
    "Saisons de la liste complète des épisodes de la série, hors spéciaux, quel que soit le sujet ; absent pour les films, inconnu avec le motif episode_store_unreadable lorsque le stockage des épisodes n'a pas pu être lu, et avec le motif episode_list_empty lorsque la série n'a encore aucun épisode régulier enregistré",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Épisodes réguliers dont la date de diffusion est antérieure ou égale au jour d'évaluation ; un épisode sans date de diffusion compte comme non diffusé. Absent pour les films, inconnu avec le motif episode_store_unreadable lorsque le stockage des épisodes n'a pas pu être lu, et avec le motif episode_list_empty lorsque la série n'a encore aucun épisode régulier enregistré",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Épisodes réguliers sans date de diffusion ou avec une date postérieure au jour d'évaluation ; absent pour les films, inconnu avec le motif episode_store_unreadable lorsque le stockage des épisodes n'a pas pu être lu, et avec le motif episode_list_empty lorsque la série n'a encore aucun épisode régulier enregistré",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Épisodes réguliers diffusés, surveillés et sans fichier ; absent pour les films, inconnu avec le motif episode_store_unreadable lorsque le stockage des épisodes n'a pas pu être lu, et avec le motif episode_list_empty lorsque la série n'a encore aucun épisode régulier enregistré",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Pourcentage des épisodes diffusés qui ont un fichier ; absent avec le motif no_aired_episode lorsque rien n'a été diffusé, inconnu avec le motif episode_store_unreadable lorsque le stockage des épisodes n'a pas pu être lu, et avec le motif episode_list_empty lorsque la série n'a encore aucun épisode régulier enregistré",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Numéro de saison régulière le plus élevé ; absent pour les films ou une série sans saison, inconnu avec le motif episode_store_unreadable lorsque le stockage des épisodes n'a pas pu être lu, et avec le motif episode_list_empty lorsque la série n'a encore aucun épisode régulier enregistré",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Date de diffusion (AAAA-MM-JJ) de l'épisode régulier le plus récemment diffusé ; absente avec le motif no_aired_episode lorsque rien n'a été diffusé, inconnue avec le motif episode_store_unreadable lorsque le stockage des épisodes n'a pas pu être lu, et avec le motif episode_list_empty lorsque la série n'a encore aucun épisode régulier enregistré",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Date de diffusion la plus proche (AAAA-MM-JJ) après le jour d'évaluation ; absente avec le motif no_scheduled_episode lorsqu'aucun épisode n'est prévu, inconnue avec le motif episode_store_unreadable lorsque le stockage des épisodes n'a pas pu être lu, et avec le motif episode_list_empty lorsque la série n'a encore aucun épisode régulier enregistré",
  "settings.refLifecycleFactsGenresValue":
    "Noms de genres ; inconnus avec le motif metadata_unreadable lorsque les métadonnées enregistrées n'ont pas pu être lues",
  "settings.refLifecycleFactsRatingValue":
    "Résumé de note ; absent lorsqu'aucune source n'a noté le titre, inconnu avec le motif metadata_unreadable lorsque le stockage des notes n'a pas pu être lu",
  "settings.refLifecycleFactsRatingsValue":
    "Une entrée par note externe ; inconnu avec le motif metadata_unreadable lorsque le stockage des notes n'a pas pu être lu",
  "settings.refLifecycleFactsAgeRating":
    "Âge minimal selon les classifications de contenu enregistrées du titre",
  "settings.refLifecycleFactsCertifications":
    "Toutes les classifications des classifications de contenu enregistrées du titre ; voir input.facts.certifications[] ci-dessous",
  "settings.refLifecycleFactsCertificationLabel":
    "Libellé de classification américaine (par exemple G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "Ce libellé sous forme de nombre, du plus bas au plus haut, pour que les règles puissent comparer plutôt que lister des libellés",
  "settings.refLifecycleFactsAwardCount":
    "Nombre de récompenses remportées par le titre, d'après ses métadonnées enregistrées",
  "settings.refLifecycleFactsAwards":
    "Toutes les récompenses remportées par le titre ; voir input.facts.awards[] ci-dessous",
  "settings.refLifecycleFactsAgeRatingValue":
    "Âge minimal indiqué par les classifications de contenu enregistrées, la classification américaine en priorité ; absent avec le motif no_age_rating lorsqu'aucune n'en indique, inconnu avec le motif metadata_not_stored tant que les métadonnées du titre n'ont pas été enregistrées depuis que Scryer les conserve, ou de nouveau après une nouvelle correspondance, et avec le motif metadata_unreadable lorsque le stockage n'a pas pu être lu",
  "settings.refLifecycleFactsCertificationsValue":
    "Une entrée par classification ; absent avec le motif no_certifications lorsqu'il n'y en a aucune, inconnu avec le motif metadata_not_stored tant que les métadonnées du titre n'ont pas été enregistrées depuis que Scryer les conserve, ou de nouveau après une nouvelle correspondance, et avec le motif metadata_unreadable lorsque le stockage n'a pas pu être lu",
  "settings.refLifecycleFactsCertificationLabelValue":
    "Le libellé de classification américaine ; absent avec le motif no_us_certification lorsqu'il n'y en a aucun, inconnu avec le motif metadata_not_stored tant que les métadonnées du titre n'ont pas été enregistrées depuis que Scryer les conserve, ou de nouveau après une nouvelle correspondance, et avec le motif metadata_unreadable lorsque le stockage n'a pas pu être lu",
  "settings.refLifecycleFactsCertificationRankValue":
    "Ce libellé sous forme de nombre, du plus bas au plus haut ; absent avec le motif no_us_certification lorsqu'il n'y a pas de libellé américain et unrankable_certification lorsque Scryer ne le classe pas, inconnu avec le motif metadata_not_stored tant que les métadonnées du titre n'ont pas été enregistrées depuis que Scryer les conserve, ou de nouveau après une nouvelle correspondance, et avec le motif metadata_unreadable lorsque le stockage n'a pas pu être lu",
  "settings.refLifecycleFactsAwardCountValue":
    "Nombre de récompenses remportées ; zéro connu lorsqu'il n'en a remporté aucune, inconnu avec le motif metadata_not_stored tant que les métadonnées du titre n'ont pas été enregistrées depuis que Scryer les conserve, ou de nouveau après une nouvelle correspondance, et avec le motif metadata_unreadable lorsque le stockage n'a pas pu être lu",
  "settings.refLifecycleFactsAwardsValue":
    "Une entrée par récompense remportée ; liste vide connue lorsqu'il n'en a remporté aucune, inconnu avec le motif metadata_not_stored tant que les métadonnées du titre n'ont pas été enregistrées depuis que Scryer les conserve, ou de nouveau après une nouvelle correspondance, et avec le motif metadata_unreadable lorsque le stockage n'a pas pu être lu",
  "settings.refLifecycleSectionCertifications":
    "— Une entrée par classification dans input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— Une entrée par classification dans input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— Une entrée par récompense remportée dans input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— Une entrée par récompense remportée dans input.observations.awards.value",
  "settings.refLifecycleCertCountry": "Pays qui a délivré la classification",
  "settings.refLifecycleCertValue":
    "La classification elle-même (par exemple PG-13)",
  "settings.refLifecycleCertSource": "Provenance de la classification",
  "settings.refLifecycleAwardName": "Nom de la récompense",
  "settings.refLifecycleAwardId":
    "Identifiant Wikidata de la récompense (par exemple Q102427)",
  "settings.refLifecycleAwardYear":
    "Année d'obtention de la récompense, si elle est connue",
  "settings.refLifecycleAwardRecipient":
    "Lauréat : le titre lui-même, ou la personne récompensée pour le titre",
  "settings.refLifecycleAwardRecipientId": "Identifiant Wikidata du lauréat",
  "settings.refLifecycleAwardGivenTo":
    "work lorsque le titre l'a remportée, person lorsqu'une personne l'a remportée pour le titre",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Lectures par tous les comptes sur tous les serveurs multimédias activés, liés ou non à un utilisateur Scryer, additionnées. Inconnu avec le motif audience_not_read tant que tous les comptes n'ont pas été lus récemment, et avec les motifs habituels des données de visionnage dès que celles-ci sont inconnues.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "Identifiants des utilisateurs dont la liste à regarder contient le titre. Une liste à regarder est la liste Plex, Trakt, TMDb ou MDBList propre à un utilisateur, activée et connectée, sa liste « à regarder » Simkl ou MyAnimeList, ou sa liste « planning » AniList. Inconnu avec le motif watchlist_not_synced tant qu'une liste à regarder n'a jamais été synchronisée, a échoué la dernière fois, est désactivée, est configurée pour ne pas se synchroniser ou a perdu son compte, et avec le motif watchlist_stale tant que l'une d'elles n'a pas été synchronisée récemment.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Noms d'utilisateur des utilisateurs dont la liste à regarder contient le titre ; inconnu avec le motif user_not_found lorsque l'un d'eux n'existe plus, et avec le motif watchlist_not_synced ou watchlist_stale tant qu'une liste à regarder n'a pas été synchronisée récemment",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "Vrai lorsque la liste à regarder d'un utilisateur contient le titre ; inconnu avec le motif watchlist_not_synced ou watchlist_stale tant qu'une liste à regarder n'a pas été synchronisée récemment",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "Vrai lorsque la liste à regarder d'un demandeur contient le titre ; absent avec le motif title_not_requested lorsque personne ne l'a demandé, inconnu avec le motif watchlist_not_synced ou watchlist_stale tant qu'une liste à regarder n'a pas été synchronisée récemment",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "Horodatage RFC3339 du moment où Scryer a vu le titre pour la première fois dans une liste à regarder ; absent avec le motif not_on_a_watchlist lorsqu'aucune liste à regarder ne le contient, inconnu avec le motif watchlist_not_synced ou watchlist_stale tant qu'une liste à regarder n'a pas été synchronisée récemment",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Fournisseurs dont les listes à regarder contiennent actuellement le titre ; inconnu avec le motif watchlist_not_synced ou watchlist_stale tant qu'une liste à regarder n'a pas été synchronisée récemment",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "Identifiants des utilisateurs qui ont marqué le sujet comme favori sur un serveur Jellyfin ou Emby activé. Un titre compte chacun de ses favoris ; un favori de série ou de saison compte pour chaque saison et chaque épisode de la série ; un favori d'épisode compte pour cet épisode, sa saison et la série. Scryer ne peut pas lire les favoris Plex : inconnu avec le motif favorites_unsupported lorsque tous les serveurs activés sont Plex, et avec le motif favorite_member_unobservable tant qu'un utilisateur lié n'est visible que via Plex. Inconnu avec le motif favorites_member_not_read tant que les favoris d'un utilisateur lié n'ont pas fait l'objet d'une lecture complète récente, et avec le motif favorites_unreadable lorsque les favoris enregistrés n'ont pas pu être lus. Après une mise à niveau, les données de favoris restent inconnues jusqu'à ce que le premier balayage ait lu les favoris.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Noms d'utilisateur des utilisateurs qui ont marqué le sujet comme favori, comptés comme pour favorited_by_user_ids ; inconnu avec le motif user_not_found lorsque l'un d'eux n'existe plus, et pour les mêmes motifs que favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "Vrai lorsqu'un favori lu depuis Jellyfin ou Emby couvre le sujet, compté comme pour favorited_by_user_ids, que le compte soit lié ou non à un utilisateur Scryer. Faux dès que les favoris de tous les comptes de tous les serveurs Jellyfin et Emby activés ont été lus intégralement récemment et qu'aucun ne couvre le sujet. Inconnu avec le motif audience_favorites_not_read tant qu'un compte d'un tel serveur n'a pas fait l'objet d'une lecture complète récente, avec le motif audience_favorites_unsupported tant qu'un serveur Plex est activé, car les comptes Plex pourraient avoir des favoris que Scryer ne peut pas lire, et avec le motif favorites_unsupported, favorite_member_unobservable ou favorites_unreadable comme pour favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "Vrai lorsqu'un demandeur a marqué le sujet comme favori, compté comme pour favorited_by_user_ids ; absent avec le motif title_not_requested lorsque personne ne l'a demandé, inconnu avec le motif requester_not_linked lorsqu'un demandeur n'a pas de compte de serveur multimédia lié, avec le motif favorites_member_not_read lorsque les favoris d'un demandeur n'ont pas fait l'objet d'une lecture complète récente, et avec le motif favorites_unsupported, favorite_member_unobservable ou favorites_unreadable comme pour favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "Une entrée par saison dans la portée, par numéro de saison. Un épisode lu compte dans la progression d'un spectateur quelle que soit sa date de diffusion ; une saison contenant un épisode dont la diffusion ne peut pas être déterminée a des nombres d'épisodes diffusés et vus à null. Les chiffres des demandeurs sont ceux du meilleur demandeur pris seul, et null lorsque personne n'a demandé le titre. Inconnu avec le motif requester_not_linked ou requester_not_yet_swept lorsqu'un demandeur ne peut pas être observé. Inconnu tant que les signaux de visionnage sont incomplets ou obsolètes, ou qu'un élément lu n'a pas d'utilisateur lié ; absent avec le motif not_a_series pour un film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "La saison et l'épisode les plus élevés qu'un demandeur a lus ou lit actuellement ; revoir un épisode antérieur ne les fait jamais baisser. Absent avec le motif title_not_requested lorsque personne n'a demandé le titre, et avec le motif never_watched lorsqu'aucun demandeur n'a lu ni ne lit un épisode de la portée ; inconnu avec le motif requester_not_linked ou requester_not_yet_swept lorsqu'un demandeur ne peut pas être observé. Inconnu tant que les signaux de visionnage sont incomplets ou obsolètes, ou qu'un élément lu n'a pas d'utilisateur lié ; absent avec le motif not_a_series pour un film.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "Le numéro d'épisode de l'épisode le plus avancé de requester_furthest_season_number, au sein de sa saison. Absent avec le motif title_not_requested lorsque personne n'a demandé le titre, et avec le motif never_watched lorsqu'aucun demandeur n'a lu ni ne lit un épisode de la portée ; inconnu avec le motif requester_not_linked ou requester_not_yet_swept lorsqu'un demandeur ne peut pas être observé. Inconnu tant que les signaux de visionnage sont incomplets ou obsolètes, ou qu'un élément lu n'a pas d'utilisateur lié ; absent avec le motif not_a_series pour un film.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "Les épisodes diffusés de la saison la plus avancée que le demandeur concerné a lus, en pourcentage des épisodes diffusés de la saison. Un épisode en cours de lecture fait avancer la saison la plus avancée, mais ne compte comme lu qu'une fois la lecture enregistrée par un balayage. Inconnu avec le motif episode_air_date_unresolved lorsque cette saison contient un épisode dont la diffusion ne peut pas être déterminée. Absent avec le motif title_not_requested lorsque personne n'a demandé le titre, et avec le motif never_watched lorsqu'aucun demandeur n'a lu ni ne lit un épisode de la portée ; inconnu avec le motif requester_not_linked ou requester_not_yet_swept lorsqu'un demandeur ne peut pas être observé. Inconnu tant que les signaux de visionnage sont incomplets ou obsolètes, ou qu'un élément lu n'a pas d'utilisateur lié ; absent avec le motif not_a_series pour un film.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "La saison de la lecture la plus récente d'un demandeur, épisode en cours de lecture compris. Inconnu avec le motif episode_play_time_missing lorsqu'une de ses lectures n'a pas d'heure. Absent avec le motif title_not_requested lorsque personne n'a demandé le titre, et avec le motif never_watched lorsqu'aucun demandeur n'a lu ni ne lit un épisode de la portée ; inconnu avec le motif requester_not_linked ou requester_not_yet_swept lorsqu'un demandeur ne peut pas être observé. Inconnu tant que les signaux de visionnage sont incomplets ou obsolètes, ou qu'un élément lu n'a pas d'utilisateur lié ; absent avec le motif not_a_series pour un film.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "Le numéro d'épisode de la lecture la plus récente d'un demandeur, épisode en cours de lecture compris, au sein de sa saison. Inconnu avec le motif episode_play_time_missing lorsqu'une de ses lectures n'a pas d'heure. Absent avec le motif title_not_requested lorsque personne n'a demandé le titre, et avec le motif never_watched lorsqu'aucun demandeur n'a lu ni ne lit un épisode de la portée ; inconnu avec le motif requester_not_linked ou requester_not_yet_swept lorsqu'un demandeur ne peut pas être observé. Inconnu tant que les signaux de visionnage sont incomplets ou obsolètes, ou qu'un élément lu n'a pas d'utilisateur lié ; absent avec le motif not_a_series pour un film.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "Une entrée par utilisateur lié ayant lu un épisode de la portée, par identifiant d'utilisateur. Inconnu avec le motif user_not_found lorsque l'un d'eux n'existe plus. Inconnu tant que les signaux de visionnage sont incomplets ou obsolètes, ou qu'un élément lu n'a pas d'utilisateur lié ; absent avec le motif not_a_series pour un film.",
  "settings.refLifecycleFileAudioLanguages":
    "Langues audio présentes dans le fichier",
  "settings.refLifecycleFileSubtitleLanguages":
    "Langues de sous-titres présentes dans le fichier",
  "settings.refLifecycleFileAddedAt":
    "Horodatage RFC3339 de l'ajout du fichier",
  "settings.refLifecycleFactsSeriesMovies":
    "Films liés à la chronologie de cette série, chacun avec ses propres étiquettes. Présent uniquement pour les séries : la clé est entièrement absente pour un sujet film, et vide connue pour une série sans film lié. add_tags et remove_tags n'y écrivent jamais ; ils agissent sur le titre du sujet.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "Une entrée par film lié ; voir input.observations.series_movies.value[] ci-dessous",
  "settings.refLifecycleSectionSeriesMovies":
    "— Une entrée par film lié dans input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— Une entrée par film lié dans input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId": "Identifiant du lien film de série",
  "settings.refLifecycleSeriesMovieName": "Titre du film lié",
  "settings.refLifecycleSeriesMovieYear":
    "Année de sortie du film lié, si elle est connue",
  "settings.refLifecycleSeriesMovieMonitored":
    "Indique si l'acquisition est activée pour ce film lié",
  "settings.refLifecycleSeriesMovieHasFile":
    "Indique si ce film lié a un fichier sur le disque",
  "settings.refLifecycleSeriesMovieTags":
    "Étiquettes définies par l'utilisateur sur ce film lié, issues du même registre que les étiquettes de titre. Un film de série porte ses propres étiquettes ; il n'hérite pas de celles de la série.",
  "settings.ruleBuilderModeLabel": "Éditeur",
  "settings.ruleBuilderModeSimple": "Simple",
  "settings.ruleBuilderUnavailable":
    "La source de cette règle a été modifiée à la main ou ne provient pas de l'éditeur simple ; elle ne peut donc être modifiée qu'en Rego.",
  "settings.ruleBuilderEditAsRego": "Modifier en Rego",
  "settings.ruleBuilderEditAsRegoTitle": "Modifier cette règle en Rego ?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Une fois le code modifié, la règle doit rester en mode Avancé et ne peut plus être ouverte en mode Simple, même après l'avoir enregistrée.",
  "settings.ruleBuilderIncomplete":
    "Certains choix sont incomplets. Corrigez les éléments signalés dans l'éditeur, puis enregistrez.",
  "settings.ruleBuilderConditions": "Conditions",
  "settings.ruleBuilderJoinAll": "Toutes les conditions correspondent",
  "settings.ruleBuilderJoinAny": "Au moins une condition correspond",
  "settings.ruleBuilderAddCondition": "Ajouter une condition",
  "settings.ruleBuilderActionSubject": "Agit sur",
  "settings.ruleBuilderAction": "Action",
  "settings.ruleBuilderActionPlaceholder": "Choisir une action",
  "settings.ruleBuilderActionConditions": "Uniquement si",
  "settings.ruleBuilderActionConditionsHelp":
    "Cette action ne s'exécute que si ces conditions correspondent aussi, en plus des conditions de la règle. Les autres actions ne sont pas affectées.",
  "settings.ruleBuilderAddActionCondition":
    "Ajouter une condition pour cette action uniquement",
  "settings.ruleBuilderAddAction": "Ajouter une action",
  "settings.ruleBuilderProblemActionRequired": "Choisissez une action.",
  "settings.ruleBuilderFact": "Donnée",
  "settings.ruleBuilderFactPlaceholder": "Choisir une donnée",
  "settings.ruleBuilderOperator": "Comparaison",
  "settings.ruleBuilderValue": "Valeur",
  "settings.ruleBuilderDays": "Jours",
  "settings.lifecycleBuilderActionsHelp":
    "Les actions s'exécutent dans l'ordre indiqué. Les actions incompatibles sont désactivées dès qu'une action en conflit est choisie.",
  "settings.ruleBuilderOutputConflict": "Incompatible avec {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder":
    "Choisir un profil de qualité",
  "settings.ruleBuilderUserPlaceholder": "Choisir un utilisateur",
  "settings.ruleBuilderListPlaceholder": "Choisir une liste",
  "settings.lifecycleBuilderLibraryPlaceholder": "Choisir une bibliothèque",
  "settings.lifecycleBuilderRootPlaceholder": "Choisir un dossier racine",
  "settings.ruleBuilderTagsPlaceholder": "Choisir des étiquettes",
  "settings.ruleBuilderNoTags": "Aucune étiquette n'a encore été créée.",
  "settings.ruleBuilderOpIsTrue": "est vrai",
  "settings.ruleBuilderOpIsFalse": "est faux",
  "settings.ruleBuilderOpEquals": "est égal à",
  "settings.ruleBuilderOpNotEquals": "est différent de",
  "settings.ruleBuilderOpGreaterThan": "est supérieur à",
  "settings.ruleBuilderOpGreaterOrEqual": "est au moins",
  "settings.ruleBuilderOpLessThan": "est inférieur à",
  "settings.ruleBuilderOpLessOrEqual": "est au plus",
  "settings.ruleBuilderOpContains": "contient",
  "settings.ruleBuilderOpNotContains": "ne contient pas",
  "settings.ruleBuilderOpIsEmpty": "est vide",
  "settings.ruleBuilderOpIsNotEmpty": "n'est pas vide",
  "settings.ruleBuilderOpMoreThanDaysAgo": "il y a plus de N jours",
  "settings.ruleBuilderOpLessThanDaysAgo": "il y a moins de N jours",
  "settings.ruleBuilderOpHasValue": "a une valeur",
  "settings.ruleBuilderOpHasNoValue": "n'a pas de valeur",
  "settings.ruleBuilderProblemNoConditions": "Ajoutez au moins une condition.",
  "settings.ruleBuilderOpIsOneOf": "est l'un de",
  "settings.ruleBuilderOpIsNotOneOf": "n'est aucun de",
  "settings.ruleBuilderOpContainsAny": "contient l'un de",
  "settings.ruleBuilderOpContainsNone": "ne contient aucun de",
  "settings.ruleBuilderValues": "Valeurs",
  "settings.ruleBuilderValuesPerLine": "Une valeur par ligne",
  "settings.ruleBuilderProblemNoOutputs": "Choisissez au moins un résultat.",
  "settings.ruleBuilderProblemFactRequired": "Choisissez une donnée.",
  "settings.ruleBuilderProblemFactUnknown":
    "Cette donnée n'est pas disponible pour cette règle.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Choisissez une comparaison pour cette donnée.",
  "settings.ruleBuilderProblemValueRequired": "Saisissez une valeur.",
  "settings.ruleBuilderProblemValueNotNumber": "Saisissez un nombre.",
  "settings.ruleBuilderProblemValueNotDays":
    "Saisissez un nombre entier de jours, jusqu'à 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "Cette valeur contient des caractères qu'une règle ne peut pas contenir.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Chaque entrée ne peut figurer qu'une seule fois.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "Cette option n'est pas disponible pour cette règle.",
  "settings.ruleBuilderProblemOutputsConflict":
    "Cette option ne peut pas être combinée avec une autre option choisie.",
  "settings.ruleBuilderProblemOutputRequired":
    "Choisissez l'une des options suivantes : {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Saisissez un nombre entier.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "Ce nombre est hors de la plage autorisée.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Choisissez l'une des valeurs proposées.",
  "settings.ruleBuilderProblemValueInvalid":
    "Cette valeur contient des caractères non autorisés ici.",
  "settings.ruleBuilderProblemValueTooLong": "Cette valeur est trop longue.",
  "settings.ruleBuilderProblemValueTooMany":
    "Cette liste contient trop d'entrées.",
  "settings.ruleBuilderProblemOutputUnknown":
    "Cette règle nomme une option inconnue de cette version.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "Cette option nécessite aussi {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "N'est plus proposé : {{values}}. La règle le conserve jusqu'à ce que vous en choisissiez un autre.",
  "settings.ruleBuilderSchemaLoading":
    "Chargement de l'éditeur simple. L'éditeur Rego fonctionne en attendant.",
  "settings.ruleBuilderSchemaFailed":
    "L'éditeur simple n'a pas pu être chargé. Modifiez la règle en Rego, ou rouvrez la page pour réessayer.",
  "settings.scoringBuilderOutputs": "Score",
  "settings.scoringBuilderOutputsHelp":
    "Choisissez une option : ajouter des points au score de la release, ou bloquer la release. Le code nomme l'entrée de score dans les traces de décision.",
  "settings.scoringBuilderAdjustScore": "Ajuster le score",
  "settings.scoringBuilderBlock": "Bloquer la release",
  "settings.scoringBuilderCode": "Code",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Points",
  "settings.requestBuilderOutputs": "Décision et modifications",
  "settings.requestBuilderOutputsHelp":
    "Choisissez au plus un vote : approuver, refuser ou mettre en attente d'examen. Une règle peut aussi modifier ce qu'écrit une approbation, ajouter des étiquettes ou envoyer une notification, avec ou sans vote. Des codes de motif peuvent accompagner chacune de ces options.",
  "settings.requestBuilderMonitorPlaceholder": "Choisir la surveillance",
  "settings.requestBuilderLanguagesPlaceholder": "Choisir des langues",
  "settings.requestDeclaredActionsTitle": "Ce que cette règle peut faire",
  "settings.requestDeclaredActionsNone": "Rien de déclaré",
  "settings.requestRuleWarningsTitle": "Avertissements",
  "settings.requestRuleWarningLocation": "Ligne {{line}}, colonne {{column}} :",
  "settings.requestBuilderOriginManual": "Demandé manuellement",
  "settings.requestBuilderOriginPublicList": "Depuis une liste publique",
  "settings.requestBuilderOriginPersonalList": "Depuis une liste personnelle",
  "settings.lifecycleDeclaredActionsNone": "Aucune action",
  "settings.lifecycleDecidedActionsNone": "Aucune action",
  "settings.lifecycleRuleWarningsTitle": "Avertissements",
  "settings.lifecycleRuleWarningLocation":
    "Ligne {{line}}, colonne {{column}} :",
  "settings.refLifecycleOutputFlagHeads":
    "Les actions sans valeur sont des booléens : définissez-les avec if, et l'action s'applique lorsque le corps est vérifié. Pour le titre : unmonitor, monitor, search, fetch_subtitles, delete_files et delete_title. Pour une saison d'une série : monitor_season, unmonitor_season, delete_season_files et fetch_season_subtitles. Pour un épisode : monitor_episode, unmonitor_episode, delete_episode_files et fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Les actions avec valeur affectent un littéral avec :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season et notify_episode prennent une chaîne ; add_tags et remove_tags prennent une liste de chaînes. Une chaîne else peut choisir entre des littéraux ; une valeur calculée est rejetée.",
  "settings.refLifecycleOutputHelpers":
    "Tout autre nom de règle est une règle utilitaire personnelle. Elle n'a d'effet que si une action, unknown ou reasons l'utilise.",
  "settings.refLifecycleActionsTitle": "Actions",
  "settings.refLifecycleActionsOrder":
    "Scryer applique les actions d'un sujet dans cet ordre, quel que soit l'ordre dans lequel la source les liste : {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) renvoie le nombre de jours entiers entre un horodatage RFC3339 et l'heure d'évaluation ; days_since(input.facts.added_at) > 180 signifie donc ajouté il y a plus de 180 jours.",
  "settings.refLifecycleActionsNotify":
    "notify envoie son message une fois, après que les autres actions de la règle ont réellement modifié quelque chose, ou immédiatement lorsque notify est la seule action de la règle. Rien n'est envoyé si toutes les actions étaient déjà en place. Les aperçus et les simulations ne l'envoient jamais.",
  "settings.refLifecycleActionsConflicts":
    "Des actions en conflit sont retenues avec un motif au lieu d'appliquer l'une ou l'autre. Cela concerne un même sujet, comme monitor avec unmonitor ou une même étiquette à la fois ajoutée et retirée, mais aussi un titre face à ses saisons ou épisodes et une saison face à ses épisodes, comme surveiller une série tout en supprimant les fichiers de l'une de ses saisons.",
  "settings.refLifecycleTagActionsTitle": "Actions sur les étiquettes",
  "settings.refLifecycleTagActionsNote":
    "add_tags et remove_tags écrivent des étiquettes utilisateur sur le titre correspondant. Chaque libellé doit exister dans le registre d'étiquettes qu'un administrateur gère dans les paramètres, et les libellés sont stockés en minuscules — une règle nommant une étiquette supprimée ensuite est retenue avec tag_not_defined au lieu de l'écrire.",
  "settings.refLifecycleTagOscillationNote":
    "Deux règles qui écrivent des modifications opposées pour le même libellé sur le même titre retiennent les deux candidats avec tag_patch_conflict plutôt que de laisser gagner la dernière exécutée. Une règle qui ajoute un libellé et une autre qui le retire lors d'une exécution ultérieure ne sont pas détectées ainsi : c'est une erreur de conception qui fait basculer l'étiquette indéfiniment ; limitez donc leur portée pour qu'elles ne puissent pas correspondre toutes les deux.",
  "settings.lifecycleTemplateGallery": "Modèles de départ",
  "settings.lifecycleTemplateApply": "Utiliser le modèle",
  "settings.lifecycleTemplateFacetMovie": "Films",
  "settings.lifecycleTemplateFacetShow": "Séries",
  "settings.lifecycleTemplateGraceBadge": "Délai de grâce de {{count}} jours",
  "settings.lifecycleTemplateNoGraceBadge": "Sans délai de grâce",
  "settings.lifecycleTemplateNeedsProfileBadge": "Indiquer un profil cible",
  "settings.lifecycleTemplateDeadWantedTitle": "Éléments recherchés sans suite",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Titres toujours surveillés pour lesquels aucun fichier n'est jamais arrivé. Les données sont des valeurs simples : un titre dont Scryer ne voit pas l'état de surveillance ou de fichier est donc retenu au lieu de correspondre. Après un délai de grâce de 30 jours, la surveillance de la portée est arrêtée et rien de ce qui est déjà sur le disque n'est touché.",
  "settings.lifecycleTemplateLibraryAgingTitle":
    "Vieillissement de la bibliothèque",
  "settings.lifecycleTemplateLibraryAgingDescription":
    "Attention : ce modèle supprime le titre et ses fichiers. Tout ce qui possède un fichier finit par sortir, sauf s'il porte l'étiquette « keep ». Un délai de grâce de 180 jours s'applique d'abord, et les verrous de l'instance ainsi que l'armement propre à cette règle doivent encore concorder avant toute suppression.",
  "settings.lifecycleTemplateAddedLongAgoTitle":
    "Ajoutés il y a plus de 180 jours",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Correspond aux titres ajoutés il y a plus de 180 jours. La surveillance de la portée est arrêtée et les fichiers restent. Un titre sans date d'ajout enregistrée ne correspond pas.",
  "settings.lifecycleTemplateOversizedTitle": "Releases surdimensionnées",
  "settings.lifecycleTemplateOversizedDescription":
    "Titres dont les fichiers totalisent plus de 40 Go. Bascule le titre sur un profil de qualité nommé et relance la recherche. Remplacez l'exemple « Compact 1080p » par l'un de vos profils avant d'enregistrer.",
  "settings.lifecycleTemplateFourKPurgeTitle": "Purge 4K",
  "settings.lifecycleTemplateFourKPurgeDescription":
    "Tout titre possédant un fichier 2160p. Après un délai de grâce de 7 jours, il bascule sur un profil de qualité nommé et la recherche est relancée. Remplacez l'exemple « Compact 1080p » dans la source par l'un de vos profils avant d'enregistrer.",
  "settings.lifecycleTemplateRequestedExpiryTitle":
    "Expiration des médias demandés",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    "Attention : ce modèle supprime le titre et ses fichiers. Les titres issus d'une demande sortent après 120 jours, sauf s'ils portent l'étiquette « keep ».",
  "settings.lifecycleTemplateDepartedRequesterTitle": "Demandeur parti",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    "Attention : ce modèle supprime le titre et ses fichiers. Il correspond aux titres demandés par un utilisateur nommé — remplacez l'exemple « departed-user » par le nom d'utilisateur voulu avant d'enregistrer, sinon il ne correspondra à rien.",
  "settings.lifecycleTemplateSystemAddedTitle": "Nettoyage des ajouts système",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Titres découverts par une analyse plutôt qu'ajoutés par une personne, et qui possèdent un fichier. Après 60 jours, la surveillance de la portée est arrêtée et les fichiers restent en place.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Vu par tous ceux qui l'ont demandé",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Attention : ce modèle supprime le titre et ses fichiers. Il correspond aux films demandés que tous leurs demandeurs ont désormais lus, après un délai de grâce de 30 jours. Films uniquement : Scryer enregistre les lectures par film et par épisode, jamais par série ; une série est donc retenue au lieu de correspondre. Il est aussi retenu dès qu'un demandeur n'a pas de compte de serveur multimédia lié, ou que la dernière synchronisation des signaux date de plus de 48 heures — une vue partielle des visionnages ne justifie pas une suppression.",
  "settings.lifecycleTemplateExpiredLeasesTitle": "Baux de demande expirés",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Attention : ce modèle supprime le titre et ses fichiers. Il correspond aux titres dont tous les baux de demande sont arrivés à terme, après un délai de grâce de 7 jours. Un bail qui n'a pas encore commencé — le titre n'a pas été importé — n'est pas touché, pas plus qu'un titre qui n'a jamais eu de bail.",
  "settings.lifecycleTemplateNoProfileTitle": "Aucun profil de qualité",
  "settings.lifecycleTemplateNoProfileDescription":
    "Titres sans profil de qualité attribué. Ajoute l'étiquette needs-review pour qu'une personne choisisse un profil ; rien d'autre ne change.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Garder les 3 épisodes téléchargés les plus récents",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Attention : ce modèle à l'échelle de l'épisode arrête la surveillance et supprime les épisodes téléchargés classés plus anciens que les trois plus récents par date de diffusion. Les spéciaux, les épisodes à venir, les fichiers manquants et les dates non résolues ne reçoivent pas de rang et ne correspondent donc pas. Les épisodes protégés occupent toujours des places parmi les trois plus récents.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Garder les 2 saisons téléchargées les plus récentes",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Attention : ce modèle à l'échelle de la saison arrête la surveillance et supprime les fichiers des saisons classées plus anciennes que les deux plus récentes, selon l'épisode téléchargé éligible le plus récent de chaque saison. Les spéciaux, les épisodes à venir, les fichiers manquants et les dates non résolues ne reçoivent pas de rang ; les saisons protégées occupent toujours des places.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Retiré de toutes les listes",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Titres retirés par toutes les listes, publiques ou personnelles, une fois chaque départ traité et le dernier datant de plus de 30 jours. La surveillance de la portée est arrêtée et les fichiers restent en place.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Ajouté par une liste et jamais regardé",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Ajoute l'étiquette needs-review aux titres ajoutés par une liste il y a plus de 90 jours et que personne n'a lus. Retenu dès que la vue des visionnages est incomplète. Rien n'est supprimé.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Saison suivante dès qu'un demandeur en est à 80 %",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Surveille une saison dès qu'un demandeur a atteint 80 % des épisodes diffusés de la saison précédente, par exemple l'épisode 8 sur 10, ce qui lance aussi sa recherche. Cela se produit environ 15 minutes après que le demandeur a commencé cet épisode. Demandez seulement la première saison, et chaque saison suivante suit au fil du visionnage. Une saison que le demandeur a déjà terminée n'est pas touchée. Retenu dès que la vue des visionnages est incomplète. Rien n'est supprimé.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr : Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "Pour les séries ajoutées avec le type de surveillance « Épisode pilote ». Dès qu'un spectateur commence le pilote, le reste de la saison 1 est surveillé, et chaque saison suivante est surveillée dès qu'un spectateur est à deux épisodes de la fin de la saison précédente. Surveiller une saison lance aussi sa recherche. Cela se produit environ 15 minutes après le début de cet épisode. Une saison que quelqu'un a déjà terminée n'est pas touchée. Retenu dès que la vue des visionnages est incomplète. Rien n'est supprimé.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr : First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "Pour les séries ajoutées avec le type de surveillance « Première saison ». Chaque saison suivante est surveillée dès qu'un spectateur est à deux épisodes de la fin de la saison précédente, ce qui lance aussi sa recherche. Cela se produit environ 15 minutes après le début de cet épisode. Une saison déjà entièrement surveillée, ou que quelqu'un a déjà terminée, n'est pas touchée. Retenu dès que la vue des visionnages est incomplète. Rien n'est supprimé.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr : All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "Pour les séries ajoutées avec le type de surveillance « Premier épisode de chaque saison ». Dès qu'un spectateur commence le premier épisode d'une saison, le reste de cette saison est surveillé, ce qui lance aussi sa recherche. Cela se produit environ 15 minutes après le début de cet épisode. Une saison que quelqu'un a déjà terminée n'est pas touchée. Retenu dès que la vue des visionnages est incomplète. Rien n'est supprimé.",
  "lists.providerSettings.heading": "Paramètres du fournisseur",
  "lists.providerSettings.copy":
    "Partagés par toutes les listes de ce fournisseur sur ce serveur.",
  "lists.providerSettings.required": "Obligatoire",
  "lists.providerSettings.secretStored": "Enregistré",
  "lists.providerSettings.secretEmpty": "Non défini",
  "lists.providerSettings.secretPlaceholder":
    "Laissez vide pour conserver la valeur enregistrée",
  "lists.providerSettings.clearSecret": "Effacer",
  "lists.providerSettings.keepSecret": "Conserver",
  "lists.providerSettings.save": "Enregistrer les paramètres",
  "lists.providerSettings.saved": "Paramètres du fournisseur enregistrés.",
  "title.listProvenance.added": "Ajouté par la liste {{name}}",
  "title.listProvenance.left": "A quitté la liste {{name}}",
  "script.editor.jobNamePlaceholder": "p. ex. Nettoyage nocturne",
  "script.editor.inline": "En ligne",
  "script.editor.interpreter": "Interpréteur",
  "script.editor.interpreterHelp":
    "L'interpréteur qui exécute le script. Définissez les chemins des interpréteurs dans Paramètres > Scripts.",
  "script.editor.format": "Formater l'indentation",
  "script.editor.formatHelp":
    "Réindente le script selon le langage sélectionné (Maj+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Espace : suggestions · Tab : indenter · Maj+Alt+F : formater l'indentation",
  "script.editor.injectedVariable": "Variable d'environnement Scryer",
  "script.editor.snippet": "Extrait de langage",
  "script.editor.env.SCRYER_METADATA":
    "Métadonnées JSON décrivant cette importation ou cette tâche planifiée. Lisez-les depuis l'environnement et analysez-les en tant que JSON.",
  "script.editor.env.SCRYER_EVENT":
    "L'événement qui a lancé le script : post_import ou scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH":
    "Chemin complet du fichier multimédia importé.",
  "script.editor.env.SCRYER_FACET":
    "La catégorie de média du titre importé : movie, series ou anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Nom du titre importé.",
  "script.editor.env.SCRYER_TITLE_ID": "Identifiant Scryer du titre importé.",
  "script.editor.env.SCRYER_JOB_ID":
    "Identifiant Scryer de la tâche planifiée.",
  "script.editor.env.SCRYER_JOB_NAME": "Nom de la tâche planifiée.",
  "script.editor.env.SCRYER_RUN_ID":
    "Identifiant de cette exécution de la tâche planifiée.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "Manière dont cette exécution a été lancée, par exemple manual, startup ou schedule.",
  "script.editor.inlineHelp":
    "Le script s'exécute avec le langage sélectionné ci-dessus.",
  "script.editor.filePathHelp": "Chemin absolu d'un script sur l'hôte Scryer.",
  "script.editor.selectFile": "Sélectionner le fichier de script",
  "script.editor.fileRequired":
    "Sélectionnez un fichier de script avant d'enregistrer.",
  "script.editor.required": "Un nom et un script sont requis.",
  "script.editor.schedule": "Planification",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Flux de sortie",
  "script.output.filter.combined": "Combiné",
  "script.output.filter.stdout": "Sortie standard",
  "script.output.filter.stderr": "Erreur standard",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Exécution",
  "script.schedule.kind.manual": "Manuelle",
  "script.schedule.kind.interval": "Intervalle",
  "script.schedule.kind.daily": "Quotidienne",
  "script.schedule.kind.weekly": "Hebdomadaire",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Exécuter aussi au démarrage de Scryer",
  "script.schedule.manualHelp":
    "La tâche ne s'exécute que lorsque vous choisissez Exécuter maintenant.",
  "script.schedule.every": "Toutes les",
  "script.schedule.unit": "Unité",
  "script.schedule.unit.minutes": "Minutes",
  "script.schedule.unit.hours": "Heures",
  "script.schedule.unit.days": "Jours",
  "script.schedule.minimumInterval":
    "L'intervalle le plus court est d'une minute.",
  "script.schedule.time": "Heure",
  "script.schedule.days": "Jours",
  "script.schedule.day.monday": "Lun",
  "script.schedule.day.tuesday": "Mar",
  "script.schedule.day.wednesday": "Mer",
  "script.schedule.day.thursday": "Jeu",
  "script.schedule.day.friday": "Ven",
  "script.schedule.day.saturday": "Sam",
  "script.schedule.day.sunday": "Dim",
  "script.schedule.cronExpression": "Expression cron",
  "script.schedule.cronHelp":
    "Cinq champs : minute, heure, jour du mois, mois, jour de la semaine.",
  "script.schedule.cronUnreadable":
    "Cette expression ne peut pas être décrite.",
  "script.schedule.invalid": "Planification non valide",
  "script.schedule.nextRuns": "Prochaines exécutions",
  "script.schedule.describe.everySeconds": "Toutes les {{count}} secondes",
  "script.schedule.describe.everyMinute": "Toutes les minutes",
  "script.schedule.describe.everyMinutes": "Toutes les {{count}} minutes",
  "script.schedule.describe.everyHour": "Toutes les heures",
  "script.schedule.describe.everyHours": "Toutes les {{count}} heures",
  "script.schedule.describe.everyDay": "Tous les jours",
  "script.schedule.describe.everyDays": "Tous les {{count}} jours",
  "script.schedule.describe.daily": "Tous les jours à {{time}}",
  "script.schedule.describe.weekly": "{{days}} à {{time}}",
  "settings.scriptInterpreters.title": "Interpréteurs de scripts",
  "settings.scriptInterpreters.description":
    "Programmes utilisés par Scryer pour exécuter les scripts écrits dans chaque langage. Laissez un champ vide pour utiliser le programme trouvé dans le PATH.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "L'image de conteneur Scryer ne contient aucun interpréteur. Installez ceux dont vous avez besoin et faites pointer ces chemins vers eux.",
  "settings.scriptInterpreters.powershellHelp":
    "Les scripts PowerShell s'exécutent avec pwsh, c'est-à-dire PowerShell 7.",
  "settings.scriptInterpreters.saved": "Chemins des interpréteurs enregistrés",
  "lists.tab.personal": "Personnel",
  "lists.accounts.heading": "Vos comptes",
  "lists.accounts.copy":
    "Connectez un compte pour suivre vos listes privées et listes à regarder. Vous seul pouvez voir vos comptes et listes personnelles.",
  "lists.accounts.connect": "Connecter",
  "lists.accounts.installProviders":
    "Installez et activez un fournisseur de listes personnelles ci-dessous, puis connectez votre compte ici.",
  "lists.plugins.heading": "Plugins de fournisseurs de listes",
  "lists.accounts.askForProviders":
    "Demandez à un administrateur d'installer et d'activer un plugin de fournisseur de listes pour pouvoir connecter votre compte et suivre des listes privées ou des listes à regarder.",
  "profile.listAccounts": "Comptes de listes personnelles",
  "profile.mediaServerAccounts": "Comptes de serveur multimédia",
  "lists.accounts.connected": "Connecté",
  "lists.accounts.reconnect": "Reconnecter",
  "lists.accounts.connectAnother": "Connecter un autre compte",
  "lists.accounts.connectAnotherHint":
    "Le fournisseur connecte le compte qui y est actuellement connecté. Pour en ajouter un autre, connectez-vous à celui-ci dans la fenêtre du fournisseur.",
  "lists.accounts.notConnected": "Non connecté",
  "lists.accounts.needsReconnect": "Reconnexion nécessaire",
  "lists.accounts.waiting":
    "Terminez l’autorisation dans la fenêtre du fournisseur. L’approbation est vérifiée automatiquement.",
  "lists.accounts.key.checking":
    "Vérification de la clé auprès du fournisseur…",
  "lists.accounts.key.where": "Où la trouver",
  "lists.accounts.key.private":
    "Votre clé est stockée chiffrée sur ce serveur, utilisée uniquement pour vos propres listes, et n'est plus jamais affichée.",
  "lists.accounts.key.replace":
    "L'enregistrement d'une nouvelle clé remplace celle stockée pour ce compte.",
  "lists.accounts.key.approval":
    "Une fois la clé acceptée, une fenêtre du fournisseur s'ouvre pour que vous approuviez la connexion.",
  "lists.accounts.key.missing": "Saisissez d'abord votre clé.",
  "lists.accounts.linkFailed":
    "La connexion du compte a échoué. Recommencez pour le reconnecter.",
  "lists.accounts.pollRetrying":
    "Impossible de vérifier l’autorisation pour le moment. Nouvel essai jusqu’à l’expiration de la session.",
  "lists.accounts.originNotAllowed":
    "La connexion de comptes est indisponible depuis cette adresse. Si Scryer est joint via un port de conteneur publié, un proxy inverse ou un nom d’hôte, demandez à un administrateur de définir l’URL publique de Scryer ; sinon, ouvrez Scryer sur localhost ou sur l’adresse où il écoute.",
  "lists.accounts.linkExpired":
    "Cette session de connexion a expiré. Démarrez une nouvelle connexion depuis Listes.",
  "lists.accounts.popupBlocked":
    "Autorisez les fenêtres contextuelles pour approuver ce compte, puis reconnectez-le.",
  "lists.accounts.finishing": "Finalisation de la connexion du compte…",
  "lists.accounts.linked": "Compte connecté.",
  "lists.accounts.returnToLists": "Revenir à vos listes personnelles",
  "lists.accounts.unlink": "Dissocier le compte",
  "lists.accounts.confirmUnlink": "Confirmer la dissociation",
  "lists.accounts.unlinkHelp":
    "La dissociation supprime les abonnements utilisant ce compte. Les fichiers de votre bibliothèque sont conservés.",
  "lists.accounts.unlinked": "Compte dissocié.",
  "lists.providerApps.heading": "OAuth personnalisé",
  "lists.providerApps.copy":
    "Les applications du projet fonctionnent sans inscription. Vous pouvez enregistrer votre propre application Trakt, AniList ou MyAnimeList pour connecter directement cette instance.",
  "lists.providerApps.simklDefault": "Simkl utilise l’application du projet.",
  "lists.providerApps.useOwn": "Utiliser votre propre application",
  "lists.providerApps.clientId": "Identifiant client",
  "lists.providerApps.clientSecret": "Secret client",
  "lists.providerApps.traktSecretHint":
    "Facultatif pour Trakt. Trakt connecte les membres avec PKCE ; seules les anciennes apps Trakt ont besoin d’un secret.",
  "lists.providerApps.redirectUri": "URI de redirection",
  "lists.providerApps.redirectHelp":
    "Enregistrez l’URL /lists/oauth/callback de cette instance auprès du fournisseur. Laissez le secret vide pour conserver la valeur enregistrée.",
  "episodeAssign.action": "Réattribuer",
  "episodeAssign.dialogTitle": "Attribuer à un épisode",
  "episodeAssign.dialogDescription":
    "Choisissez l’épisode auquel appartient {{name}}. Scryer renomme le fichier pour cet épisode et le déplace à sa place.",
  "episodeAssign.pendingDescription":
    "Scryer n’a pas pu déterminer quel épisode est {{name}}. Choisissez l’épisode et Scryer l’y importera.",
  "episodeAssign.unnamed": "ce fichier",
  "episodeAssign.targetLabel": "Épisode",
  "episodeAssign.loadingEpisodes": "Chargement des épisodes…",
  "episodeAssign.loadFailed": "Impossible de charger les épisodes.",
  "episodeAssign.unchanged": "Le fichier est déjà attribué à cet épisode.",
  "episodeAssign.apply": "Attribuer et renommer",
  "episodeAssign.originalReleaseName": "Nom d’origine de la release",
  "episodeAssign.applying": "Attribution…",
  "episodeAssign.replaceTitle": "Cet épisode a déjà un fichier",
  "episodeAssign.replaceDescription":
    "Attribuer ce fichier en fait le fichier principal de l’épisode. Le fichier actuel reste sur le disque comme fichier supplémentaire.",
  "episodeAssign.replaceApply": "Remplacer et attribuer",
  "episodeAssign.success": "Fichier attribué et renommé.",
  "episodeAssign.failed": "Impossible d’attribuer le fichier.",
  "episodeAssign.seasonGroup": "Saison {{season}}",
  "episodeAssign.filterPlaceholder": "Filtrer les épisodes…",
  "episodeAssign.filterLabel": "Filtrer les épisodes",
  "episodeAssign.listLabel": "Épisodes",
  "episodeAssign.noMatches": "Aucun épisode correspondant.",
  "episodeAssign.selectPlaceholder": "Sélectionner un épisode…",
  "episodeAssign.refusal.noEpisodes": "Choisissez au moins un épisode.",
  "episodeAssign.refusal.outsideTitle":
    "Cet épisode appartient à un autre titre.",
  "episodeAssign.refusal.primaryConflict":
    "Cet épisode a déjà un fichier principal.",
  "episodeAssign.refusal.notEpisodic":
    "Seuls les fichiers de séries et d’anime peuvent être attribués à des épisodes.",
  "episodeAssign.refusal.unsupportedFile":
    "Ce fichier ne peut pas être déplacé entre épisodes. Les fichiers de films de la série et les images disque gardent leur place.",
  "episodeAssign.refusal.destinationOccupied":
    "Un autre fichier porte déjà le nom que produit cet épisode. Déplacez-le ou supprimez-le, puis réessayez.",
  "episodeAssign.refusal.renameRefused":
    "Scryer n’a pas pu nommer le fichier pour cet épisode. Vérifiez le dossier de bibliothèque et le modèle de nommage du titre.",
  "episodeAssign.refusal.renameFailed":
    "Le déplacement du fichier vers son nouveau nom a échoué. Le fichier et ses épisodes sont restés inchangés.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Numérotation des épisodes ambiguë",
  "pendingImports.reason.library_layout_choice_required":
    "Ces fichiers peuvent suivre soit les saisons officielles, soit les saisons communautaires",
  "pendingImports.layoutChoice.official":
    "Les fichiers utilisent les saisons officielles",
  "pendingImports.layoutChoice.community":
    "Les fichiers utilisent les saisons communautaires",
  "pendingImports.layoutChoice.failed":
    "Échec de l'enregistrement de la numérotation de la bibliothèque.",
  "settings.lifecycleExecutionReason.playbackHold":
    "En attente : ce titre est en cours de lecture sur un serveur multimédia.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "En attente : impossible de demander à un serveur multimédia si une lecture est en cours.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "En attente : le serveur multimédia indique une lecture plus récente que l'historique enregistré.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "En attente : l'historique du serveur multimédia indique une lecture par un compte que l'historique de visionnage ne compte pas.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "En attente : le serveur multimédia n'a pas pu confirmer l'historique de visionnage avant d'agir.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "En attente : un serveur multimédia connecté n'a aucun élément correspondant, l'historique de visionnage n'a donc pas pu être vérifié avant d'agir.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "Cette règle supprime, mais n'a pas de limite de titres par exécution ; ses actions ne s'exécutent donc pas. Elle continue d'évaluer et de prévisualiser ; définissez une limite pour lui permettre d'agir.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Retenu : depuis la dernière lecture des favoris, un compte du serveur multimédia a marqué comme favori cet élément, ou la série ou une saison des épisodes vérifiés.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Retenu : avant l'exécution de l'action, la règle a été désactivée, passée en simulation ou désarmée, ou son garde-fou s'est fermé.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Non traité : vérifié de nouveau juste avant d'agir, le titre ne correspond plus à la règle.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Retenu : vérifié de nouveau juste avant d'agir, la règle n'a pas pu décider. Il sera vérifié de nouveau à la prochaine exécution.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Retenu : le titre a une récupération, un téléchargement ou une importation en cours.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Retenu : Scryer n'a pas pu déterminer si le titre a une récupération, un téléchargement ou une importation en cours.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Retenu : un nettoyage de l'espace de stockage supprime des fichiers. L'action attend qu'il se termine.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Retenu : cette action ne peut pas s'exécuter sur ce sujet, par exemple une action sur le titre entier appliquée à une saison ou à un épisode.",
  "settings.lifecycleExecutionReason.titleMissing":
    "Le titre n'est plus dans la bibliothèque ; rien n'a donc été fait.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Retenu : les fichiers du titre sont en cours de déplacement ou de renommage. L'action s'exécutera une fois l'opération terminée.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Retenu par une exécution antérieure qui avait épuisé ses étapes d'action. Les exécutions n'ont plus cette limite ; l'action s'exécutera à la prochaine exécution.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Retenu : des suppressions ont échoué à plusieurs reprises au cours de cette exécution ; les suppressions restantes attendent donc la prochaine exécution.",
  "settings.lifecycleExecutionReason.actionSucceeded":
    "L'action s'est terminée.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Rien à modifier : le titre était déjà dans l'état que l'action produirait.",
  "settings.lifecycleExecutionReason.retryPending":
    "L'action a échoué pour une raison qui peut être passagère. Elle sera réessayée.",
  "settings.lifecycleExecutionReason.actionFailed":
    "L'action a échoué et ne sera pas réessayée. L'historique des actions contient l'erreur.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "L'action s'est arrêtée avant de se terminer, par exemple lors d'un redémarrage de Scryer. Elle a été libérée pour s'exécuter à nouveau.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Retenu : certains fichiers ne peuvent pas être rattachés aux épisodes de cette saison ou de cet épisode ; il n'est donc pas sûr de les supprimer.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Retenu : le profil de qualité défini par cette règle ne désigne plus exactement un profil. Il a été renommé ou supprimé, ou deux profils portent le même nom.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Retenu : les actions décidées pour ce sujet ne peuvent pas s'exécuter ensemble, par exemple ajouter et retirer la même étiquette.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Retenu : vérifiée de nouveau juste avant d'agir, la règle décide maintenant d'autres actions. La prochaine évaluation remplace ce candidat.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Retenu : ce candidat porte une action que la source actuelle de la règle ne déclare plus ; il ne s'exécute donc jamais.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Titres par exécution",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "Nombre maximal de titres sur lesquels cette règle agit en une exécution. Une règle qui supprime des fichiers ou des titres nécessite cette limite.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "Aucune limite",
  "settings.lifecycleRuleLoadRefused":
    "Cette règle ne peut pas s'exécuter telle qu'elle est enregistrée.",
  "settings.lifecycleSequenceStepMonitor": "Surveiller",
  "settings.lifecycleSequenceStepFetchSubtitles": "Récupérer les sous-titres",
  "settings.lifecycleSequenceStepMoveToLibrary":
    "Déplacer vers la bibliothèque",
  "settings.lifecycleSequenceStepMoveToRoot": "Déplacer vers le dossier racine",
  "settings.notificationEvent.lifecycleRuleNotified":
    "Notification de règle de cycle de vie",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Retenu : une étiquette écrite par cette règle n'est plus définie dans Paramètres › Étiquettes.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Retenu : une autre règle ajouterait une étiquette que cette règle retire, ou en retirerait une qu'elle ajoute.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Retenu : une autre règle a récemment fait l'inverse sur la surveillance de ce titre.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Retenu : la règle a décidé d'actions qui ne peuvent pas s'exécuter ensemble ; rien n'a donc été appliqué.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Retenu : la bibliothèque nommée par ce déplacement ne correspond plus à exactement une bibliothèque.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Retenu : la bibliothèque nommée par ce déplacement contient un autre type de titre.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Retenu : le dossier racine nommé par ce déplacement n'est pas une racine de la bibliothèque du titre.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Retenu : le déplacement a été refusé ou son plan est devenu obsolète. Les fichiers restent en place et le déplacement sera réessayé.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Non traité : le profil de qualité pour lequel cela a été décidé n'appartient plus au titre. Il a été retiré ou désactivé.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "Les fichiers d'une saison ou d'un épisode ne peuvent pas être supprimés pour un profil de qualité ajouté. Seuls les fichiers du titre entier dans ce profil peuvent l'être.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "Le plan de déplacement a changé avant de pouvoir démarrer. Il sera replanifié au prochain passage.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Certains fichiers nécessitent une décision avant de pouvoir être déplacés.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "La destination n'a pas assez de place pour ces fichiers.",
  "error.ruleActionRequired":
    "Définissez au moins une action, comme unmonitor, delete_files ou add_tags, pour que cette règle puisse faire quelque chose.",
  "error.ruleActionHeadFunction":
    "Une action ne peut pas être écrite sous forme de fonction. Écrivez-la plutôt sous forme de règle.",
  "error.ruleMixesReportAndRequestHeads":
    "Une règle statue soit sur des demandes de média, soit sur des signalements de fichiers défectueux, pas les deux. Déplacez les têtes de signalement (mark_bad, reject_report) dans une règle distincte.",
  "error.ruleForeignDataReference":
    "Cette règle lit des données en dehors de son propre package. Utilisez plutôt input.",
  "error.ruleWithTargetNotAllowed":
    'Cette règle ne peut pas remplacer {{path}} avec "with". Sa décision doit reposer sur ce que Scryer a observé.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} a une signification pour Scryer et ne peut pas être une fonction. Écrivez-la plutôt sous forme de règle.",
  "error.ruleQualityProfileUnknown":
    "Aucun profil de qualité ne porte ce nom ; la règle ne peut donc pas l'appliquer.",
  "error.ruleQualityProfileAmbiguous":
    "Plusieurs profils de qualité portent ce nom. Renommez-en un pour que la règle désigne un seul profil.",
  "error.ruleAddedQualityProfileUnknown":
    "Aucune bibliothèque concernée par cette règle n'ajoute de profil de qualité portant ce nom ; la règle ne peut donc pas le désactiver.",
  "error.ruleAddedQualityProfileAmbiguous":
    "Une bibliothèque concernée par cette règle ajoute plusieurs profils de qualité portant ce nom. Renommez-en un pour que la règle désigne un seul profil.",
  "error.ruleMonitorUnsupported":
    "Aucune bibliothèque à laquelle s'applique cette règle n'accepte ce type de surveillance.",
  "error.ruleAudioLanguageUnknown": "Scryer ne connaît pas cette langue audio.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Définissez les titres par exécution. Ces actions de la règle en ont besoin : {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "La règle ne définit aucune action ; elle ne pourrait donc jamais rien faire.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "La bibliothèque nommée par ce déplacement contient un autre type de titre que les bibliothèques de la règle.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "La bibliothèque nommée par ce déplacement n'existe pas.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "Le dossier racine nommé par ce déplacement n'est pas une racine de bibliothèque configurée.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "La règle n'a donné à ce sujet ni décision ni erreur.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "Le profil de qualité défini par cette règle n'existe pas.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Le nombre de titres par exécution doit être d'au moins 1.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Définissez les titres par exécution : cette règle peut supprimer.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Un autre enregistrement a modifié cette règle avant vous. Rien n'a été enregistré ; rechargez la règle et réessayez.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "Cette règle a été enregistrée avant que les règles ne déclarent leurs propres actions ; elle ne s'exécute donc jamais. Remplacez sa source pour qu'elle s'exécute à nouveau.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Si quelqu'un ayant un compte sur un serveur multimédia connecté l'a lu, lié à Scryer ou non ; ne nomme personne",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Quand quelqu'un ayant un compte sur un serveur multimédia connecté l'a lu pour la dernière fois",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True lorsqu'un compte quelconque d'un serveur multimédia activé l'a lu, que ce compte soit lié ou non à un utilisateur Scryer ; pour les saisons et les séries, tout épisode diffusé compte. Inconnu avec le motif audience_not_read tant qu'une synchronisation des dernières 48 heures n'a pas lu tous les comptes de toutes les connexions activées, et avec les motifs habituels chaque fois que les faits de visionnage sont inconnus.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Horodatage RFC3339 de la lecture la plus récente par un compte quelconque ; absent avec le motif never_watched lorsque personne ne l'a lu, et inconnu avec le motif play_time_missing (episode_play_time_missing pour les saisons et les séries) lorsqu'une lecture n'a pas d'heure enregistrée, ou audience_not_read lorsque tous les comptes n'ont pas été lus",
  "settings.lifecyclePreviewFacts": "Faits lus par la règle",
  "uiText.tables": "Tables",
  "uiText.table": "Table",
  "uiText.rows": "Lignes",
  "uiText.restoreWarnings": "Avertissements de restauration",
  "uiText.libraryTitle": "Titre de la bibliothèque",
  "uiText.sizeGiBOptional": "Taille (Gio, facultatif)",
  "uiText.inputsChangedResultIsStale":
    "Les entrées ont changé ; le résultat est obsolète.",
  "uiText.incompleteScoringPreview": "Aperçu de notation incomplet",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "Ce résultat contient des erreurs d'évaluation ; il ne peut donc pas déterminer l'admission au téléchargement.",
  "uiText.profile": "Profil :",
  "uiText.context": "Contexte :",
  "uiText.tags": "Étiquettes :",
  "uiText.evaluationErrors": "Erreurs d'évaluation",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Créez une clé d'API d'intégration dans Weaver :",
  "uiText.openWeaverSecuritySettings":
    "ouvrir les paramètres de sécurité de Weaver",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "complétez l'URL de Weaver ci-dessus pour générer le lien.",
  "uiText.discoveringProwlarrIndexers": "Découverte des indexeurs Prowlarr…",
  "uiText.sponsor": "Soutenir",
  "uiText.social": "Réseaux sociaux",
  "uiText.kbps": "kbit/s",
  "uiText.forced": "[Forcé]",
  "uiText.default": "[Par défaut]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Associer les fichiers aux épisodes ou aux films de série pour",
  "uiText.openDownloadClientsSettings":
    "Ouvrir les paramètres des clients de téléchargement",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "Ce téléchargement contient des archives. Extrayez-les avant d'associer les fichiers multimédias.",
  "uiText.extractArchivesPreview": "Extraire les archives et prévisualiser",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "Les fichiers vidéo de ce téléchargement n'ont pas d'extension reconnue.",
  "uiText.queueing": "Mise en file d'attente…",
  "uiText.more": "de plus",
  "uiText.noSubs": "Pas de sous-titres",
  "uiText.mON": "Surv.",
  "uiText.oAuthApplications": "Applications OAuth",
  "uiText.jellyfinPluginOAuth": "OAuth du plugin Jellyfin",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Créez un client OAuth autonome pour le plugin Jellyfin. Cela ne nécessite ni connexion à un serveur multimédia Jellyfin ni liaison de compte.",
  "uiText.oAuthClient": "Client OAuth :",
  "uiText.automaticAccountLinking": "Liaison automatique des comptes :",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "La liaison de compte ne peut pas utiliser cette URL publique :",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "Le plugin se connecte toujours ; il n'accorde l'accès à la bibliothèque que jusqu'à ce que ce problème soit corrigé.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "Plusieurs clients OAuth sont enregistrés comme plugin Jellyfin. Supprimez-les tous sauf un avant que le plugin ne se connecte.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "Ce client n'a aucune URL de rappel enregistrée. Modifiez-le pour ajouter le rappel du plugin.",
  "uiText.publicJellyfinBaseURL": "URL de base publique de Jellyfin",
  "uiText.createJellyfinPluginClient": "Créer le client du plugin Jellyfin",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Rapprochement du client OAuth du plugin Jellyfin en attente",
  "uiText.retryClientList": "Réessayer de charger la liste des clients",
  "uiText.managedApplications": "Applications gérées",
  "uiText.managedByScryer": "Géré par Scryer",
  "uiText.customApplications": "Applications personnalisées",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "Aucune application OAuth personnalisée n'est enregistrée.",
  "uiText.displayName": "Nom d'affichage",
  "uiText.hTTPSCallbackURLs": "URL de rappel HTTPS",
  "uiText.oneExactHTTPSURLPerLine": "Une URL HTTPS exacte par ligne.",
  "uiText.multiFactorAuthentication": "Authentification multifacteur",
  "uiText.local": "· local",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "L'utilisateur Emby Connect sélectionné doit être un administrateur local pour la configuration.",
  "uiText.embyConnectUsernameOrEmail":
    "Nom d'utilisateur ou e-mail Emby Connect",
  "uiText.embyServer": "Serveur Emby",
  "uiText.remote": "· distant",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Autoriser les utilisateurs à se connecter via Emby Connect",
  "uiText.testConnect": "Tester Connect",
  "uiText.defaultPermissions": "Permissions par défaut",
  "uiText.allowed": "Autorisé",
  "uiText.denied": "Refusé",
  "uiText.aPIKeys": "Clés d'API",
  "uiText.copyThisKeyNow": "Copiez cette clé maintenant",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "Pour votre sécurité, Scryer ne l'affichera plus.",
  "uiText.copyKey": "Copier la clé",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "La création de clés d'API est désactivée par la politique de sécurité actuelle.",
  "uiText.loadingAPIKeys": "Chargement des clés d'API…",
  "uiText.noAPIKeysYet": "Aucune clé d'API pour le moment.",
  "uiText.expires": "Expire",
  "uiText.sponsorButton": "Bouton Soutenir",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Afficher le lien Soutenir dans le pied de la navigation.",
  "uiText.connectedApps": "Applications connectées",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "Intégrations OAuth autorisées à accéder à Scryer en votre nom.",
  "uiText.noConnectedApps": "Aucune application connectée.",
  "uiText.authorized": "Autorisée :",
  "uiText.lastUsed": "Dernière utilisation :",
  "uiText.revoke": "Révoquer",
  "uiText.linkEmbyAccount": "Lier un compte Emby",
  "uiText.verifyAccountSecurity": "Vérifier la sécurité du compte",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Vérifiez un facteur actuel avant de gérer les clés d'accès, le TOTP ou les codes de récupération.",
  "uiText.tOTPOrRecoveryCode": "Code TOTP ou de récupération",
  "uiText.verifyPassword": "Vérifier le mot de passe",
  "uiText.verifyWithPasskey": "Vérifier avec une clé d'accès",
  "uiText.verifyCode": "Vérifier le code",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "Ce compte n'a aucun facteur de réauthentification disponible. Déconnectez-vous puis reconnectez-vous, puis réessayez la modification de sécurité du compte.",
  "uiText.managedByThePackAuthor": "Géré par l'auteur du pack.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "Pour notifier un serveur multimédia (c.-à-d. Jellyfin), créez d'abord une",
  "uiText.mediaServerConnection": "connexion de serveur multimédia",
  "uiText.enterDetailsManually": "Saisir les détails manuellement",
  "uiText.bundle": "Archive",
  "uiText.filesystem": "Système de fichiers",
  "uiText.serviceHealth": "État du service",
  "uiText.datastore": "Stockage de données",
  "uiText.migration": "Migration",
  "uiText.indexerStatsLast24h": "Statistiques des indexeurs (dernières 24 h)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "Les décomptes couvrent les requêtes envoyées par Scryer. Les décomptes des indexeurs enfants de Prowlarr n'incluent pas les requêtes que Prowlarr effectue en interne.",
  "uiText.lastQuery": "Dernière requête :",
  "uiText.observedCallsToday": "Appels observés aujourd'hui :",
  "uiText.since": "(depuis",
  "uiText.observedSince": "Observé depuis",
  "uiText.searchRuns": "Recherches :",
  "uiText.failed": "échouées)",
  "uiText.providerAPIUsage": "Utilisation de l'API du fournisseur :",
  "uiText.providerGrabUsage": "Utilisation des récupérations du fournisseur :",
  "uiText.noIndexerActivityInTheLast24Hours":
    "Aucune activité d'indexeur au cours des dernières 24 heures.",
  "uiText.eventsLoaded": "événements chargés",
  "uiText.movie": "film",
  "uiText.wantedItem": "Élément recherché",
  "uiText.confirmItSYou": "Confirmez votre identité",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Validez un facteur d'authentification enregistré pour terminer la connexion.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Utiliser plutôt un authentificateur ou un code de récupération",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Vous ne pouvez pas utiliser votre clé d'accès ? Contactez un administrateur pour récupérer votre compte.",
  "uiText.backToSignIn": "Retour à la connexion",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Protégez votre compte avec une clé d'accès ou une application d'authentification.",
  "uiText.createAPasskey": "Créer une clé d'accès",
  "uiText.useAnAuthenticatorAppInstead":
    "Utiliser plutôt une application d'authentification",
  "uiText.keepMeSignedIn": "Rester connecté",
  "uiText.signInWithEmby": "Se connecter avec Emby",
  "uiText.completingAuthorization": "Finalisation de l'autorisation…",
  "uiText.scopes": "Portées",
  "uiText.libraryAccess": "Accès à la bibliothèque",
  "uiText.jellyfinAccountLinking": "Liaison de compte Jellyfin",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Liaison de compte non accordée : aucune connexion Jellyfin éligible.",
  "uiText.retryValidation": "Réessayer la validation",
  "uiText.deny": "Refuser",
  "uiText.isReadyToApply": "est prêt à être appliqué.",
  "uiText.installedRulePacks": "Packs de règles installés",
  "uiText.pack": "Pack",
  "uiText.lastUpdated": "Dernière mise à jour",
  "uiText.autoUpdate": "Mise à jour automatique",
  "uiText.available": "disponible",
  "uiText.updateFailed": "Échec de la mise à jour",
  "uiText.check": "Vérifier",
  "uiText.removedUpstream": "Retiré en amont",
  "uiText.serviceIsRestarting": "Le service redémarre…",
  "uiText.noArt": "Aucune illustration",
  "uiText.loadingView": "Chargement de la vue…",
  "uiText.loadingLibrary": "Chargement de la bibliothèque…",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Vérification de vos titres et de la configuration de la bibliothèque.",
  "uiText.currentDownload": "Téléchargement en cours :",
  "uiText.state": "État :",
  "uiText.pageNotFound": "Page introuvable",
  "uiText.thePageYouRequestedDoesNotExist": "La page demandée n'existe pas.",
  "uiText.goToHome": "Aller à l'accueil",
  "uiText.liveServiceOutput": "Sortie du service en direct",
  "uiText.buffered": "en mémoire tampon",
  "uiText.line": "Ligne",
  "uiText.shown": "affichées ·",
  "uiText.matching": "correspondantes",
  "uiText.noLogsAvailableYet": "Aucun journal disponible pour le moment.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "Cette ligne de journal texte héritée n'a pas de contenu d'événement JSON.",
  "uiText.aPIExplorerIsUnavailable":
    "L'explorateur d'API n'est pas disponible.",
  "uiText.home": "Accueil",
  "uiText.managedTRaSHGuides": "TRaSH Guides gérés",
  "uiText.scoreOnlyLocalePackFor": "pack de langue à score uniquement pour",
  "routeError.notFoundDetail":
    "La page que vous recherchez n'existe pas ou a été déplacée.",
  "routeError.requestFailed": "Échec de la requête",
  "routeError.serverStatus": "Le serveur a renvoyé une erreur ({{status}}).",
  "routeError.somethingWrong": "Une erreur s'est produite",
  "routeError.unexpected": "Erreur inattendue",
  "routeError.unknownDetail":
    "Une erreur inconnue s'est produite lors du chargement de cette page.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Aperçu de notation uniquement. Cela n'enregistre pas cette règle, n'admet aucun téléchargement et ne crée aucun historique.",
  "rules.previewDraftSafety":
    "Aperçu de notation uniquement. Cela n'enregistre pas ce brouillon, n'admet aucun téléchargement et ne crée aucun historique.",
  "uiAttr.18_and_over": "18 ans et plus",
  "uiAttr.My_Indexer": "Mon indexeur",
  "uiAttr.Select_provider": "Sélectionner un fournisseur",
  "uiAttr.My_Download_Client": "Mon client de téléchargement",
  "uiAttr.Social_links": "Liens vers les réseaux sociaux",
  "uiAttr.Cancel_import": "Annuler l'importation",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "Cela arrête l'importation en file d'attente ou en cours. Les fichiers source sont conservés et seule la sortie temporaire de l'importation est supprimée.",
  "uiAttr.Calendar_monitoring_filter": "Filtre de surveillance du calendrier",
  "uiAttr.Calendar_media_types": "Types de médias du calendrier",
  "uiAttr.Refresh_requests": "Actualiser les demandes",
  "uiAttr.Request_filters": "Filtres des demandes",
  "uiAttr.Level": "Niveau",
  "uiAttr.Filter_log_text": "Filtrer le texte du journal…",
  "uiAttr.App": "Application",
  "uiAttr.Replace_in_progress_download":
    "Remplacer le téléchargement en cours ?",
  "uiAttr.API_explorer": "Explorateur d'API",
  "uiAttr.Search_movies_shows_and_anime":
    "Rechercher des films, des séries et des anime",
  "uiAttr.Library_title": "Titre de la bibliothèque",
  "uiAttr.Episode": "Épisode",
  "uiAttr.Unknown": "Inconnu",
  "uiAttr.New_API_key": "Nouvelle clé d'API",
  "uiAttr.e_g_Home_automation": "p. ex. Domotique",
  "uiAttr.Expires": "Expire",
  "uiAttr.Revoke_API_key": "Révoquer la clé d'API ?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Copier l'URL de rappel du plugin Jellyfin",
  "uiAttr.Example_integration": "Exemple d'intégration",
  "uiAttr.Enabled": "Activé",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "La désactivation révoque immédiatement toutes les autorisations et tous les jetons existants de cette application.",
  "uiAttr.Delete_OAuth_application": "Supprimer l'application OAuth ?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "La suppression de cette application révoque immédiatement ses autorisations et jetons OAuth existants. Cette action est irréversible.",
  "uiAttr.Copy_OAuth_client_ID": "Copier l'identifiant client OAuth",
  "uiAttr.Current_password": "Mot de passe actuel",
  "uiAttr.TOTP_or_recovery_code": "Code TOTP ou de récupération",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "Restreindre les clés d'API aux utilisateurs ayant accès aux paramètres système",
  "uiAttr.Require_MFA_for_Emby_login": "Exiger la MFA pour la connexion Emby",
  "uiAttr.Show_Sponsor_button": "Afficher le bouton Soutenir",
  "uiAttr.Permissions": "Permissions",
  "uiAttr.Block_releases_over_100_GiB":
    "Bloquer les releases de plus de 100 Gio",
  "uiAttr.My_Webhook": "Mon webhook",
  "uiAttr.Installed_rule_packs": "Packs de règles installés",
  "uiAttr.Apply_rule_pack_update": "Appliquer la mise à jour du pack de règles",
  "uiAttr.Uninstall_rule_pack": "Désinstaller le pack de règles",
  "uiAttr.Select_a_server": "Sélectionner un serveur",
  "uiAttr.Preparing_authorization": "Préparation de l'autorisation",
  "uiAttr.Granted_scopes": "Portées accordées",
  "uiAttr.Authenticator_or_recovery_code":
    "Code d'authentificateur ou de récupération",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Saisissez un code de votre application d'authentification ou un code de récupération.",
  "catalog.summary.movie": "{{formattedCount}} titre",
  "catalog.summary.movies": "{{formattedCount}} titres",
  "catalog.summary.series": "{{formattedCount}} séries",
  "catalog.summary.anime": "{{formattedCount}} anime",
  "requests.queueTitle": "File des demandes",
  "requests.type.label": "Type de demande",
  "requests.type.all": "Tous les types",
  "requests.type.title": "Demandes de titres",
  "requests.type.reports": "Signalements de fichiers défectueux",
  "requests.type.report": "Signalement d’un fichier défectueux",
  "requests.loadOlderReports": "Charger les signalements plus anciens",
  "requests.noMatchingQueueItems":
    "Aucun élément de la file ne correspond à ces filtres.",
  "requests.myTitle": "Mes demandes",
  "requests.status.dismissed": "Ignorée",
  "label.movie": "Film",
  "label.all": "Tous",
  "calendar.locale": "fr",
  "calendar.today": "Aujourd'hui",
  "calendar.month": "Mois",
  "calendar.week": "Semaine",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Film",
  "calendar.type.series": "Série",
  "calendar.seasonEpisode": "Saison {{season}}, épisode {{episode}}",
  "calendar.episode": "Épisode {{episode}}",
  "calendar.library": "Bibliothèque : {{library}}",
  "calendar.typeLabel": "Type : {{type}}",
  "calendar.notMonitored": "(Non surveillé)",
  "calendar.dateAtTime": "{{date}} à {{time}}",
  "oauth.ui.OAuth_application_updated": "Application OAuth mise à jour.",
  "oauth.ui.OAuth_application_created": "Application OAuth créée.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Saisissez une URL de base Jellyfin HTTPS publique valide.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Plusieurs clients OAuth personnalisés utilisent exactement ce rappel Jellyfin. Supprimez les doublons avant de continuer.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Le client OAuth du plugin Jellyfin est déjà configuré.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "Le résultat de la création est incertain. Rechargement des applications OAuth avant d'autoriser une nouvelle création.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Client OAuth du plugin Jellyfin créé.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "Application OAuth supprimée et ses autorisations révoquées.",
  "oauth.ui.reconciling_the_created_client": "rapprochement du client créé",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "ambigu : plusieurs clients personnalisés utilisent exactement ce rappel ; supprimez les doublons avant de continuer",
  "oauth.ui.not_configured_for_this_callback": "non configuré pour ce rappel",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "ambigu : plusieurs connexions Jellyfin éligibles correspondent à cette URL publique",
  "oauth.ui.connection_status_unavailable": "état de la connexion indisponible",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "saisissez une URL HTTPS publique pour vérifier l'association de la connexion",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "nécessite exactement une connexion Jellyfin activée avec la liaison, une clé d'API et exactement cette URL publique",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Saisissez une URL HTTPS publique pour en déduire le rappel exact.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Utilise la politique de rappel natif intégrée de Scryer.",
  "oauth.ui.Register_an_application": "Enregistrer une application",
  "oauth.ui.Save_application": "Enregistrer l'application",
  "oauth.ui.Create_application": "Créer l'application",
  "oauth.ui.Delete_application": "Supprimer l'application",
  "rules.template.freeleech-bonus.title": "Favoriser les releases freeleech",
  "rules.template.freeleech-bonus.description":
    "Ajoute 500 points aux releases freeleech des indexeurs Torznab",
  "rules.template.halfleech-bonus.title": "Favoriser les releases half-leech",
  "rules.template.halfleech-bonus.description":
    "Ajoute 200 points aux releases half-leech (50 % du téléchargement)",
  "rules.template.well-seeded-bonus.title":
    "Préférer les torrents bien partagés",
  "rules.template.well-seeded-bonus.description":
    "Favorise les releases avec 10 seeders ou plus, pénalise celles qui en ont moins de 3. Les décomptes sont ceux indiqués par l'indexeur lorsque la release a été trouvée ou récupérée",
  "rules.template.block-exe-torrents.title": "Pas de torrents .exe",
  "rules.template.block-exe-torrents.description":
    "Pénalise fortement les torrents dont le titre mentionne une extension de fichier exécutable",
  "rules.template.prefer-web-dl.title": "Préférer WEB-DL à WEBRip",
  "rules.template.prefer-web-dl.description":
    "Favorise de 100 points les releases de source WEB-DL",
  "rules.template.prefer-hevc.title": "Préférer HEVC",
  "rules.template.prefer-hevc.description":
    "Favorise de 100 points les releases HEVC et pénalise de 200 le x264 en 4K",
  "rules.template.size-limits.title":
    "Préférer les releases compactes, pénaliser les trop volumineuses",
  "rules.template.size-limits.description":
    "Favorise les releases de moins de 5 Gio ; applique -10000 au-delà de 100 Gio",
  "rules.template.prefer-atmos-audio.title": "Préférer l'audio Atmos",
  "rules.template.prefer-atmos-audio.description":
    "Ajoute un petit bonus aux releases Atmos et une légère pénalité lorsque Atmos est absent",
  "rules.template.release-group-scores.title":
    "Préférer des groupes de release",
  "rules.template.release-group-scores.description":
    "Favorise les releases des groupes que vous listez ; utilisez un score négatif pour les pénaliser à la place",
  "rules.template.block-old-releases.title":
    "Pénaliser les releases de plus d'un an",
  "rules.template.block-old-releases.description":
    "Pénalise fortement les releases qui avaient plus de 365 jours lorsqu'elles ont été trouvées ou récupérées. L'âge est figé lors de la récupération ; un fichier ne devient donc jamais ancien en restant dans la bibliothèque. Une release dont l'âge n'est pas connu n'est pas pénalisée",
  "rules.template.block-obfuscated-retagged.title":
    "Pénaliser les releases obfusquées ou réétiquetées",
  "rules.template.block-obfuscated-retagged.description":
    "Pénalise fortement les releases présentant des signaux normalisés d'obfuscation ou de réétiquetage",
  "rules.template.block-hardcoded-subs.title":
    "Pénaliser les sous-titres incrustés",
  "rules.template.block-hardcoded-subs.description":
    "Pénalise fortement les releases avec des sous-titres incrustés (gravés dans l'image)",
  "rules.category.All": "Toutes",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Qualité",
  "rules.category.Size": "Taille",
  "rules.category.Audio": "Audio",
  "rules.category.Groups": "Groupes",
  "rules.category.Penalties": "Pénalités",
  "jobs.builtin.LibraryScanMovies.name": "Analyse de bibliothèque : films",
  "jobs.builtin.LibraryScanMovies.description":
    "Analyse la bibliothèque de films et importe les fichiers de films manquants.",
  "jobs.builtin.LibraryScanSeries.name": "Analyse de bibliothèque : séries",
  "jobs.builtin.LibraryScanSeries.description":
    "Analyse la bibliothèque de séries et rapproche les fichiers d'épisodes.",
  "jobs.builtin.LibraryScanAnime.name": "Analyse de bibliothèque : anime",
  "jobs.builtin.LibraryScanAnime.description":
    "Analyse la bibliothèque d'anime et rapproche les fichiers d'épisodes.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Actualisation de bibliothèque en arrière-plan : films",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Actualisation légère de la bibliothèque de films pour les dossiers ou fichiers nouvellement découverts.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Actualisation de bibliothèque en arrière-plan : séries",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Actualisation légère des séries qui découvre les nouveaux dossiers et les ajouts de fichiers.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Actualisation de bibliothèque en arrière-plan : anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Actualisation légère des anime qui découvre les nouveaux dossiers et les ajouts de fichiers.",
  "jobs.builtin.ProwlarrSync.name": "Synchronisation Prowlarr",
  "jobs.builtin.ProwlarrSync.description":
    "Synchronise les parents Prowlarr gérés activés et rapproche les indexeurs enfants.",
  "jobs.builtin.RssSync.name": "Synchronisation RSS",
  "jobs.builtin.RssSync.description":
    "Récupère les flux RSS des indexeurs activés et évalue les nouvelles releases.",
  "jobs.builtin.SubtitleSearch.name": "Recherche de sous-titres",
  "jobs.builtin.SubtitleSearch.description":
    "Recherche les sous-titres manquants des médias surveillés.",
  "jobs.builtin.PluginRegistryRefresh.name":
    "Actualisation du catalogue de plugins",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Actualise les métadonnées du catalogue des plugins installés.",
  "jobs.builtin.Housekeeping.name": "Entretien",
  "jobs.builtin.Housekeeping.description":
    "Nettoie les enregistrements obsolètes et purge les artefacts expirés.",
  "jobs.builtin.HealthChecks.name": "Contrôles d'état",
  "jobs.builtin.HealthChecks.description":
    "Exécute les contrôles d'état du système configurés.",
  "jobs.builtin.AutoBackup.name": "Sauvegarde automatique",
  "jobs.builtin.AutoBackup.description":
    "Crée un instantané de sauvegarde quotidien et conserve les sauvegardes automatiques réussies les plus récentes.",
  "jobs.builtin.PendingReleaseProcessing.name":
    "Traitement des releases en attente",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Tâche de compatibilité ; les releases en attente sont réévaluées pendant la synchronisation RSS.",
  "jobs.builtin.StagedNzbPrune.name": "Purge des NZB préparés",
  "jobs.builtin.StagedNzbPrune.description":
    "Purge les artefacts NZB préparés expirés.",
  "jobs.builtin.FullHashBackfill.name":
    "Remplissage rétroactif des hachages complets",
  "jobs.builtin.FullHashBackfill.description":
    "Calcule lentement les hachages de contenu complets manquants, afin que la détection des doublons et la vérification des déplacements aient de quoi comparer.",
  "jobs.builtin.DiscoverySync.name": "Synchronisation de la découverte",
  "jobs.builtin.DiscoverySync.description":
    "Évalue la fraîcheur de la découverte locale et actualise les instantanés de découverte SMG.",
  "jobs.builtin.ArtworkEncoding.name": "Encodage des illustrations",
  "jobs.builtin.ArtworkEncoding.description":
    "Encode les illustrations en attente pendant la nuit ; Exécuter maintenant ignore la plage nocturne.",
  "jobs.builtin.TitleImageCacheRefresh.name":
    "Actualisation du cache d'images des titres",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Actualise les URL des illustrations distantes depuis SMG et reconstruit les images de titres traitées localement.",
  "jobs.builtin.TitleDeletion.name": "Suppression de titres",
  "jobs.builtin.TitleDeletion.description":
    "Supprime les titres sélectionnés du catalogue.",
  "jobs.builtin.LibraryDeletion.name": "Suppression de bibliothèque",
  "jobs.builtin.LibraryDeletion.description":
    "Supprime une bibliothèque et retire ses titres du catalogue, en laissant les fichiers sur le disque.",
  "jobs.builtin.TitleRename.name": "Renommage de titres",
  "jobs.builtin.TitleRename.description":
    "Renomme les fichiers des titres sélectionnés.",
  "jobs.builtin.MediaFileRescore.name": "Actualisation des scores de fichiers",
  "jobs.builtin.MediaFileRescore.description":
    "Évalue les fichiers sélectionnés selon les règles de notation actuelles.",
  "jobs.builtin.MediaFileDeletion.name": "Suppression de fichier multimédia",
  "jobs.builtin.MediaFileDeletion.description":
    "Supprime un fichier multimédia du disque et du catalogue.",
  "jobs.builtin.RecycleBinRestore.name": "Restauration depuis la corbeille",
  "jobs.builtin.RecycleBinRestore.description":
    "Restaure un fichier de la corbeille dans sa bibliothèque.",
  "jobs.builtin.RecycleBinPurge.name": "Purge de la corbeille",
  "jobs.builtin.RecycleBinPurge.description":
    "Supprime définitivement les fichiers de la corbeille sélectionnés.",
  "jobs.builtin.AcquisitionSearch.name": "Recherche d'acquisition",
  "jobs.builtin.AcquisitionSearch.description":
    "Recherche d'acquisition interactive sur les périmètres recherchés/mise à niveau sélectionnés.",
  "jobs.builtin.ReleaseGrab.name": "Récupération de release",
  "jobs.builtin.ReleaseGrab.description":
    "Transmet en arrière-plan une release choisie par l'opérateur à un client de téléchargement.",
  "jobs.builtin.ApplicationUpgrade.name": "Mise à niveau de l'application",
  "jobs.builtin.ApplicationUpgrade.description":
    "Télécharge, vérifie et applique une mise à niveau signée de l'application.",
  "jobs.builtin.LifecycleRuleEvaluation.name":
    "Évaluation des règles de cycle de vie",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Démarre et fait expirer les baux de demande selon la planification. Chaque règle de cycle de vie s'évalue selon sa propre planification ; l'exécuter maintenant évalue toutes les règles activées sans jamais exécuter d'action.",
  "jobs.builtin.MediaServerSignalSync.name":
    "Synchronisation des signaux du serveur multimédia",
  "jobs.builtin.MediaServerSignalSync.description":
    "Lit l'état de lecture des comptes liés vérifiés sur les connexions de serveur multimédia activées et l'enregistre sous forme de signaux de visionnage normalisés.",
  "jobs.builtin.ListSync.name": "Synchronisation des listes",
  "jobs.builtin.ListSync.description":
    "Lit les abonnements de listes arrivés à échéance, puis ajoute, demande ou enregistre leurs titres selon les paramètres de chaque liste.",
  "jobs.builtin.LocationOperation.name": "Opération d'emplacement",
  "jobs.builtin.LocationOperation.description":
    "Déplace le contenu des titres et leur emplacement dans le catalogue entre racines ou bibliothèques.",
  "jobs.builtin.ExternalRuleImport.name": "Importation de règles externes",
  "jobs.builtin.ExternalRuleImport.description":
    "Importe des formats personnalisés Sonarr ou Radarr, ou des groupes de règles Maintainerr, sous forme de règles désactivées.",
  "jobs.builtin.CustomJob.name": "Tâche personnalisée",
  "jobs.builtin.CustomJob.description":
    "Exécute un script défini par l'utilisateur selon sa propre planification.",
  "jobs.builtinText.Manual_only": "Manuel uniquement",
  "jobs.builtinText.Every_2_hours": "Toutes les 2 heures",
  "jobs.builtinText.Every_6_hours": "Toutes les 6 heures",
  "jobs.builtinText.Every_8_hours": "Toutes les 8 heures",
  "jobs.builtinText.Every_12_hours": "Toutes les 12 heures",
  "jobs.builtinText.Every_24_hours": "Toutes les 24 heures",
  "jobs.builtinText.Every_15_minutes": "Toutes les 15 minutes",
  "jobs.builtinText.Every_hour": "Toutes les heures",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Quotidien à l'heure locale configurée",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Évaluateur de découverte dynamique avec filet de sécurité quotidien",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Toutes les 30 minutes, de 02:00 à 06:00, heure locale de l'hôte",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Réévalué pendant la synchronisation RSS",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Cadencé par le planificateur pour chaque indexeur (objectif de 15 minutes)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Selon l'intervalle des paramètres de sous-titres",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Encode les illustrations en attente. Exécuter maintenant ignore la plage nocturne. En attente d'illustrations à traiter.",
  "providerConfig.Known_provider": "Fournisseur connu",
  "providerConfig.Base_URL": "URL de base",
  "providerConfig.API_Key": "Clé d'API",
  "providerConfig.API_key": "Clé d'API",
  "providerConfig.API_Path": "Chemin de l'API",
  "providerConfig.API_path": "Chemin de l'API",
  "providerConfig.Host": "Hôte",
  "providerConfig.Hostname": "Nom d'hôte",
  "providerConfig.Port": "Port",
  "providerConfig.Username": "Nom d'utilisateur",
  "providerConfig.Password": "Mot de passe",
  "providerConfig.Category": "Catégorie",
  "providerConfig.Categories": "Catégories",
  "providerConfig.Tags": "Étiquettes",
  "providerConfig.Priority": "Priorité",
  "providerConfig.Default": "Par défaut",
  "providerConfig.Custom": "Personnalisé",
  "providerConfig.None": "Aucun",
  "providerConfig.Timeout": "Délai d'expiration",
  "providerConfig.Request_timeout": "Délai d'expiration des requêtes",
  "providerConfig.Use_SSL": "Utiliser SSL",
  "providerConfig.Verify_SSL": "Vérifier SSL",
  "providerConfig.Verify_SSL_certificate": "Vérifier le certificat SSL",
  "providerConfig.URL_Base": "Base d'URL",
  "providerConfig.URL_base": "Base d'URL",
  "providerConfig.URL_Path": "Chemin d'URL",
  "providerConfig.Download_directory": "Répertoire de téléchargement",
  "providerConfig.Completed_directory":
    "Répertoire des téléchargements terminés",
  "providerConfig.Polling_interval": "Intervalle d'interrogation",
  "providerConfig.Rate_limit": "Limite de débit",
  "providerConfig.Search_limit": "Limite de recherche",
  "providerConfig.Page_size": "Taille de page",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "Activer le RSS",
  "providerConfig.Enable_search": "Activer la recherche",
  "providerConfig.Seed_ratio": "Ratio de partage",
  "providerConfig.Seed_time": "Durée de partage",
  "providerConfig.Minimum_seeders": "Seeders minimum",
  "providerConfig.about": "À propos de {{label}}",
  "providerConfig.browse": "Parcourir {{label}}",
  "providerConfig.select": "Sélectionner {{label}}",
  "jobs.artworkWindow":
    "Tous les jours de {{start}} à {{end}}, heure locale de l'hôte ; heure actuelle de l'hôte : {{clock}}",
  "uiAttr.Replace_download": "Remplacer le téléchargement",
  "uiAttr.Keep_current": "Conserver l'actuel",
  "uiAttr.Revoke_key": "Révoquer la clé",
  "uiAttr.Cancel": "Annuler",
  "uiAttr.All": "Tous",
  "uiAttr.Global": "Global",
  "uiAttr.Apply_update": "Appliquer la mise à jour",
  "uiAttr.Uninstall": "Désinstaller",
  "uiAttr.Back": "Retour",
  "permissions.MANAGE_USERS": "Gérer les utilisateurs",
  "permissions.MANAGE_PERMISSIONS": "Gérer les permissions",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Gérer les paramètres système",
  "permissions.MANAGE_CATALOG_SETTINGS": "Gérer les paramètres du catalogue",
  "permissions.MANAGE_LISTS": "Gérer les listes",
  "permissions.VIEW": "Consulter",
  "permissions.MANAGE_TITLES": "Gérer les titres",
  "permissions.RESOLVE_IMPORTS": "Résoudre les importations",
  "permissions.MANAGE_LIBRARY": "Gérer la bibliothèque",
  "permissions.REQUEST": "Demander",
  "permissions.AUTO_APPROVE_REQUESTS": "Approuver automatiquement les demandes",
  "permissions.MANAGE_SUBTITLES": "Gérer les sous-titres",
  "permissions.selectAll": "Tout sélectionner",
  "permissions.unselectAll": "Tout désélectionner",
  "permissions.facet.MOVIE": "Film",
  "permissions.facet.SERIES": "Série",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "Révoquée",
  "apiKeys.ui.Expired": "Expirée",
  "apiKeys.ui.Policy_disabled": "Désactivée par la politique",
  "apiKeys.ui.Active": "Active",
  "apiKeys.ui.Enter_a_name_for_this_API_key":
    "Saisissez un nom pour cette clé d'API.",
  "apiKeys.ui.API_key_copied": "Clé d'API copiée",
  "apiKeys.ui.Copy_API_key": "Copier la clé d'API",
  "apiKeys.ui.30_days": "30 jours",
  "apiKeys.ui.90_days": "90 jours",
  "apiKeys.ui.1_year": "1 an",
  "apiKeys.ui.Never": "Jamais",
  "apiKeys.ui.Creating": "Création…",
  "apiKeys.ui.Create_API_key": "Créer une clé d'API",
  "apiKeys.ui.Revoking": "Révocation…",
  "apiKeys.ui.Revoke": "Révoquer",
  "jobs.artworkWait.nightly":
    "Encode les illustrations en attente. Exécuter maintenant ignore la plage nocturne. En attente de la plage nocturne.",
  "jobs.artworkWait.scan":
    "Encode les illustrations en attente. Exécuter maintenant ignore la plage nocturne. En attente des analyses de bibliothèque.",
  "auth.mfaVerify": "Vérifier",
  "auth.mfaVerifying": "Vérification",
  "oauth.authorizeClient": "Autoriser {{name}}",
  "oauth.authorizeIntegration": "Autoriser l'intégration",
  "oauth.ui.ready": "prêt",
  "oauth.ui.exactCallback": "Rappel exact : {{url}}",
  "oauth.ui.editApplication": "Modifier {{name}}",
  "apiKeys.ui.Action": "Action",
  "apiKeys.ui.Managed": "Gérée",
  "apiKeys.ui.Actor": "Acteur",
  "apiKeys.ui.Created": "Créée",
  "apiKeys.ui.Last_used": "Dernière utilisation",
  "apiKeys.ui.revokeDescription":
    "« {{label}} » cessera de fonctionner immédiatement. Cette action est irréversible.",
  "routeError.serverStatusText":
    "Le serveur a renvoyé une erreur ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Détails techniques",
  "routeError.retry": "Réessayer",
  "mediaFile.bitDepthValue": "{{depth}} bits",
  "setup.sourceImportProgress": "Importation des sources",
  "setup.sourceImportInvalidRequest":
    "Une source sélectionnée est indisponible. Actualisez la découverte des sources et sélectionnez-la à nouveau.",
  "setup.sourceImportSelectionChanged":
    "Les sources envoyées ne peuvent plus être modifiées. Relancez les sources en échec depuis le Récapitulatif.",
  "setup.sourceImportNotOwned":
    "Cette importation de sources n’est pas disponible pour votre compte.",
  "setup.sourceImportQueueFull":
    "La capacité d’importation des sources est atteinte. Réessayez lorsqu’une autre importation sera terminée.",
  "setup.sourceImportActive":
    "Cette importation de sources est toujours en cours.",
  "setup.sourceImportNotRetryable":
    "Seules les sources en échec ou interrompues peuvent être relancées ou ignorées.",
  "setup.sourceImportUnresolved":
    "Relancez ou ignorez explicitement les sources non résolues avant de terminer la configuration.",
  "setup.sourceImportCredentialRequired":
    "Saisissez l’identifiant de la source avant de continuer.",
  "setup.sourceImportConfigConflict":
    "La configuration réservée a changé. Vérifiez la source avant de relancer.",
  "setup.sourceImportSourceNotReady":
    "Attendez la fin de la découverte des sources avant de continuer.",
  "setup.sourceImportResume": "Se reconnecter à la progression",
  "setup.sourceImportLoading":
    "Chargement de la progression de l’importation des sources",
  "setup.sourceImportCredential": "Identifiant corrigé pour {{name}}",
  "setup.sourceImportRetry": "Relancer les sources en échec",
  "setup.sourceImportSkip": "Ignorer cette source",
  "setup.sourceImportItemFailed":
    "Vérifiez la connexion et les identifiants, puis relancez ou ignorez.",
  "setup.sourceImportState.queued": "En file d’attente",
  "setup.sourceImportState.installing": "Installation du fournisseur",
  "setup.sourceImportState.checking": "Vérification de la connexion",
  "setup.sourceImportState.saving": "Enregistrement de la configuration",
  "setup.sourceImportState.succeeded": "Importée",
  "setup.sourceImportState.failed": "Échec",
  "setup.sourceImportState.interrupted": "Interrompue",
  "setup.sourceImportState.skipped": "Ignorée",
  "setup.fetchingMonitoredStatus": "Récupération de l'état de surveillance…",
  "setup.fetchingMonitoredStatusDetail":
    "Récupération en arrière-plan de l'état de surveillance de chaque titre depuis vos instances.",
  "setup.monitoredStatusSynced": "État de surveillance synchronisé",
  "setup.monitoredStatusSyncedDetail":
    "L'état de surveillance de chaque titre a été récupéré depuis vos instances.",
  "setup.importGateHint":
    "L'importation ne peut pas se terminer avant la fin de la synchronisation de l'état de surveillance.",
  "setup.importGateDoneHint":
    "Terminé — vous pouvez maintenant terminer l'importation.",
  "setup.titlesFetched": "{{fetched}} / {{total}} titres",
  "setup.importWarmupFailedTitle":
    "Échec de la synchronisation de l'état de surveillance",
  "setup.importWarmupFailedDetail":
    "Scryer n'a pas pu terminer la récupération de l'état de surveillance depuis vos instances. Vérifiez les connexions et réessayez.",
  "setup.importWarmupRetrying": "Relance de la synchronisation…",
  "setup.importWarmupSessionExpiredTitle":
    "La préparation de l'importation a expiré",
  "setup.importWarmupSessionExpired":
    "Votre préparation d'importation n'est plus disponible — Scryer a peut-être redémarré, ou elle est restée inactive trop longtemps. Reconnectez-vous à vos instances pour lancer une nouvelle importation.",
  "setup.importReconnect": "Se reconnecter",
  "setup.applyingImport": "Application de l'importation…",
  "setup.applyingImportDetail":
    "Écriture de l'état de surveillance importé dans vos bibliothèques. Cette opération continue si vous quittez la page.",
  "setup.importApplied": "Importation appliquée",
  "setup.importAppliedDetail":
    "L'état de surveillance de chaque titre importé a été écrit dans vos bibliothèques.",
  "setup.importFinalizeFailedTitle":
    "La finalisation de l'importation a échoué",
  "setup.importFileEvidence":
    "{{source}} a fourni les détails de release de {{direct}} fichiers directement et de {{history}} autres via l'historique des téléchargements.",
  "setup.importFileEvidencePartial":
    "Certains détails de fichiers ou l'historique des téléchargements n'ont pas pu être lus. L'analyse utilisera les détails de release disponibles.",
  "settings.libraryScanArrEvidence":
    "Les détails de release proviennent des fichiers Arr pour {{direct}} fichiers et de l'historique associé pour {{history}} autres. Conflits ignorés : {{conflicts}}.",
  "setup.titlesApplied": "{{applied}} / {{total}} titres",
  "setup.importUnmappedRootsNotice":
    "Certains dossiers sources détectés n'ont pas encore de bibliothèque. Revenez à l'étape Bibliothèques pour les associer avant de terminer.",
  "qualityProfile.decisionOrder": "Ordre de décision",
  "qualityProfile.decisionOrderInfo":
    "Lorsque deux releases respectent ce profil, Scryer examine ces étapes de haut en bas. La première étape qui les distingue tranche. Le score décide toujours en dernier.",
  "qualityProfile.decisionGateQualityTier": "Niveau de qualité",
  "qualityProfile.decisionGateQualityTierDescription":
    "La release du niveau classé plus haut dans la préférence de qualité de ce profil l'emporte.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "Pour un même niveau et un même groupe, un PROPER ou REPACK plus récent l'emporte.",
  "qualityProfile.decisionGatePreferredLanguage": "Langue préférée",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "La release dont l'audio est classé plus haut dans les langues audio préférées de la bibliothèque l'emporte.",
  "qualityProfile.decisionGateOptionalLanguages": "Langues facultatives",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "La release qui contient le plus de langues audio facultatives de la bibliothèque l'emporte.",
  "qualityProfile.decisionGateUnknown": "Étape inconnue ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "Cette version de l'application web ne reconnaît pas cette étape. Elle reste à sa place.",
  "qualityProfile.decisionGateScore": "Score",
  "qualityProfile.decisionGateScoreDescription":
    "Le score le plus élevé l'emporte. Le score est toujours la dernière étape.",
  "qualityProfile.decisionScoreLocked": "Toujours en dernier",
  "qualityProfile.decisionStepRemove":
    "Retirer {{value}} de l'ordre de décision",
  "qualityProfile.decisionStepAdd": "Ajouter {{value}} à l'ordre de décision",
  "qualityProfile.decisionAvailableSteps": "Étapes non utilisées",
  "qualityProfile.decisionAllStepsInUse": "Toutes les étapes sont utilisées.",
  "qualityProfile.decisionWarningTierAbsent":
    "Sans l'étape niveau de qualité, une release de niveau inférieur peut remplacer un fichier de niveau supérieur, et le niveau limite ne s'applique pas. Seul le score limite arrête la recherche de mises à niveau ; sans score limite, le profil est satisfait dès qu'il a un fichier.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "Une étape de langue précède le niveau de qualité : une release de niveau inférieur dans une langue préférée peut donc remplacer un fichier de niveau supérieur.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Sans l'étape PROPER/REPACK, les releases PROPER et REPACK ne sont pas préférées automatiquement. Les règles de score peuvent toujours les récompenser.",
  "qualityProfile.decisionNoteLanguageGates":
    "Les étapes de langue n'ont d'effet que si la bibliothèque a des langues audio préférées ou facultatives définies.",
  "qualityProfile.cutoffTierNotApplicable":
    "Non applicable sans l'étape niveau de qualité dans l'ordre de décision.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Chaque étape ne peut apparaître qu'une seule fois dans l'ordre de décision d'un profil de qualité.",
  "qualityProfile.qualityPreferenceHelp":
    "Préférence la plus élevée en premier. Les releases sont comparées selon cet ordre à l'étape niveau de qualité de l'ordre de décision. Les nouveaux niveaux sont ajoutés avec la préférence la plus basse.",
  "qualityProfile.moveQualityTierUp": "Monter {{value}}",
  "qualityProfile.moveQualityTierDown": "Descendre {{value}}",
  "qualityProfile.dragQualityTier": "Faire glisser pour réordonner {{value}}",
  "qualityProfile.decidedBy": "Décidé par : {{step}}",
  "qualityProfile.cutoffScore": "Score limite",
  "qualityProfile.cutoffScoreInfo":
    "Dès que le fichier sur le disque atteint ce score, le profil cesse de chercher des mises à niveau. Laissez vide pour ne pas utiliser de score limite.",
  "qualityProfile.cutoffScorePlaceholder": "Pas de score limite",
  "qualityProfile.decisionStepDrag": "Faire glisser pour réordonner {{value}}",
  "qualityProfile.decisionStepMoveUp": "Monter {{value}}",
  "qualityProfile.decisionStepMoveDown": "Descendre {{value}}",
  "ruleOutput.lifecycle.add_tags": "Ajouter des étiquettes",
  "ruleOutput.lifecycle.remove_tags": "Retirer des étiquettes",
  "ruleOutput.lifecycle.set_quality_profile": "Changer de profil de qualité",
  "ruleOutput.lifecycle.monitor": "Surveiller",
  "ruleOutput.lifecycle.search": "Rechercher",
  "ruleOutput.lifecycle.fetch_subtitles": "Récupérer les sous-titres",
  "ruleOutput.lifecycle.move_to_library": "Déplacer vers la bibliothèque",
  "ruleOutput.lifecycle.move_to_root": "Déplacer vers le dossier racine",
  "ruleOutput.lifecycle.unmonitor": "Arrêter la surveillance",
  "ruleOutput.lifecycle.delete_files": "Supprimer les fichiers",
  "ruleOutput.lifecycle.delete_title": "Supprimer le titre et les fichiers",
  "ruleOutput.lifecycle.notify": "Notifier",
  "ruleOutput.lifecycle.monitor_season": "Surveiller la saison",
  "ruleOutput.lifecycle.fetch_season_subtitles":
    "Récupérer les sous-titres de la saison",
  "ruleOutput.lifecycle.unmonitor_season":
    "Arrêter la surveillance de la saison",
  "ruleOutput.lifecycle.delete_season_files":
    "Supprimer les fichiers de la saison",
  "ruleOutput.lifecycle.notify_season": "Notifier au sujet de la saison",
  "ruleOutput.lifecycle.monitor_episode": "Surveiller l'épisode",
  "ruleOutput.lifecycle.fetch_episode_subtitles":
    "Récupérer les sous-titres de l'épisode",
  "ruleOutput.lifecycle.unmonitor_episode":
    "Arrêter la surveillance de l'épisode",
  "ruleOutput.lifecycle.delete_episode_files":
    "Supprimer les fichiers de l'épisode",
  "ruleOutput.lifecycle.notify_episode": "Notifier au sujet de l'épisode",
  "ruleSubject.lifecycle.title": "Titre",
  "ruleSubject.lifecycle.season": "Saison",
  "ruleSubject.lifecycle.episode": "Épisode",
  "ruleOutput.lifecycle.notify.placeholder": "Texte de la notification",
  "ruleOutput.request.approve": "Approuver",
  "ruleOutput.request.deny": "Refuser",
  "ruleOutput.request.manual": "Mettre en attente d'examen",
  "ruleOutput.request.set_quality_profile": "Profil de qualité",
  "ruleOutput.request.set_lease_days": "Bail",
  "ruleOutput.request.set_lease_days.placeholder":
    "Jours, ou 0 pour conserver indéfiniment",
  "ruleOutput.request.set_monitor": "Surveillance",
  "ruleOutput.request.set_monitor_seasons": "Saisons surveillées",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Numéros de saison, séparés par des virgules",
  "ruleOutput.request.set_required_audio_languages": "Langues audio requises",
  "ruleOutput.request.set_preferred_audio_languages": "Langues audio préférées",
  "ruleOutput.request.disable_quality_profiles":
    "Désactiver des profils de qualité",
  "ruleOutput.request.add_tags": "Ajouter des étiquettes",
  "ruleOutput.request.notify": "Notifier",
  "ruleOutput.request.mark_bad": "Marquer le fichier comme défectueux",
  "ruleOutput.request.reject_report": "Rejeter le signalement",
  "ruleOutput.request.notify.placeholder": "Texte de la notification",
  "ruleOutput.request.reasons": "Codes de motif",
  "ruleOutput.request.reasons.placeholder": "Un code de motif par ligne",
  "settings.proxyReachThrough": "Joindre via",
  "settings.proxyReachThroughHelp":
    "Scryer envoie ses requêtes à ce solveur via le proxy de transport ou le tunnel choisi. Direct joint le solveur depuis le réseau de Scryer.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "Un solveur de défis ne peut pas être joint via un autre solveur de défis.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "Un solveur de défis ne peut pas être joint via lui-même.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "Le proxy ou le tunnel permettant de joindre le solveur est introuvable.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "Le proxy ou le tunnel permettant de joindre le solveur est désactivé.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Seul un solveur de défis peut être joint via un autre proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "Un ou plusieurs solveurs de défis sont joints via ce proxy. Modifiez-les d'abord.",
  "tours.onboarding.welcome.title": "Bienvenue dans Scryer",
  "tours.onboarding.welcome.body":
    "Scryer trouve, télécharge et range vos films, séries et anime. Voici un petit tour d'horizon ; vous pouvez le passer à tout moment.",
  "tours.onboarding.search.title": "Rechercher partout",
  "tours.onboarding.search.body":
    "Trouvez un titre, un réglage ou une action depuis n'importe où. Appuyez sur ⌘K ou Ctrl+K pour ouvrir la recherche au clavier.",
  "tours.onboarding.libraries.title": "Vos bibliothèques",
  "tours.onboarding.libraries.body":
    "Films, séries et anime ont chacun leur bibliothèque : ce que vous avez, ce qui manque et ce qui arrive.",
  "tours.onboarding.discover.title": "Découvrir et demander",
  "tours.onboarding.discover.body":
    "Parcourez des suggestions tirées de vos bibliothèques, demandez un titre et suivez chaque demande dans Demandes.",
  "tours.onboarding.lists.title": "Listes",
  "tours.onboarding.lists.body":
    "Suivez des listes de fournisseurs comme Trakt ou votre watchlist Plex. Scryer les garde synchronisées et ajoute ou demande leurs titres pour vous.",
  "tours.onboarding.activity.title": "Activité",
  "tours.onboarding.activity.body":
    "Les téléchargements et importations en direct, et tout ce qui attend une décision de votre part.",
  "tours.onboarding.indexers.title": "Indexeurs et clients de téléchargement",
  "tours.onboarding.indexers.body":
    "Scryer a besoin d'au moins un indexeur pour trouver des releases et d'un client de téléchargement pour les récupérer. Les clients de téléchargement sont juste en dessous.",
  "tours.onboarding.indexers.action": "Ajouter un indexeur",
  "tours.onboarding.qualityProfiles.title": "Profils de qualité",
  "tours.onboarding.qualityProfiles.body":
    "Un profil de qualité fixe les qualités qu'un titre peut avoir et le moment où Scryer continue à chercher une meilleure release.",
  "tours.onboarding.rules.title": "Règles",
  "tours.onboarding.rules.body":
    "Les règles notent les releases, pour que Scryer privilégie celles que vous voulez et écarte les autres.",
  "tours.onboarding.mediaServers.title": "Serveurs multimédias",
  "tours.onboarding.mediaServers.body":
    "Connectez Jellyfin / Silo, Plex ou Emby pour que Scryer sache ce que vous avez regardé. Pour que votre serveur s'actualise quand Scryer importe quelque chose, installez aussi le plugin de ce serveur dans Plugins.",
  "tours.onboarding.notifications.title": "Notifications",
  "tours.onboarding.notifications.body":
    "Soyez prévenu des captures, des importations et de tout ce qui demande votre attention, là où vous le souhaitez. Ajoutez des services depuis ce panneau Plugins. Jellyfin / Silo, Plex et Emby s'y trouvent aussi : votre serveur ne s'actualise après une importation qu'une fois son plugin installé depuis ce panneau, même s'il est déjà connecté dans Serveurs multimédias.",
  "tours.onboarding.plugins.title": "Plugins",
  "tours.onboarding.plugins.body":
    "Les plugins ajoutent des indexeurs, des clients de téléchargement et des services de notification. Installez-les et mettez-les à jour ici.",
  "tours.stepOf": "Étape {{current}} sur {{total}}",
  "tours.skip": "Passer la visite",
  "tours.back": "Retour",
  "tours.next": "Suivant",
  "tours.done": "Terminé",
  "tours.saveFailed":
    "La progression de la visite n’a pas pu être enregistrée ; elle pourrait réapparaître.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "L'autre titre fait l'objet d'une autre modification. Réessayez quand elle sera terminée.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Impossible de savoir si les deux noms désignent un même fichier, rien n'a donc été modifié.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "Vous n'avez pas l'autorisation de modifier l'autre titre.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "L'autre titre ou son fichier n'existe plus.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "Le fichier de film partagé n'a pas pu être traité en raison d'une erreur inattendue.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "Cela remplacerait un fichier marqué comme défectueux pour le titre, l'opération attend donc une vérification.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "Ce signalement n'est pas éligible à l'action sélectionnée.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Le fichier n'a pas pu être supprimé.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "Les détails sont trop longs. Utilisez au plus 4096 caractères.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Décrivez le problème lorsque le motif est « Autre chose ».",
  "error.reason.MEDIA_REASON_UNKNOWN":
    "Ce motif de signalement n'est pas reconnu.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "Ce fichier a d'autres liens physiques ; le supprimer ne libérerait donc pas d'espace. Marquez-le plutôt comme défectueux.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "Ce fichier est lié physiquement à sa copie de téléchargement. Supprimez les deux noms, ou annulez.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "La suppression d'un fichier signalé n'est pas prise en charge sur cette plateforme. Marquez-le plutôt comme défectueux.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "Cet élément est un fichier marqué comme défectueux pour son titre. Confirmez pour le restaurer et retirer ce marquage.",
  "settings.overlays.pushItemSeasons": "Affiches de saison :",
  "settings.overlays.pushItemEpisodes": "Vignettes d'épisode :",
  "settings.overlays.pushItemBadged":
    "{{count}} avec une image de Scryer",
  "settings.overlays.pushItemUnsupported":
    "{{count}} non pris en charge par le serveur",
  "settings.overlays.pushItemSkipped": "{{count}} ignorés",
  "settings.overlays.showDeletionDates":
    "Afficher les dates de suppression du cycle de vie",
  "settings.overlays.showDeletionDatesHelp":
    "Les titres, saisons et épisodes qu’une règle de cycle de vie va bientôt supprimer affichent un badge « part dans N jours » sur les serveurs multimédias où l’envoi des affiches est activé, et dans Scryer. Les superpositions de la bibliothèque n’ont pas besoin d’être activées.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "L’adresse de l’API Silo doit être une URL HTTP ou HTTPS sans identifiants, requête ni fragment.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "L’adresse de l’API Silo n’a pas répondu comme Silo.",
  "settings.mediaServerSiloApiUrl": "Adresse de l’API Silo",
  "settings.mediaServerSiloApiUrlHelp":
    "Pour une connexion Jellyfin servie par Silo : l’adresse de l’API propre à Silo, que Scryer utilise pour ce que l’API de Jellyfin ne permet pas, comme l’envoi des superpositions. Laisser vide pour Jellyfin.",
  "settings.mediaServerSiloDetected": "Silo détecté",
  "settings.overlays.title": "Superpositions",
  "settings.overlays.navTemplates": "Modèles de bibliothèque",
  "settings.overlays.navCollections": "Listes et collections",
  "settings.overlays.navSync": "Synchronisation",
  "settings.overlays.collectionsDescription":
    "Affiches des listes affichées dans Plex comme collections. Choisissez sur la page Listes quelles listes deviennent des collections, et dans quel ordre.",
  "settings.overlays.description":
    "Badges de qualité (résolution, HDR, audio, édition) dessinés sur les affiches à partir des fichiers multimédias de chaque titre. Les originaux sont conservés, et les affiches sont reconstruites automatiquement après les importations et les mises à niveau.",
  "settings.overlays.loadError":
    "Les paramètres des superpositions n’ont pas pu être chargés.",
  "settings.overlays.saveError":
    "La modification n’a pas pu être enregistrée.",
  "settings.overlays.revertError":
    "Les affiches n’ont pas pu être rétablies.",
  "settings.overlays.validateError": "Le modèle n’a pas pu être vérifié.",
  "settings.overlays.statusTitle": "État",
  "settings.overlays.counts":
    "{{rendered}} affiches sur {{total}} dans les bibliothèques activées portent des superpositions.",
  "settings.overlays.failedCount": "Échec du rendu : {{count}}.",
  "settings.overlays.noArtworkCount":
    "{{count}} n’ont pas encore d’image d’affiche sur laquelle dessiner ; elles seront rendues dès que les métadonnées fourniront une affiche.",
  "settings.overlays.rebuild": "Reconstruire maintenant",
  "settings.overlays.rebuildQueued":
    "Reconstruction des superpositions lancée. Les affiches inchangées sont ignorées.",
  "settings.overlays.passRunning":
    "Reconstruction : {{processed}} titres vérifiés sur {{total}}, {{rendered}} rendus à nouveau.",
  "settings.overlays.passQueued": "Reconstruction en file d’attente.",
  "settings.overlays.pushTitle": "Serveurs multimédias",
  "settings.overlays.pushHelp":
    "Envoie chaque affiche avec superposition à l’élément auquel son titre est associé sur le serveur. Les affiches Plex sont verrouillées, et Plex n’est pas sollicité pendant ses heures de maintenance planifiées. Une connexion Jellyfin détectée comme Silo reçoit les affiches via l’API propre à Silo. Une affiche que vous modifiez ensuite sur le serveur n’est plus touchée. Désactiver un serveur y remet chaque affiche sans superposition.",
  "settings.overlays.pushFor": "Envoyer les affiches à {{server}}",
  "settings.overlays.pushOn":
    "Les affiches seront envoyées à {{server}}.",
  "settings.overlays.pushOff":
    "Les affiches sans superposition seront remises dans {{server}}.",
  "settings.overlays.pushCounts": "À jour : {{count}}",
  "settings.overlays.pushChangedCount":
    "Modifiées là-bas et laissées telles quelles : {{count}}",
  "settings.overlays.pushFailedCount": "En échec : {{count}}",
  "settings.overlays.pushUnavailable":
    "Injoignable : la connexion est désactivée ou n’a pas d’identifiants.",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "Aucune connexion à un serveur multimédia pour l’instant. Ajoutez-en une dans Serveurs multimédias.",
  "settings.overlays.pushLoadError":
    "Impossible de charger les serveurs multimédias.",
  "settings.overlays.refusal.unavailable":
    "Les superpositions ne sont pas disponibles sur ce serveur.",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "Deux vérifications complètes doivent être espacées d’au moins 15 minutes.",
  "settings.overlays.refusal.templateNameEmpty":
    "Donnez un nom au modèle.",
  "settings.overlays.refusal.previewFacetUnknown":
    "Les affiches d’aperçu proviennent des bibliothèques de films, de séries ou d’anime.",
  "settings.overlays.refusal.pushProviderUnsupported":
    "Les affiches ne peuvent pas être envoyées à ce type de serveur.",
  "settings.overlays.refusal.pushFormatUnsupported":
    "Le serveur n’accepte pas les affiches dans ce format d’image.",
  "settings.overlays.refusal.pushImageTooLarge":
    "L’affiche est restée trop lourde pour être envoyée après réduction.",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "Les collections Plex ne sont pas disponibles sur ce serveur.",
  "settings.overlays.refusal.collectionListNotPublic":
    "Seules les listes publiques peuvent être affichées dans Plex comme collections.",
  "settings.overlays.refusal.collectionNotShown":
    "Affichez d’abord cette liste dans Plex comme collection.",
  "settings.overlays.refusal.collectionProviderNotShown":
    "Aucune liste de ce fournisseur n’est affichée dans Plex.",
  "settings.overlays.refusal.collectionColourInvalid":
    "Indiquez une couleur au format #rrggbb.",
  "settings.overlays.refusal.collectionTextTooLong":
    "Le libellé ne peut pas dépasser 60 caractères.",
  "settings.overlays.refusal.collectionLogoTooLarge":
    "Le logo ne peut pas dépasser 2 Mo.",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "Les logos peuvent être des images PNG, JPEG ou WebP.",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "Le logo doit provenir du fournisseur ou d’un envoi de fichier, ou être omis.",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "Les superpositions d’épisodes sont réservées aux bibliothèques de séries et d’anime.",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "L’image de l’épisode n’a pas pu être récupérée. Une nouvelle tentative aura lieu plus tard.",
  "settings.overlays.revertAll": "Tout rétablir aux originaux",
  "settings.overlays.revertConfirmTitle":
    "Rétablir toutes les affiches ?",
  "settings.overlays.revertConfirm":
    "Les superpositions sont désactivées dans toutes les bibliothèques et chaque affiche est de nouveau servie depuis son original. Les superpositions rendues sont supprimées ; les originaux sont conservés.",
  "settings.overlays.reverted":
    "Affiches rétablies à leur original : {{count}}.",
  "settings.overlays.librariesTitle": "Bibliothèques",
  "settings.overlays.library": "Bibliothèque",
  "settings.overlays.template": "Modèle",
  "settings.overlays.enabled": "Activé",
  "settings.overlays.enableFor":
    "Superpositions d’affiches pour {{library}}",
  "settings.overlays.episodes":
    "Épisodes",
  "settings.overlays.episodesFor":
    "Superpositions d’épisodes pour {{library}}",
  "settings.overlays.enablePostersTitle":
    "Activer les superpositions d’affiches ?",
  "settings.overlays.enablePostersConfirm":
    "Scryer enregistre dans son dossier de données une affiche rendue pour chaque titre de {{library}}. Vérifiez qu’il y a la place.",
  "settings.overlays.enableEpisodesTitle":
    "Activer les superpositions d’épisodes ?",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer enregistre dans son dossier de données sa propre image pour chaque épisode doté d’un fichier dans {{library}}, ce qui peut occuper beaucoup d’espace disque. Scryer remplace les images d’épisodes du serveur multimédia par sa propre copie de l’image fixe d’origine de l’épisode. Si vous désactivez cette option plus tard, c’est l’image fixe simple qui revient, et non une carte de titre personnalisée qui s’y trouvait avant.",
  "settings.overlays.diskEstimatePosters":
    "Espace disque estimé : {{size}} pour {{count}} titres.",
  "settings.overlays.diskEstimateEpisodes":
    "Espace disque estimé : {{size}} pour {{count}} épisodes dotés d’un fichier.",
  "settings.overlays.diskEstimateLoading":
    "Estimation de l’espace disque…",
  "settings.overlays.diskEstimateError":
    "L’espace disque n’a pas pu être estimé.",
  "settings.overlays.episodeStillsTitle":
    "Images d’épisodes",
  "settings.overlays.episodeStillsHelp":
    "Scryer conserve une copie de l’image de chaque épisode pour y dessiner les superpositions d’épisodes. Le comptage lit tous les épisodes de ces bibliothèques ; il ne s’exécute donc qu’à votre demande.",
  "settings.overlays.episodeStillsFailed":
    "Échec de récupération : {{count}}. Le plus souvent : {{reason}}",
  "settings.overlays.episodeStillsNoFailures":
    "Aucune récupération en échec.",
  "settings.overlays.episodeStillsCount":
    "Compter les épisodes",
  "settings.overlays.episodeStillsCounting":
    "Comptage…",
  "settings.overlays.episodeStillsCounts":
    "Épisodes avec un fichier : {{withFile}}. Images conservées : {{ready}}. En attente : {{pending}}.",
  "settings.overlays.episodeStillsLoadError":
    "L’état des images d’épisodes n’a pas pu être chargé.",
  "settings.overlays.episodeStillsCountError":
    "Les épisodes n’ont pas pu être comptés.",
  "settings.overlays.turnOn":
    "Activer",
  "settings.overlays.builtinTemplate": "Intégré",
  "settings.overlays.countdownTitle": "Compte à rebours de suppression",
  "settings.overlays.countdownTemplate": "Modèle de compte à rebours",
  "settings.overlays.countdownTemplateHelp":
    "Dessine le badge qui indique quand un titre sera retiré, sur les affiches dans Scryer et sur les serveurs multimédias. Les vignettes d’épisode gardent le badge intégré sur une ligne.",
  "settings.overlays.countdownStyle.cornerRibbon":
    "Ruban d’angle, en haut à droite",
  "settings.overlays.countdownStyle.cornerRibbonLeft":
    "Ruban d’angle, en haut à gauche",
  "settings.overlays.countdownStyle.flag": "Fanion",
  "settings.overlays.countdownStyle.bookmark": "Marque-page",
  "settings.overlays.countdownStyle.badge": "Pastille",
  "settings.overlays.newCountdownTemplate":
    "Nouveau modèle de compte à rebours",
  "settings.overlays.refusal.countdownTemplateUnknown":
    "Ce modèle de compte à rebours n’existe plus. Choisissez-en un autre.",
  "settings.overlays.renderingTitle": "Rendu",
  "settings.overlays.reconcileHours": "Vérification de sécurité (heures)",
  "settings.overlays.reconcileHelp":
    "Fréquence à laquelle chaque affiche est revérifiée pour les changements manqués et les nouvelles images. Les vérifications ont lieu uniquement la nuit, entre 3 h et 9 h.",
  "settings.overlays.settingsSaved":
    "Paramètres des superpositions enregistrés.",
  "settings.overlays.settingsInvalid":
    "Saisissez un nombre pour les deux paramètres.",
  "settings.overlays.templatesTitle": "Modèles",
  "settings.overlays.newTemplate": "Nouveau modèle",
  "settings.overlays.noTemplates":
    "Aucun modèle personnalisé. Les bibliothèques utilisent le modèle intégré.",
  "settings.overlays.templateName": "Nom",
  "settings.overlays.templateNameRequired": "Donnez un nom au modèle.",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateHelp":
    "Format de modèle version {{version}}. Champs : {{fields}}.",
  "settings.overlays.validate": "Vérifier le modèle",
  "settings.overlays.addBadge": "Ajouter un badge",
  "settings.overlays.badges": "Badges",
  "settings.overlays.noBadges":
    "Aucun badge pour l’instant. Ajoutez-en un ci-dessus.",
  "settings.overlays.removeBadge": "Retirer le badge",
  "settings.overlays.badgeKindResolution": "Résolution",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "Son",
  "settings.overlays.badgeKindEdition": "Édition",
  "settings.overlays.badgeKindStatus": "État de la série",
  "settings.overlays.badgeKindRatings": "Notes",
  "settings.overlays.ratingSources": "Sources",
  "settings.overlays.ratingSourcesNone": "Choisir des sources",
  "settings.overlays.ratingsHelp":
    "Chaque source a une vignette avec son logo et sa note. Les vignettes des sources pour lesquelles un titre n’a pas de note sont omises et les autres se resserrent. L’aperçu montre les notes du titre d’aperçu.",
  "settings.overlays.ratingLayout": "Logo",
  "settings.overlays.ratingLayoutAbove": "Au-dessus de la note",
  "settings.overlays.ratingLayoutBeside": "À côté de la note",
  "settings.overlays.stackDirection": "Empilement",
  "settings.overlays.stackDown": "Vers le bas",
  "settings.overlays.stackUp": "Vers le haut",
  "settings.overlays.stackRight": "Vers la droite",
  "settings.overlays.stackLeft": "Vers la gauche",
  "settings.overlays.stackGap": "Espacement",
  "settings.overlays.textFit": "Ajustement du texte",
  "settings.overlays.textFitOff": "Taille fixe",
  "settings.overlays.textFitShrink": "Réduire pour tenir",
  "settings.overlays.textFitWrap":
    "Retour à la ligne, jusqu’à {{lines}} lignes",
  "settings.overlays.formatLogos": "Afficher les logos de format",
  "settings.overlays.formatLogosHelp":
    "Dessine Dolby Vision, HDR10+, HDR, Dolby Atmos, TrueHD, Digital Plus, DTS-HD et IMAX sous forme de logos, à la taille du texte. Les autres valeurs restent en texte.",
  "settings.overlays.badgeKindCodec": "Codec vidéo",
  "settings.overlays.badgeKindSource": "Source",
  "settings.overlays.badgeKindCountdown":
    "Compte à rebours avant suppression",
  "settings.overlays.countdownToday": "Part aujourd’hui",
  "settings.overlays.countdownTomorrow": "Part demain",
  "settings.overlays.countdownInDays": "Part dans {{count}} jours",
  "settings.overlays.previewOn": "Aperçu sur une affiche issue de",
  "settings.overlays.episodeCoordinatesHelp":
    "Les positions et les tailles sont exprimées sur une grille de {{width}} x {{height}} qui s’adapte à chaque image d’épisode. Faites glisser un badge dans l’aperçu pour le déplacer.",
  "settings.overlays.previewOnEpisodes": "Aperçu sur un épisode issu de",
  "settings.overlays.previewEpisodePlaceholder":
    "Affiché sur une image de substitution. Aucune image d’épisode de votre bibliothèque n’est encore enregistrée.",
  "settings.overlays.episodeTemplatesTitle": "Modèles d’épisode",
  "settings.overlays.newEpisodeTemplate": "Nouveau modèle d’épisode",
  "settings.overlays.noEpisodeTemplates":
    "Aucun modèle d’épisode personnalisé. Les bibliothèques utilisent le modèle d’épisode intégré.",
  "settings.overlays.episodeTemplate": "Modèle d’épisode",
  "settings.overlays.episodeTemplateFor":
    "Modèle d’épisode pour {{library}}",
  "settings.overlays.duplicateTemplate": "Dupliquer",
  "settings.overlays.templateCopyName": "{{name}} (copie)",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    "Les bibliothèques qui utilisent « {{name}} » passent au modèle d’épisode intégré et leurs images d’épisode sont redessinées.",
  "settings.overlays.refusal.templateShapeMismatch":
    "Ce modèle est prévu pour une autre forme d’image. Utilisez un modèle d’affiche pour les affiches et un modèle d’épisode pour les épisodes.",
  "settings.overlays.previewOnMovies": "Films",
  "settings.overlays.previewOnSeries": "Séries",
  "settings.overlays.previewOnAnime": "Anime",
  "settings.overlays.previewShuffle": "Mélanger",
  "settings.overlays.previewLibraryPosterTitle":
    "Affiché sur {{title}} de votre bibliothèque.",
  "settings.overlays.previewCatalogPosterTitle":
    "Affiché sur la petite affiche de {{title}} de la bibliothèque ; le rendu réel utilise l’affiche en taille réelle.",
  "settings.overlays.badgeKindCustom": "Texte",
  "settings.overlays.badgeText": "Texte",
  "settings.overlays.badgeTextHelp":
    "Texte fixe et champs à remplacer, par exemple {{example}}.",
  "settings.overlays.showWhen": "Afficher si",
  "settings.overlays.hideWhen": "Masquer si",
  "settings.overlays.conditionHelp":
    "Le badge s’affiche pour les valeurs cochées sous Afficher si, sauf celles cochées sous Masquer si. Masquer l’emporte.",
  "settings.overlays.conditionTextOnly":
    "Ces conditions utilisent une syntaxe que les listes déroulantes ne peuvent pas afficher ; elles sont donc modifiées en texte : un champ (il a une valeur), champ=a|b ou champ!=a|b, avec ; entre les clauses.",
  "settings.overlays.conditionField": "Afficher pour",
  "settings.overlays.conditionFieldNone": "Toujours (aucune condition)",
  "settings.overlays.conditionAll": "Tous",
  "settings.overlays.conditionNever": "Jamais",
  "settings.overlays.editionValuesHelp":
    "Noms d’édition séparés par des virgules, par exemple Director's Cut, Extended. Laissez Afficher si vide pour afficher le badge pour toutes les éditions. Masquer l’emporte.",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "Largeur",
  "settings.overlays.height": "Hauteur",
  "settings.overlays.fontSize": "Taille de police",
  "settings.overlays.letterSpacing": "Espacement des lettres",
  "settings.overlays.cornerRadius": "Rayon des coins",
  "settings.overlays.backgroundOpacity": "Opacité du fond (%)",
  "settings.overlays.textColor": "Couleur du texte",
  "settings.overlays.backgroundColor": "Couleur du fond",
  "settings.overlays.textAlign": "Alignement du texte",
  "settings.overlays.alignLeft": "Gauche",
  "settings.overlays.alignCenter": "Centre",
  "settings.overlays.alignRight": "Droite",
  "settings.overlays.coordinatesHelp":
    "Les positions et tailles se rapportent à une grille de {{width}} x {{height}} qui s’adapte à chaque affiche. Faites glisser un badge dans l’aperçu pour le déplacer.",
  "settings.overlays.editAsSvg": "Modifier en SVG",
  "settings.overlays.unsupportedTemplate":
    "Ce modèle utilise du SVG que l’éditeur visuel ne peut pas afficher ; il ne peut donc être modifié qu’en SVG ci-dessous.",
  "settings.overlays.resetToBuiltin": "Repartir du modèle intégré",
  "settings.overlays.preview": "Aperçu",
  "settings.overlays.previewRendering": "Rendu de l’aperçu",
  "settings.overlays.previewLibraryPoster":
    "Affiché sur une affiche de votre bibliothèque.",
  "settings.overlays.previewPlaceholder":
    "Affiché sur une image de substitution : aucune affiche rendue pour ce type de bibliothèque pour l’instant.",
  "settings.overlays.previewError": "L’aperçu n’a pas pu être rendu.",
  "settings.overlays.sampleTitle": "Valeurs d’aperçu",
  "settings.overlays.sampleChannels": "Canaux",
  "settings.overlays.sampleNone": "Aucun",
  "settings.overlays.sampleEditionDefault": "Version du réalisateur",
  "settings.overlays.templateValid": "Le modèle est valide.",
  "settings.overlays.deleteTemplateTitle": "Supprimer le modèle ?",
  "settings.overlays.deleteTemplateConfirm":
    "Les bibliothèques qui utilisent « {{name}} » passent au modèle intégré et leurs affiches sont reconstruites.",
  "lists.plexCollection.heading": "Collection Plex",
  "lists.plexCollection.toggle":
    "Afficher cette liste dans Plex comme collection",
  "lists.plexCollection.help":
    "La collection porte le nom de la liste. Les titres y entrent tant qu’ils figurent sur la liste et en sortent quand ils la quittent. Les collections que vous avez créées dans Plex ne sont jamais modifiées.",
  "lists.plexCollection.status":
    "{{pushed}} éléments Plex sont dans la collection, issus de {{titles}} titres de la liste.",
  "lists.plexCollection.failed":
    "{{count}} éléments n’ont pas pu être mis à jour : {{error}}",
  "lists.plexCollection.syncNow":
    "Synchroniser les collections Plex maintenant",
  "lists.plexCollection.syncQueued":
    "Synchronisation des collections Plex lancée.",
  "lists.plexCollection.saveFailed":
    "Impossible de modifier le paramètre de collection Plex.",
  "lists.plexCollection.syncFailed":
    "Impossible de lancer une synchronisation des collections Plex.",
  "lists.plexCollection.sortTitle": "Trié dans Plex comme {{sortTitle}}",
  "lists.plexCollection.order": "Ordre des collections",
  "lists.plexCollection.orderTitle": "Ordre des collections Plex",
  "lists.plexCollection.orderHelp":
    "Chaque fournisseur dispose d’une plage de numéros, de !1000_ à !9000_, dans laquelle ses listes sont triées. Déplacer une liste la garde dans la plage de son fournisseur ; déplacer un fournisseur déplace toute sa plage. Les changements faits dans Plex sont remplacés la prochaine fois que l’ordre change ici.",
  "lists.plexCollection.orderEmpty":
    "Aucune liste n’est encore affichée dans Plex comme collection.",
  "lists.plexCollection.moveUp": "Monter",
  "lists.plexCollection.moveDown": "Descendre",
  "lists.plexCollection.moveFailed":
    "Impossible de modifier l’ordre des collections.",
  "settings.collectionPosters.title": "Affiches de collection",
  "settings.collectionPosters.list": "Liste",
  "settings.collectionPosters.poster": "Affiche",
  "settings.collectionPosters.on": "Activée",
  "settings.collectionPosters.off": "Désactivée",
  "settings.collectionPosters.help":
    "Affiches que Scryer dessine pour les listes affichées dans Plex comme collections : le logo du fournisseur sur la couleur de votre choix, avec le nom de la liste ou un libellé plus court. Scryer n’envoie de nouveau une affiche que lorsque vous modifiez sa conception ici ; une affiche modifiée dans Plex n’est pas touchée d’ici là.",
  "settings.collectionPosters.empty":
    "Aucune liste n’est encore affichée dans Plex comme collection. Activez-en une depuis sa liste sur la page Listes.",
  "settings.collectionPosters.enabled":
    "Dessiner l’affiche de cette collection",
  "settings.collectionPosters.background": "Fond",
  "settings.collectionPosters.label": "Libellé",
  "settings.collectionPosters.labelHelp":
    "Laissez vide pour afficher le nom de la liste.",
  "settings.collectionPosters.logoSource": "Logo",
  "settings.collectionPosters.logoSource.provider": "Logo du fournisseur",
  "settings.collectionPosters.logoSource.custom": "Mon image",
  "settings.collectionPosters.logoSource.none": "Aucun",
  "settings.collectionPosters.logoUpload": "Téléverser une image",
  "settings.collectionPosters.logoReplace": "Remplacer l’image",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG ou WebP jusqu’à 2 Mo, mis à l’échelle au-dessus du libellé. Un fond transparent donne le meilleur résultat.",
  "settings.collectionPosters.logoMissing":
    "Aucune image téléversée pour l’instant : PNG, JPEG ou WebP jusqu’à 2 Mo. D’ici là, aucun logo n’est dessiné.",
  "settings.collectionPosters.logoTooLarge": "Cette image dépasse 2 Mo.",
  "settings.collectionPosters.logoUploaded":
    "Image téléversée ; enregistrez l’affiche pour l’utiliser.",
  "settings.collectionPosters.logoUploadFailed":
    "Impossible de téléverser l’image.",
  "settings.collectionPosters.noLogo":
    "Scryer n’a pas de logo pour ce fournisseur.",
  "settings.collectionPosters.resetColour": "Couleur du fournisseur",
  "settings.collectionPosters.save": "Enregistrer l’affiche",
  "settings.collectionPosters.saved":
    "Affiche enregistrée ; elle arrivera dans Plex à la prochaine synchronisation des collections.",
  "settings.collectionPosters.saveFailed":
    "Impossible d’enregistrer l’affiche.",
  "settings.collectionPosters.previewAlt": "Aperçu de l’affiche pour {{name}}",
  "filterBuilder.matchAria": "Combinaison des conditions de note",
  "filterBuilder.matchAll": "Toutes",
  "filterBuilder.matchAny": "Au moins une",
  "filterBuilder.exclude": "Exclure",
  "filterBuilder.not": "Sauf",
  "filterBuilder.search": "Rechercher...",
  "filterBuilder.any": "Indifférent",
  "filterBuilder.excludeAria": "Exclure : {{label}}",
  "filterBuilder.nothingExcluded": "Rien d’exclu",
  "filterBuilder.chipInclude": "Cliquer pour inclure",
  "filterBuilder.chipIncluded": "Inclus ; cliquer pour exclure",
  "filterBuilder.chipExcluded": "Exclu ; cliquer pour effacer",
  "filterBuilder.legendInclude": "Inclure",
  "filterBuilder.legendExclude": "Exclure",
  "filterBuilder.legendCycle": "Cliquer à nouveau pour changer",
  "filterBuilder.removeCondition": "Supprimer la condition",
  "filterBuilder.atLeast": "au moins",
  "filterBuilder.atMost": "au plus",
  "filterBuilder.exactly": "exactement",
  "filterBuilder.between": "entre",
  "filterBuilder.inNext": "dans les prochains",
  "filterBuilder.inLast": "dans les derniers",
  "filterBuilder.notInNext": "pas dans les prochains",
  "filterBuilder.notInLast": "pas dans les derniers",
  "filterBuilder.before": "avant",
  "filterBuilder.after": "après",
  "filterBuilder.contains": "contient",
  "filterBuilder.doesNotContain": "ne contient pas",
  "filterBuilder.startsWith": "commence par",
  "filterBuilder.doesNotStartWith": "ne commence pas par",
  "filterBuilder.endsWith": "se termine par",
  "filterBuilder.doesNotEndWith": "ne se termine pas par",
  "filterBuilder.is": "est",
  "filterBuilder.isNot": "n’est pas",
  "filterBuilder.operatorAria": "Comparaison",
  "filterBuilder.fieldAria": "Champ",
  "filterBuilder.value": "Valeur",
  "filterBuilder.maximum": "Borne supérieure",
  "filterBuilder.to": "à",
  "filterBuilder.and": "et",
  "filterBuilder.days": "jours",
  "filterBuilder.dayCount": "Nombre de jours",
  "filterBuilder.date": "Date",
  "filterBuilder.endDate": "Date de fin",
  "filterBuilder.minimumVotes": "Ajouter un minimum de votes",
  "filterBuilder.minimumVotesAria": "Votes minimum",
  "filterBuilder.votesSuffix": "votes ou plus",
  "filterBuilder.removeMinimumVotes": "Retirer le minimum de votes",
  "filterBuilder.unitMinutes": "min",
  "filterBuilder.yes": "Oui",
  "filterBuilder.no": "Non",
  "title.catalogFilters.sectionRatings": "Notes",
  "title.catalogFilters.ratingSource": "Source de la note",
  "title.catalogFilters.addRating": "Ajouter une note",
  "title.catalogFilters.hideUnrated": "Masquer les titres sans ces notes",
  "title.catalogFilters.legacyMinimumRating": "Note minimale {{value}}",
  "title.catalogFilters.sectionAbout": "Informations",
  "title.catalogFilters.originalLanguage": "Langue originale",
  "title.catalogFilters.country": "Pays",
  "title.catalogFilters.studio": "Studio",
  "title.catalogFilters.network": "Chaîne",
  "title.catalogFilters.ageRating": "Classification",
  "title.catalogFilters.sectionDates": "Dates",
  "title.catalogFilters.addDate": "Ajouter une date",
  "title.catalogFilters.dateRelease": "Sortie",
  "title.catalogFilters.dateDigitalRelease": "Sortie numérique",
  "title.catalogFilters.dateFirstAired": "Première diffusion",
  "title.catalogFilters.dateEpisodeAired": "Épisode diffusé",
  "title.catalogFilters.dateAdded": "Ajouté",
  "title.catalogFilters.sectionFiles": "Fichiers",
  "title.catalogFilters.resolution": "Résolution",
  "title.catalogFilters.hdrFormat": "Format HDR",
  "title.catalogFilters.audioCodec": "Codec audio",
  "title.catalogFilters.sectionLibrary": "Dans ma bibliothèque",
  "title.catalogFilters.qualityProfile": "Profil de qualité",
  "title.catalogFilters.minimumAvailability": "Disponibilité minimale",
  "title.catalogFilters.seasonsMonitored": "Saisons surveillées",
  "title.catalogFilters.episodesMonitored": "Épisodes surveillés",
  "title.catalogFilters.monitoredAll": "Toutes",
  "title.catalogFilters.monitoredSome": "Certaines",
  "title.catalogFilters.monitoredNone": "Aucune",
  "title.catalogFilters.hasMissingSeason": "Saison manquante",
  "title.catalogFilters.releaseGroup": "Groupe de release",
  "title.catalogFilters.sectionNumbers": "Tailles et nombres",
  "title.catalogFilters.addNumber": "Ajouter une taille ou un nombre",
  "title.catalogFilters.sizeOnDisk": "Taille sur le disque",
  "title.catalogFilters.averageEpisodeSize": "Taille moyenne par épisode",
  "title.catalogFilters.seasonCount": "Nombre de saisons",
  "title.catalogFilters.episodeProgress": "Épisodes sur le disque",
  "title.catalogFilters.runtime": "Durée",
  "title.catalogFilters.sectionText": "Texte",
  "title.catalogFilters.addText": "Ajouter un texte",
  "title.catalogFilters.textTitle": "Titre",
  "title.catalogFilters.textPath": "Chemin",
  "title.catalogFilters.textFileName": "Nom de fichier",
  "savedFilters.mine": "Mes filtres enregistrés",
  "savedFilters.manage": "Gérer",
  "savedFilters.loadFailed": "Impossible de charger les filtres enregistrés.",
  "savedFilters.none": "Aucun filtre enregistré",
  "savedFilters.defaultMarker": "Par défaut",
  "savedFilters.save": "Enregistrer le filtre",
  "savedFilters.saveTitle": "Enregistrer ces filtres",
  "savedFilters.saveHint":
    "Vous seul voyez vos filtres enregistrés, sur tous les appareils où vous vous connectez.",
  "savedFilters.namePlaceholder": "Nom du filtre",
  "savedFilters.openWithThis": "Ouvrir ce catalogue avec ces filtres",
  "savedFilters.keepView": "Conserver l’affichage et le tri actuels",
  "savedFilters.unsaved": "Ces filtres ont des modifications non enregistrées.",
  "savedFilters.update": "Mettre à jour",
  "savedFilters.saveAsNew": "Enregistrer comme nouveau",
  "savedFilters.revert": "Rétablir",
  "savedFilters.saveFailed": "Impossible d’enregistrer le filtre.",
  "savedFilters.title": "Filtres enregistrés",
  "savedFilters.description":
    "Filtres enregistrés depuis n’importe quelle page. Chacun fonctionne sur toutes les pages qui peuvent utiliser ses conditions. Vous seul pouvez les voir.",
  "savedFilters.restoreLast":
    "Si un catalogue n’a pas de filtre par défaut, le rouvrir avec les derniers filtres et tri utilisés",
  "savedFilters.restoreFailed": "Impossible d’enregistrer le paramètre.",
  "savedFilters.conditionCount": "Conditions : {{count}}",
  "savedFilters.noConditions": "Aucune condition",
  "savedFilters.keepsView": "Conserve l’affichage et le tri",
  "savedFilters.rename": "Renommer",
  "savedFilters.renameAria": "Nom du filtre enregistré",
  "savedFilters.confirmDelete": "Supprimer le filtre",
  "savedFilters.defaultFailed": "Impossible de modifier le filtre par défaut.",
  "savedFilters.deleteFailed": "Impossible de supprimer le filtre.",
  "savedFilters.empty":
    "Vous n’avez encore aucun filtre enregistré. Enregistrez-en un depuis le panneau de filtres de n’importe quelle page.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "Ce filtre comporte plus de conditions ou de valeurs qu’un filtre n’en autorise.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "Une valeur du filtre est trop longue.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Choisissez une source de note dans la liste.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Vérifiez les nombres de ce filtre : chacun doit avoir une valeur, aucun ne peut être négatif et une plage doit aller du plus petit au plus grand.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Vérifiez les dates de ce filtre : chacune doit avoir une date ou un nombre de jours valide, et une plage doit aller du plus ancien au plus récent.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Saisissez un nom pour le filtre enregistré.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "Le nom du filtre enregistré est trop long.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "Vous avez déjà un filtre enregistré portant ce nom ici.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "Vous avez atteint le nombre maximal de filtres enregistrés ici. Supprimez-en un pour en enregistrer un autre.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "Ce filtre enregistré n’existe plus.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "Ce filtre est trop volumineux pour être enregistré.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "Impossible d’enregistrer ce filtre, car son contenu n’est pas valide.",
  "filterBuilder.listIncomplete":
    "Cette liste est incomplète : seules les 2 000 premières valeurs sont affichées.",
  "title.catalogFilters.unknownProfile": "Profil inconnu",
  "savedFilters.unreadable":
    "Enregistré par une version plus récente de Scryer ; impossible de l’appliquer ici.",
  "discovery.originalTitle": "Titre original",
  "savedFilters.openDiscoverWithThis": "Ouvrir Découverte avec ces filtres",
  "pageFilters.button": "Filtres",
  "pageFilters.clearAll": "Tout effacer",
  "pageFilters.sectionItem": "Élément",
  "pageFilters.itemType": "Type d'élément",
  "pageFilters.itemMovie": "Film",
  "pageFilters.itemEpisode": "Épisode",
  "pageFilters.itemSpecial": "Spécial",
  "pageFilters.sectionEntry": "Entrée",
  "pageFilters.entryKind": "Type d'entrée",
  "pageFilters.kindSeriesPremiere": "Première de la série",
  "pageFilters.kindSeasonPremiere": "Première de saison",
  "pageFilters.kindSeasonFinale": "Finale de saison",
  "pageFilters.kindSpecial": "Spécial",
  "pageFilters.episodeTitle": "Titre de l'épisode",
  "pageFilters.sectionEvent": "Événement",
  "pageFilters.startedBy": "Déclenché par",
  "pageFilters.actorUser": "Utilisateur",
  "pageFilters.actorAnonymous": "Anonyme",
  "pageFilters.actorSystem": "Système",
  "pageFilters.eventTime": "Date de l'événement",
  "pageFilters.addEventTime": "Ajouter une date d'événement",
  "savedFilters.openPageWithThis": "Ouvrir cette page avec ces filtres",
  "savedFilters.notApplicable":
    "Ce filtre ne couvre que des types de médias que vous ne voyez pas ici.",
  "error.reason.INTERFACE_FILTER_BLANK":
    "Les entrées de filtre ne peuvent pas être vides.",
  "title.catalogFilters.minimumAge": "Âge minimum",
  "title.catalogFilters.certificationLevel": "Niveau de classification",
  "unit.years": "ans",
  "filterBuilder.choose": "Choisir",
  "savedFilters.skippedHere":
    "Conditions qui ne s’appliquent pas ici : {{count}}",
  "savedFilters.savedOn": "Enregistré sur {{page}}",
  "savedFilters.defaultFor": "Par défaut sur :",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "Ce titre n'a pas ce profil de qualité, ou il est désactivé pour ce titre.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "La destination du fichier est déjà gardée pour un autre profil de qualité de ce titre ; ce téléchargement attend donc une importation manuelle.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "Le fichier de la bibliothèque qui serait remplacé est gardé pour un autre profil de qualité de ce titre ; il a donc été laissé en place.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "Cela appartient à un autre profil de qualité de ce titre. Rechargez la page et réessayez.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "Cet élément à rechercher appartient à un autre titre. Rechargez la page et réessayez.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Impossible de supprimer ce profil de qualité, car une bibliothèque l'ajoute à côté de son profil de qualité principal ou un titre garde des fichiers pour lui.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "Cette recherche ne peut pas choisir de profil de qualité. Utilisez plutôt la recherche interactive.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "Le modèle de renommage place {quality_profile}, ou le groupe facultatif qui le contient, juste après un point. Placez plutôt une espace ou un tiret devant.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "Cette bibliothèque ajoute des profils de qualité, son modèle de renommage doit donc inclure {quality_profile}. Ajoutez le jeton au modèle, puis enregistrez à nouveau.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "Ces fichiers appartiennent à différents profils de qualité du titre, il est donc impossible de choisir un fichier principal parmi eux.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "La fusion apporterait des fichiers d'un profil de qualité que la bibliothèque du titre de destination n'ajoute pas. Ajoutez d'abord ce profil de qualité à la bibliothèque de destination.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Un autre fichier sur le disque porte déjà le nom que ce fichier prendrait avec ce profil de qualité.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "Le fichier a changé pendant son déplacement, rien n'a donc été déplacé. Réessayez.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "Ce titre n'a pas ce profil de qualité, ou il est désactivé pour ce titre.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Le renommage du fichier a échoué. Le fichier est resté tel quel.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "Aucun nom n'a pu être prévu pour le fichier avec ce profil de qualité. Vérifiez le modèle de renommage de la bibliothèque.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "Le fichier appartient déjà à ce profil de qualité.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "Ce profil de qualité range ses fichiers dans un autre dossier racine, et y déplacer des fichiers n'est pas encore pris en charge.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "Ce fichier est partagé avec un film lié d'un autre titre, il ne peut donc pas passer à un autre profil de qualité.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "Cette bibliothèque ajoute déjà ce profil de qualité.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "Ce profil de qualité est introuvable. Rechargez la page et réessayez.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "La bibliothèque est introuvable.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "Le profil de qualité principal ne peut pas être modifié ici.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "Le fichier de remplacement appartient à un autre profil de qualité que le fichier qu'il remplacerait.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "C'est déjà le profil de qualité principal de la bibliothèque. Choisissez-en un autre.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Les fichiers de chaque profil de qualité se trouvent dans le dossier du titre, le modèle de renommage doit donc inclure {quality_profile} pour leur donner leurs propres noms. Ajoutez le jeton au modèle, puis réessayez.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Ranger les fichiers d'un profil de qualité dans un autre dossier racine n'est pas encore disponible.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "Le titre est introuvable.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "La bibliothèque du titre n'ajoute pas ce profil de qualité.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "Le titre utilise un autre profil de qualité à la place de celui-ci.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Trop de titres sont sélectionnés pour être modifiés en une fois. Sélectionnez moins de titres et réessayez.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "Ce profil de qualité n'est pas ajouté à la bibliothèque de ce titre. Rechargez la page et réessayez.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "Ce profil de qualité n'existe plus.",
  "qualityProfiles.addedFallback": "Profil de qualité supplémentaire",
  "qualityProfiles.mainFallback": "Profil de qualité principal",
  "qualityProfiles.wanted": "À rechercher",
  "qualityProfiles.noFileYet": "Aucun fichier pour l'instant.",
  "qualityProfiles.moveAction": "Déplacer vers un autre profil de qualité",
  "qualityProfiles.import.asDownloaded": "Selon le téléchargement",
  "qualityProfiles.import.fileLabel": "Profil de qualité pour {{file}}",
  "qualityProfiles.library.addLabel": "Ajouter un profil de qualité",
  "qualityProfiles.library.empty":
    "Aucun profil de qualité supplémentaire. Les titres ne gardent des fichiers que pour le profil de qualité principal.",
  "qualityProfiles.library.heading": "Profils de qualité supplémentaires",
  "qualityProfiles.library.help":
    "Les titres de cette bibliothèque gardent aussi un fichier pour chaque profil de qualité ajouté ici, à côté du principal dans le dossier du titre. Le modèle de renommage doit inclure {quality_profile}.",
  "qualityProfiles.library.loadFailed":
    "Impossible de charger les profils de qualité supplémentaires.",
  "qualityProfiles.library.profileLabel": "Profil de qualité",
  "qualityProfiles.library.remove": "Retirer {{name}}",
  "qualityProfiles.library.removeDescription":
    "Les titres cessent de rechercher {{name}}. Ses éléments à rechercher et ses versions en attente sont abandonnés, et un téléchargement encore en cours pour lui attend une importation manuelle. Les fichiers déjà gardés pour lui restent sur le disque ; rien n'est supprimé. Si vous l'ajoutez de nouveau plus tard, ces fichiers ne lui sont pas réattribués.",
  "qualityProfiles.library.removeTitle": "Retirer ce profil de qualité ?",
  "qualityProfiles.library.saveFailed":
    "Impossible d'enregistrer les profils de qualité supplémentaires.",
  "qualityProfiles.merge.blockedHeading":
    "Ces fichiers appartiennent à un profil de qualité que la bibliothèque du titre de destination n'ajoute pas :",
  "qualityProfiles.merge.planItemBlocked":
    "Appartient à un profil de qualité que la bibliothèque du titre de destination n'ajoute pas.",
  "qualityProfiles.merge.unnamedFile": "Fichier sans nom",
  "qualityProfiles.move.arrivedAsAdditional":
    "Ce profil de qualité avait déjà un fichier principal, celui-ci est donc gardé comme supplémentaire.",
  "qualityProfiles.move.confirm": "Déplacer",
  "qualityProfiles.move.description":
    "Choisissez le profil de qualité auquel {{file}} appartient. Le fichier est renommé en conséquence.",
  "qualityProfiles.move.destination": "Profil de qualité",
  "qualityProfiles.move.done": "{{file}} appartient désormais à {{name}}.",
  "qualityProfiles.move.failed": "Impossible de déplacer le fichier.",
  "qualityProfiles.move.leftPrimary": "{{name}} n'a plus de fichier principal.",
  "qualityProfiles.move.nothingDeleted":
    "Rien n'est supprimé. Seuls le profil de qualité et le nom de ce fichier changent.",
  "qualityProfiles.move.title": "Déplacer vers un autre profil de qualité",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "Ce titre n'a pas le profil de qualité {{name}}, ou il est désactivé pour ce titre.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "Ce titre n'a pas le profil de qualité {{name}}, ou il est désactivé pour ce titre.",
  "qualityProfiles.search.label": "Profil de qualité à rechercher",
  "qualityProfiles.title.heading": "Profils de qualité",
  "qualityProfiles.title.help":
    "Choisissez pour quels profils de qualité ajoutés ce titre garde des fichiers. Le profil de qualité principal s'applique toujours.",
  "qualityProfiles.title.keepFiles": "Garder des fichiers pour {{name}}",
  "qualityProfiles.title.offConfirm": "Cesser de garder",
  "qualityProfiles.title.offDescription":
    "Ce titre cesse de rechercher {{name}}. Ses éléments à rechercher et ses versions en attente pour ce profil sont abandonnés, et un téléchargement encore en cours pour lui attend une importation manuelle. Les fichiers déjà gardés pour lui restent sur le disque ; rien n'est supprimé.",
  "qualityProfiles.title.offTitle":
    "Cesser de garder des fichiers pour {{name}} ?",
  "qualityProfiles.title.ownChoice": "Défini pour ce titre",
  "qualityProfiles.title.saveFailed":
    "Impossible d'enregistrer le choix du profil de qualité.",
  "qualityProfiles.title.useLibrary": "Utiliser le réglage de la bibliothèque",
  "rename.blocked.qualityProfileNamesUnavailable":
    "Les noms des profils de qualité de ce titre n'ont pas pu être lus, ses fichiers gardent donc leurs noms actuels.",
  "settings.renameFunctionQualityProfileTitle": "Profil de qualité",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} est le nom du profil de qualité ajouté auquel appartient un fichier, et il est vide pour le principal, si bien que le groupe disparaît des noms des fichiers principaux. Les bibliothèques avec des profils de qualité supplémentaires ont besoin de ce jeton.",
  "settings.renameTokenQualityProfile":
    "Profil de qualité (profils supplémentaires uniquement)",
  "wanted.decision.heldForOtherProfile":
    "Retenu pour un autre profil de qualité",
  "notifications.title": "Notifications",
  "notifications.titleWithCount": "Notifications ({{count}})",
  "notifications.empty": "Rien pour l’instant",
  "notifications.emptyHint":
    "Les messages fermés et les tâches passées en arrière-plan apparaissent ici.",
  "notifications.background": "En arrière-plan",
  "notifications.recent": "Récentes",
  "notifications.clearAll": "Tout effacer",
};

export default fr;

import type { LocaleDictionary } from "../types";

const fr: LocaleDictionary = {
  "settings.defaultMonitorType": "Surveillance par défaut des nouveaux titres",
  "settings.defaultMonitorTypeHelp": "Sélection initiale lors de l'ajout ou de la demande d'un titre. Les titres existants et les abonnements aux listes ne changent pas.",
  "settings.libraryDefaultTitleTags": "Étiquettes des nouveaux titres",
  "settings.libraryDefaultTitleTagsHelp": "Ajoutées à chaque titre ajouté à cette bibliothèque, manuellement, depuis une liste ou par l'approbation d'une demande. Les titres trouvés par une analyse de la bibliothèque et ceux déjà présents ne changent pas.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "Cette version de Prowlarr n’est pas prise en charge. Mettez Prowlarr à jour vers la 2.0 ou une version ultérieure.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND": "La configuration du proxy est introuvable.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE": "Un proxy est attribué au client de téléchargement, mais le dépôt des proxys n'est pas branché.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND": "La tâche de recherche de récupération est introuvable.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID": "L'URL de téléchargement de la release n'est pas valide.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED": "Indicateur de release non pris en charge.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID": "Le nom et la source de la release sont requis et doivent être de taille limitée.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED": "Un client sélectionné nécessite un protocole de release.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE": "La taille de la release ne doit pas être négative.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT": "L'URL ou la liste d'indicateurs de la release dépasse la limite de saisie.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID": "L'URL de la release doit utiliser HTTP, HTTPS ou un magnet valide.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED": "Le mot de passe de remplacement est requis.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID": "Les octets NZB résolus ne sont pas valides.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND": "Le client de téléchargement choisi par le routage est introuvable.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED": "SABnzbd nécessite une clé d'API ou un nom d'utilisateur et un mot de passe.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "Cet élément recherché est introuvable. Actualisez la page.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED": "L'auteur de la recherche est désactivé.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS": "L'auteur de la recherche n'existe plus.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE": "L'auteur de la recherche est indisponible.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID": "Type de recherche enregistrée non valide.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "Le type de recherche est requis.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED": "Type de recherche non pris en charge.",
  "error.reason.ACQUISITION_SEARCH_RUNNING": "Une recherche d'acquisition est déjà en cours.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED": "Version de recherche enregistrée non prise en charge.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID": "La saison et l'épisode doivent comporter des valeurs numériques.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED": "La saison et l'épisode sont requis.",
  "error.reason.ACQUISITION_SEASON_INVALID": "La saison doit être un nombre entier.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS": "Le sujet de recherche du pack de saison n'a ni titre recherchable ni identifiants externes.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Valeur de saison non valide.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT": "Un profil de partage portant ce nom existe déjà.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND": "Le profil de partage est introuvable.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT": "La bibliothèque sélectionnée est indisponible ou incompatible avec ce point de terminaison.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE": "La saison sélectionnée ne correspond plus à ce titre. Actualisez le titre et réessayez.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE": "Le sujet de recherche du film de série n'a pas de titre recherchable.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE": "La charge utile dépasse la limite de taille de préparation.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE": "Ce titre est en cours de déplacement. La recherche sera disponible une fois le déplacement terminé.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Le titre est introuvable.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND": "Le titre sélectionné est introuvable.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS": "Le titre n'a ni nom ni identifiants externes.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID": "La configuration du proxy de transport attribué n'est pas valide.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND": "L'élément recherché est introuvable.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID": "Type d'élément recherché enregistré non valide.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID": "Identité de tâche Weaver non valide.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Identifiant de tâche Weaver non valide.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS": "Les clés d'API sont réservées aux utilisateurs qui gèrent les paramètres système.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID": "Les déclarations de clés d'API de développement doivent avoir des identifiants de recherche uniques.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID": "Déclaration de clé d'API de développement non valide.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY": "L'identifiant de recherche de la clé d'API de développement entre en conflit avec une clé gérée par un utilisateur.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET": "L'identifiant de recherche de la clé d'API de développement a un secret différent.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST": "Le propriétaire de la clé d'API de développement n'existe pas.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS": "Les clés d'API issues de l'environnement sont gérées par SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED": "La clé d'API a expiré ou a été révoquée.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER": "Le libellé de la clé d'API ne doit pas contenir de caractères de contrôle.",
  "error.reason.API_KEY_LABEL_REQUIRED": "Le libellé de la clé d'API est requis.",
  "error.reason.API_KEY_LABEL_TOO_LONG": "Le libellé de la clé d'API ne doit pas dépasser 120 caractères.",
  "error.reason.API_KEY_OWNER_DISABLED": "Le propriétaire de la clé d'API est désactivé.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS": "Le propriétaire de la clé d'API n'existe plus.",
  "error.reason.API_KEY_VALUE_INVALID": "Clé d'API non valide.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE": "L'avis de mise à jour de l'application n'est pas disponible.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS": "Refus d'écraser une sauvegarde existante de l'application.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE": "ExpectedTag ne correspond pas à l'avis de mise à jour actuel de l'application.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED": "ExpectedTag ne doit pas être vide.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE": "ExpectedVersion ne correspond pas à l'avis de mise à jour actuel de l'application.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID": "ExpectedVersion doit être strictement plus récente que la version en cours d'exécution.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED": "ExpectedVersion ne doit pas être vide.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE": "L'installation n'est pas éligible à la mise à niveau de l'application.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID": "Empreinte de l'installateur non valide.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE": "L'espace libre est insuffisant pour la mise à niveau de l'application.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING": "Une tâche de mise à niveau de l'application est déjà en cours.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED": "Le journal de mise à niveau de l'application enregistre une phase non prise en charge.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED": "Le journal de mise à niveau de l'application utilise un schéma non pris en charge.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE": "Aucun avis de mise à jour de l'application n'est disponible.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY": "L'exécutable en cours n'a pas de répertoire parent.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND": "L'exécution de la mise à niveau de l'application est introuvable.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG": "Le tag du manifeste de mise à niveau ne correspond pas à expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION": "La version du manifeste de mise à niveau ne correspond pas à expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED": "Vous n'avez pas l'autorisation d'effectuer cette action.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED": "Vous n'avez pas accès à cette bibliothèque.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA": "La mise en file de fichiers supplémentaires ne peut pas remplacer un média existant.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET": "La mise en file de fichiers supplémentaires ne prend pas encore en charge les portées de collection.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE": "La mise en file de fichiers supplémentaires nécessite une portée titre ou épisode.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES": "La mise en file de fichiers supplémentaires ne prend en charge que les portées titre et épisode unique.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES": "La mise en file de fichiers supplémentaires par titre ne prend en charge que les films.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED": "La recherche de la meilleure release n'est pas prise en charge pour les portées de collection.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND": "L'entrée de la liste de blocage est introuvable.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED": "Le changement de type d'un titre n'est pas pris en charge, car les titres ne peuvent pas passer d'une bibliothèque à une autre.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED": "Au moins un champ de collection doit être fourni.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED": "L'index de la collection est requis.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "La collection est introuvable.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED": "Le type de collection est requis.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Type de collection inconnu.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG": "Un profil de qualité configuré est absent du catalogue.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK": "La confirmation de l'aperçu de suppression est requise avant de supprimer des fichiers sur le disque.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE": "Un téléchargement est déjà en file pour ce titre.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED": "Le client de téléchargement sélectionné est désactivé.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST": "Le client de téléchargement sélectionné n'existe pas.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE": "Le client de téléchargement sélectionné n'est pas éligible.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED": "Au moins un champ d'épisode doit être fourni.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER": "Il manque le numéro d'épisode de l'épisode.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER": "Il manque le numéro de saison de l'épisode.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "L'épisode est introuvable.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON": "Les recherches d'épisodes nécessitent une saison.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Le type d'épisode est requis.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Type d'épisode inconnu.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE": "Le téléchargement existant ne peut plus être remplacé en toute sécurité.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE": "Cet identifiant externe est déjà attribué à un autre titre.",
  "error.reason.CATALOG_INDEXER_UNKNOWN": "L'un des indexeurs sélectionnés est inconnu.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND": "La recherche interactive de releases est introuvable.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "La bibliothèque est introuvable.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE": "Une étiquette figure à la fois dans les ajouts et les retraits ; choisissez l'un des deux.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD": "Cette release est un lien magnet et n'a aucun fichier à télécharger.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING": "Une suppression est déjà en cours pour ce fichier multimédia.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "Le fichier multimédia est introuvable.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID": "La langue des métadonnées doit être l'une des suivantes : eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces ou rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "La disponibilité minimum doit être announced, in_cinemas ou released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES": "La disponibilité minimale n'est valable que pour les films.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE": "Au plus 50 releases peuvent être téléchargées à la fois.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "L'entité du film est introuvable.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG n'a renvoyé aucune métadonnée pour ce film.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE": "Les recherches de films ne peuvent pas inclure de saison ni d'épisode.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH": "Le film n'a pas de chemin de dossier canonique.",
  "error.reason.CATALOG_NOT_DEFINED_TAG": "Cette étiquette n'est pas définie ; un administrateur doit l'ajouter dans les Paramètres avant qu'elle puisse être appliquée.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED": "Aucun profil de qualité n'est configuré ; choisissez un profil global, de catégorie, de bibliothèque ou de titre.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE": "Cette release n'a aucune source de téléchargement utilisable.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG": "Un renommage en attente fait référence à une étiquette de titre qui n'existe plus.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES": "Le fichier de film principal ne peut être défini que pour les films, les fichiers de films de série ou les fichiers d'épisodes.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY": "Fournissez exactement un identifiant de titre ou une requête, pas les deux.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED": "Sélectionnez au moins une release à télécharger.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "Cette release ne figure plus dans les résultats de recherche. Relancez la recherche.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "La release n'a pas de protocole.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE": "La release n'a aucune source de téléchargement utilisable.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE": "La taille de la release ne correspond pas au candidat signé.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY": "RootFolderId doit désigner une racine de la bibliothèque du titre.",
  "error.reason.CATALOG_ROOT_REQUIRED": "La bibliothèque du titre doit avoir au moins un dossier racine.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "La requête de recherche est requise.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER": "Le fichier sélectionné se trouve hors du dossier de film canonique du titre.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT": "Les fichiers de release sélectionnés dépassent la limite de 64 Mio du lot de téléchargement.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE": "Le film de série n'appartient pas au titre.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND": "Le lien du film de série est introuvable.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND": "Le film de série est introuvable.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED": "Au moins un film de série doit être fourni.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE": "Les recherches de films de série ne peuvent pas inclure de saison ni d'épisode.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "L'ID SMG doit être un nombre positif.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND": "SMG n'a aucune série pour ce titre.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID": "JSON d'instantané non valide.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS": "Le titre de l'instantané est manquant ou ambigu.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS": "Le titre de l'instantané n'existe plus.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED": "Au moins une étiquette à ajouter ou à retirer doit être fournie.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA": "Les titres de ce type n'ont pas de métadonnées de série.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS": "Un titre peut porter au plus 50 étiquettes ; cette modification lui en laisserait davantage.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED": "Type de titre non pris en charge.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED": "Au moins un champ de titre doit être fourni.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED": "Une identité de titre est requise.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Le nom du titre est requis.",
  "error.reason.CATALOG_TITLE_REQUIRED": "Au moins un titre doit être fourni.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING": "Une étiquette de titre a changé pendant que son renommage était en attente.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES": "Trop de recherches interactives simultanées.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "L'ID TVDB doit être un nombre.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED": "Une transition de candidat doit indiquer les états qu'elle attend.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED": "La fin d'une étape d'action de cycle de vie doit porter un résultat de tentative.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE": "La règle de cycle de vie a déjà un candidat actif pour ce titre.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE": "La progression de séquence de cycle de vie accepte au plus 100 candidats par page.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID": "Le lancement d'une tâche générique de cycle de vie doit commencer à l'état de lancement.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED": "Le marqueur d'échec de la séquence de cycle de vie ne comporte pas l'identifiant de l'étape en échec.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED": "Les reçus de tâche de cycle de vie acceptés nécessitent un véritable identifiant d'exécution de tâche.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL": "L'appartenance à la séquence de cycle de vie est terminale jusqu'à une non-correspondance confirmée.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED": "Une transition de reçu de tâche de cycle de vie doit indiquer les états attendus.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE": "La projection des reçus de séquence de cycle de vie accepte au plus 700 étapes.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED": "Une étape d'action de cycle de vie réessayée doit faire avancer sa tentative.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY": "Cette règle de cycle de vie a des candidats actifs ou un historique d'actions ; désactivez-la plutôt.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH": "L'étape d'action de cycle de vie ne correspond pas à l'identité de séquence enregistrée.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID": "La prise en charge d'une étape d'action de cycle de vie doit démarrer une tentative en cours non négative.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH": "Le marqueur d'échec de la séquence de cycle de vie ne conserve pas son préfixe d'étapes.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID": "La prise en charge d'une étape d'action de cycle de vie a une identité de cible non valide.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE": "Le marqueur de réussite de la séquence de cycle de vie ne comporte pas de preuves complètes des étapes.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH": "Le marqueur terminal de cycle de vie ne correspond pas aux preuves d'étapes enregistrées.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH": "Le marqueur terminal de la séquence de cycle de vie et l'état terminal du candidat divergent.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID": "Le marqueur terminal de la séquence de cycle de vie a des identifiants d'étapes attendus non valides.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED": "Le plugin n'est plus installé.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED": "Les paramètres de plugin nécessitent un plugin installé.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED": "Une portée est requise pour remplacer les profils de qualité.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED": "Une portée est requise pour lister les profils de qualité.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE": "Les ensembles de règles copiés doivent être des règles utilisateur ordinaires.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH": "L'ensemble de règles n'appartient pas au pack demandé.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "La portée et la clé du paramètre sont requises pour supprimer une surcharge de paramètre.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "Cette clé de paramètre existe dans plusieurs catégories.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "La portée et la clé du paramètre sont requises pour lire un paramètre.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "La portée et la clé du paramètre sont requises pour modifier un paramètre.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY": "La valeur du paramètre ne peut pas être vide.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND": "La configuration du fournisseur de sous-titres est introuvable.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY": "Au moins un champ de configuration du fournisseur de sous-titres doit être fourni.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "Clé de paramètre inconnue.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID": "La charge utile du blob de sauvegarde n'est pas du base64 valide.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING": "Il manque les octets base64 dans la charge utile du blob de sauvegarde.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED": "La ligne de sauvegarde contient une valeur bytea PostgreSQL non prise en charge.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID": "La base de données restaurée a échoué à la validation des clés étrangères.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE": "La ligne de sauvegarde contient un entier hors de la plage i64 de SQLite.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED": "La ligne de sauvegarde contient une valeur numérique non prise en charge.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING": "Il manque une colonne obligatoire dans la ligne de sauvegarde.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL": "La ligne de sauvegarde contient null dans une colonne obligatoire.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED": "Impossible d'importer la ligne de sauvegarde pour.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Ligne de sauvegarde non valide pour.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT": "La ligne de sauvegarde doit être un objet.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE": "Impossible de lire la ligne de sauvegarde.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING": "Charge utile de table de sauvegarde manquante pour.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH": "L'ensemble des tables de la sauvegarde ne correspond pas au catalogue de restauration actuel.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK": "La ligne de sauvegarde contient un horodatage obligatoire vide.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED": "La vérification des migrations de la base de données a échoué ; migrations en attente.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED": "La restauration d'un répertoire de sauvegarde préparé n'est prise en charge que pour PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY": "SCRYER_DB_PASSWORD_FILE ne contenait pas de mot de passe.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE": "Impossible de lire SCRYER_DB_PASSWORD_FILE.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED": "L'URL du stockage PostgreSQL doit inclure un nom de base de données.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED": "L'URL du stockage PostgreSQL doit inclure un hôte.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID": "Impossible de définir le mot de passe PostgreSQL dans l'URL du stockage.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED": "Le stockage PostgreSQL nécessite SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE ou un mot de passe dans l'URL.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED": "L'URL du stockage PostgreSQL doit inclure un sslmode explicite.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED": "Le mode SSL PostgreSQL n'est pas pris en charge.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID": "Impossible de définir le nom d'utilisateur PostgreSQL dans l'URL du stockage.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED": "Le stockage PostgreSQL nécessite SCRYER_DB_USER ou un nom d'utilisateur dans l'URL.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID": "Impossible d'encoder la charge utile de l'événement de domaine restauré.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED": "Impossible de compacter l'explication de release restaurée.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID": "Impossible d'encoder l'explication de release restaurée.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL": "Une explication de release restaurée présente est encodée comme null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID": "La valeur restaurée contient du JSON non valide.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL": "Une valeur restaurée obligatoire est null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH": "Le nombre de lignes de la table restaurée ne correspond pas à la sauvegarde.",
  "error.reason.DATASTORE_URL_INVALID": "SCRYER_DB_URL non valide.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED": "L'URL du stockage doit utiliser SQLite ou PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED": "Un type de changement de contexte de découverte n'est pas pris en charge.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND": "La mise en avant de l'accueil de la découverte est introuvable.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT": "Le rechargement incrémental de la découverte aboutit à plus de 250 sujets modifiés, au-delà de la limite de SMG.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON": "Un changement de découverte en attente a un JSON de sujet précédent non valide.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON": "Un changement de découverte en attente a un JSON de sujet brut non valide.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON": "Il manque le JSON de sujet brut d'un changement de découverte en attente.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY": "Il manque la clé de sujet d'un changement de découverte en attente.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY": "Il manque la clé de sujet précédente d'une nouvelle correspondance de découverte en attente.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY": "Il manque la clé de sujet d'un retrait de découverte en attente.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID": "JSON de configuration du client de téléchargement non valide.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID": "JSON de configuration du client de téléchargement non valide.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "Les correspondances de chemins distants enregistrées ne sont pas valides.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT": "Une ligne de correspondance de chemin distant répète un chemin distant déjà associé.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID": "Chaque ligne de correspondance de chemin distant doit utiliser le format REMOTE => LOCAL.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID": "Le chemin local d'une correspondance de chemin distant doit être absolu.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE": "Le chemin distant d'une correspondance de chemin distant ne peut pas se terminer par une espace.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE": "Le chemin distant d'une correspondance de chemin distant ne peut pas commencer par une espace.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH": "Il manque le chemin local d'une ligne de correspondance de chemin distant.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH": "Il manque le chemin distant d'une ligne de correspondance de chemin distant.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "Aucune installation de ce plugin n'est en cours.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "L'épisode est introuvable.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED": "Vous n'avez pas accès à cette bibliothèque.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH": "Le compte externe est déjà lié à une autre identité du fournisseur.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE": "Ce compte est déjà lié à un autre utilisateur.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED": "La version d'API de l'application externe n'est pas prise en charge.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION": "Impossible de déterminer la version de l'application externe.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION": "L'application externe n'a pas indiqué de version d'API.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST": "L'URL source a un hôte non valide.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE": "La session d'importation n'existe plus. Connectez-vous de nouveau.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH": "L'URL source appartient à une autre application.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "Le défi WebAuthn est introuvable.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "L'identifiant WebAuthn est introuvable.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "Les résultats de la vérification d'import Sonarr ou Radarr ne sont plus disponibles. Relancez la vérification.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Une correspondance d'import manuel peut cibler un épisode ou un film lié, pas les deux.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "Une correspondance d'import manuel doit cibler un épisode ou un film lié.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "Les informations de nettoyage NZBGet de ce téléchargement ne sont plus disponibles.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "Les résultats de la vérification d'import Prowlarr ne sont plus disponibles. Relancez la vérification.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "Les paramètres de l'indexeur doivent être un objet JSON.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "Le plugin d'indexeur déclare plus d'un champ d'URL de connexion.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Chaque entrée d'indexeur enfant géré nécessite une clé enfant.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "L'URL de base du proxy n'est pas valide. Saisissez une URL complète avec un schéma pris en charge, un hôte et un port.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "Les schémas socks5h:// et socks4a:// résolvent les noms au niveau du proxy. Utilisez socks5:// ou socks4:// pour les résoudre localement.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "Ce type de média n'a pas de bibliothèque par défaut.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Le renommage est désactivé pour ce type de média.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "Les fichiers ont changé après l'aperçu du renommage. Relancez l'aperçu du renommage.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "Le compte de cette liste a changé pendant la requête. Actualisez la page et réessayez.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "Aucun des dossiers parents de la destination de récupération n'existe.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "Aucun fichier de destination ne correspond au hachage du contenu complet de la source manquante.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "Le plan de récupération n'a pas de destination.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "La racine de bibliothèque de cette récupération n'est plus configurée.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "La source et la destination sont toutes deux introuvables.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "Ce dossier racine n'est pas une racine configurée de la bibliothèque.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG n'a renvoyé aucune métadonnée pour ce film.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "L'image du titre dépasse la taille maximale autorisée.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "Aucun plugin de notification installé ne prend en charge ce type de canal.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "Le client OAuth est introuvable.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "Le paramètre code_challenge doit être une valeur S256 base64url valide.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "Le paramètre code_challenge_method doit être S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "Le paramètre code_verifier doit comporter de 43 à 128 caractères non réservés selon la RFC 7636.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "Le paramètre redirect_uri ne doit pas contenir de fragment.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "Cette redirect_uri n'est pas autorisée pour ce client OAuth.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "La valeur catalog_version d'une redirection de catalogue de plugins doit être supérieure à zéro.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "Les paramètres du client de téléchargement ne sont pas valides.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "Ce plugin n'est pas disponible dans le catalogue de plugins.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "Ce plugin n'est plus installé.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "Le plugin officiel NZBgeek n'est pas disponible pour la migration depuis l'indexeur intégré.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "Ce plugin n'est pas installé.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "Les paramètres du fournisseur de sous-titres doivent être un objet JSON.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "La désactivation de la règle d'origine nécessite une règle à copier.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "Ce fichier multimédia est introuvable pour ce titre.",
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
  "pendingImports.conflict.returnToConflicts": "Retour aux conflits de dossiers",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED": "Ce renommage de dossier laisserait un fichier de film supplémentaire hors du dossier du titre. Conservez le nom du dossier ou déplacez le titre avec ses fichiers supplémentaires avant de renommer.",
  "pendingImports.conflict.taskMissing": "Cette tâche de résolution n'est plus disponible. Consultez l'Activité pour ses opérations d'emplacement ou fermez ce panneau de progression.",
  "pendingImports.conflict.hideProgress": "Masquer la progression",
  "pendingImports.conflict.showFiles": "Afficher les fichiers",
  "pendingImports.conflict.sampledFiles": "Seul un échantillon des chemins est affiché ; les totaux incluent tous les fichiers.",
  "pendingImports.conflict.ownershipHelp": "Ce titre possède déjà {{folder}}. Prévisualisez « Tout adopter » ou « En garder un » pour régler ses dossiers, ou utilisez « Corriger la correspondance » si ce dossier appartient à un autre titre.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID": "Sélectionnez les conflits de dossiers en attente à résoudre.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND": "Un conflit sélectionné n'existe plus. Actualisez la page.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED": "Ce conflit ne peut pas être résolu avec ce processus.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING": "Un fichier ou dossier en conflit n'existe plus. Rétablissez l'accès ou analysez de nouveau la bibliothèque.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY": "Le chemin d'un dossier en conflit désigne un fichier au lieu d'un répertoire.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED": "Scryer n'a pas l'autorisation de lire un fichier ou dossier en conflit.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED": "Un fichier ou dossier en conflit n'a pas pu être lu. Vérifiez l'accès au stockage et actualisez l'aperçu.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED": "L'aperçu du conflit n'a pas pu être préparé. Actualisez l'aperçu et consultez les journaux du serveur si l'échec persiste.",
  "pendingImports.conflict.actionableCount": "{{failed}} ne peuvent pas être résolus et seront ignorés.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE": "Un dossier se trouve hors des racines autorisées ou n'est pas accessible en toute sécurité.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED": "La propriété d'un dossier a changé. Actualisez l'aperçu.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING": "Le média nécessaire pour résoudre ce conflit est manquant.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED": "Des fichiers ou la propriété d'un dossier ont changé. Actualisez l'aperçu avant d'appliquer.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED": "Confirmez les suppressions définitives listées avant de continuer.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED": "Un fichier a changé depuis l'aperçu. Actualisez l'aperçu.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE": "La destination de la corbeille est indisponible. Rétablissez l'accès et réessayez.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS": "Un dossier en conflit contient un film qui désigne un autre titre. Placez chaque film dans son propre dossier, puis actualisez l'aperçu.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA": "Ce titre est divisé en parties ; garder un seul fichier supprimerait les autres. Utilisez plutôt « Tout adopter ».",
  "pendingImports.conflict.select": "Sélectionner le conflit",
  "pendingImports.conflict.adoptAll": "Tout adopter",
  "pendingImports.conflict.keepOne": "En garder un",
  "pendingImports.conflict.title": "Résoudre les conflits de dossiers",
  "pendingImports.conflict.policy": "Politique des médias",
  "pendingImports.conflict.leftovers": "Fichiers restants",
  "pendingImports.conflict.preserveAll": "Conserver tous les fichiers",
  "pendingImports.conflict.mediaOnly": "Conserver uniquement les fichiers multimédias",
  "pendingImports.conflict.preview": "Actualiser l'aperçu",
  "pendingImports.conflict.sampled": "Ceci est un échantillon. Les totaux incluent toute la sélection.",
  "pendingImports.conflict.titleColumn": "Titre",
  "pendingImports.conflict.primary": "Fichier principal",
  "pendingImports.conflict.moveBytes": "À déplacer",
  "pendingImports.conflict.recycleBytes": "À mettre à la corbeille",
  "pendingImports.conflict.leftoverFiles": "Fichiers restants",
  "pendingImports.conflict.renamedFiles": "{{count}} renommés",
  "pendingImports.conflict.filesBytes": "{{count}} fichiers · {{bytes}}",
  "pendingImports.conflict.apply": "Appliquer la résolution",
  "pendingImports.conflict.permanentTitle": "Supprimer définitivement les fichiers ?",
  "pendingImports.conflict.permanentDescription": "Aucune corbeille n'est configurée. Les {{count}} fichiers prévisualisés ({{bytes}}) seront supprimés définitivement. Cette action est irréversible.",
  "pendingImports.conflict.permanentConfirm": "Supprimer définitivement",
  "pendingImports.conflict.previewFailed": "Impossible de prévisualiser ces conflits. Réessayez.",
  "pendingImports.conflict.applyFailed": "Impossible de démarrer la résolution des conflits. Actualisez l'aperçu et réessayez.",
  "pendingImports.conflict.progress": "{{settled}} conflits réglés sur {{total}} ; {{failed}} en échec.",
  "pendingImports.conflict.completed": "Résolution terminée : {{settled}} réglés sur {{total}} ; {{failed}} en échec.",
  "pendingImports.conflict.progressUnavailable": "La progression est temporairement indisponible. La tâche en arrière-plan peut continuer ; consultez l'Activité.",
  "pendingImports.conflict.operation": "Voir l'opération {{id}}",
  "pendingImports.conflict.selectPage": "Sélectionner les conflits de cette page",
  "pendingImports.conflict.selected": "{{count}} sélectionnés",
  "pendingImports.conflict.selectedConflicts": "{{count}} sont des conflits de dossiers",
  "pendingImports.conflict.resolveSelected": "Résoudre la sélection",
  "move.operationType.FOLDER_CONSOLIDATION": "Regroupement de dossiers",
  "move.operationType.FOLDER_KEEP_ONE": "Garder un dossier",
  "settings.copyVerificationTitle": "Vérification de copie",
  "settings.copyVerificationScope": "S'applique aux importations depuis le client de téléchargement et aux déplacements de bibliothèque et de racine. Rapide est la valeur par défaut. Choisissez Complète lorsque vous quittez un disque que vous prévoyez d'effacer.",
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
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE": "Ce fichier est marqué comme défectueux pour le titre ; il n'a donc pas été importé.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED": "Les fichiers défectueux du titre n'ont pas pu être vérifiés ; l'importation attend donc un examen.",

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
  "initialAuth.networkOther": "D'autres ordinateurs peuvent communiquer avec Scryer",
  "initialAuth.networkOtherBody": "D'autres appareils de votre réseau peuvent accéder à Scryer. Prend effet après un redémarrage.",
  "initialAuth.networkContainer": "L'accès réseau dépend des ports publiés par votre conteneur.",
  "initialAuth.networkEnvironment": "Cette installation fixe l'adresse de Scryer avec SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning": "Sans authentification, toute personne de votre réseau pouvant accéder à Scryer obtient un accès administrateur complet, et l'accès non authentifié depuis d'autres ordinateurs est obsolète. Si d'autres ordinateurs doivent utiliser Scryer, choisissez plutôt « Exiger un mot de passe administrateur ».",
  "initialAuth.restartTitle": "Redémarrer Scryer",
  "initialAuth.restartBody": "La configuration est enregistrée. D'autres ordinateurs pourront accéder à Scryer après son redémarrage.",
  "initialAuth.restartNow": "Redémarrer maintenant",
  "initialAuth.restartLater": "Redémarrer plus tard",
  "initialAuth.restarting": "Redémarrage de Scryer…",
  "initialAuth.restartUnreachable": "Scryer ne répond plus depuis 45 secondes. Vérifiez la sortie du serveur, puis rechargez cette page.",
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
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED": "Le compte externe n'a pas pu être lié.",
  "error.reason.CATALOG_TAG_INVALID": "L'étiquette du titre n'est pas valide.",
  "error.reason.NETWORK_BIND_HOST_INVALID": "Saisissez une adresse IP, comme 127.0.0.1 ou 192.168.1.20, sans port.",
  "error.reason.NETWORK_BIND_ENV_PINNED": "SCRYER_BIND définit l'adresse de Scryer sur cette installation ; elle ne peut donc pas être modifiée ici.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET": "Choisissez une adresse ou la valeur par défaut, pas les deux.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED": "Scryer utilise déjà ce paramètre réseau ; aucun redémarrage n'est donc nécessaire.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE": "Scryer ne peut pas se redémarrer lui-même ici. Redémarrez-le de la même manière que vous l'avez démarré.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID": "Le catalogue des profils de délai n'est pas valide.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID": "La politique des proxys de confiance n'est pas valide.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID": "Le profil de partage n'est pas valide.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE": "Le descripteur du plugin est incompatible avec ce SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID": "Le descripteur du plugin demande des autorisations d'hôte non valides.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED": "Les clés d'API ne sont pas prises en charge pour les connexions WebSocket.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED": "Une preuve du client web Scryer est requise pour l'accès WebSocket non authentifié.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID": "Un nom d'hôte autorisé n'est pas valide. Saisissez jusqu'à 64 noms d'hôte sans schéma, port ni chemin.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT": "Cette liste omet le nom d'hôte utilisé par cette page ; l'enregistrer bloquerait donc l'accès à cette page. Ajoutez d'abord ce nom.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY": "Ajoutez un proxy de confiance avant de ne faire confiance aux adresses transférées que depuis des proxys de confiance.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED": "Scryer a été atteint via un nom d'hôte qui ne figure pas dans sa liste de noms d'hôte autorisés.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN": "L'URL de l'artefact pointe vers une destination privée ou autrement interdite.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE": "L'hôte de l'artefact n'a pas pu être résolu.",
  "error.reason.INDEXER_CATEGORY_MISMATCH": "La catégorie de l'indexeur ne correspond pas au sujet de la release.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING": "Les sous-titres scene sont encore en préparation",
  "importHistory.skipReason.ALREADY_IMPORTED": "Déjà importé",
  "importHistory.skipReason.DUPLICATE_FILE": "Fichier en double",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED": "Bloqué par une règle post-téléchargement",
  "importHistory.skipReason.POLICY_MISMATCH": "Ne correspond pas à la politique d'importation",
  "importHistory.skipReason.UNRESOLVED_IDENTITY": "L'identité du titre n'a pas pu être déterminée",
  "importHistory.skipReason.UNPARSEABLE_EPISODE": "L'épisode n'a pas pu être identifié",
  "importHistory.skipReason.NO_VIDEO_FILES": "Aucun fichier vidéo trouvé",
  "importHistory.skipReason.UNWANTED_EXECUTABLES": "Le téléchargement contient des exécutables indésirables",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS": "Le téléchargement est toujours en cours",
  "importHistory.skipReason.SOURCE_CHANGED": "La source a changé après l'inspection",
  "importHistory.skipReason.SOURCE_UNAVAILABLE": "La source est temporairement indisponible",
  "importHistory.skipReason.DISK_FULL": "Espace disque insuffisant",
  "importHistory.skipReason.PERMISSION_DENIED": "Autorisation refusée",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Mot de passe de l'archive requis",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED": "Extracteur d'archives requis",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT": "L'extraction de l'archive a expiré",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED": "L'extraction de l'archive a échoué à chaque tentative",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT": "Le dossier du titre nécessite votre attention",
  "error.reason.LIST_SOURCE_RATE_LIMITED": "Le fournisseur de la liste a demandé moins de requêtes.",
  "error.reason.LIST_SOURCE_UNAVAILABLE": "Le fournisseur de la liste est injoignable.",
  "error.reason.LIST_SOURCE_FAILED": "Le fournisseur n'a pas renvoyé de liste lisible.",
  "error.fallback.accountSecurityVerificationFailed": "La vérification de sécurité du compte a échoué.",
  "error.fallback.connectedAppCouldNotBeRevoked": "L'application connectée n'a pas pu être révoquée.",
  "error.fallback.connectedAppsCouldNotBeLoaded": "Les applications connectées n'ont pas pu être chargées.",
  "error.fallback.connectionFailed": "Échec de la connexion",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart": "Connexion réussie, mais la découverte Prowlarr n'a pas pu démarrer",
  "error.fallback.connectionTestFailed": "Échec du test de connexion",
  "error.fallback.embyConnectTestFailed": "Échec du test Emby Connect",
  "error.fallback.failedToCompleteSetup": "Impossible de terminer la configuration",
  "error.fallback.failedToCreateLibrary": "Impossible de créer la bibliothèque",
  "error.fallback.failedToFinalizeImport": "Impossible de finaliser l'importation",
  "error.fallback.failedToLoadImportActivity": "Impossible de charger l'activité d'importation.",
  "error.fallback.failedToLoadImportProgress": "Impossible de charger la progression de l'importation",
  "error.fallback.failedToLoadPreview": "Impossible de charger l'aperçu",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus": "Impossible de charger l'état de la découverte Prowlarr",
  "error.fallback.failedToLoadQueue": "Impossible de charger la file d'attente.",
  "error.fallback.failedToLoadWarmupProgress": "Impossible de charger la progression du préchauffage",
  "error.fallback.failedToRestartProwlarrDiscovery": "Impossible de relancer la découverte Prowlarr",
  "error.fallback.failedToSave": "Échec de l'enregistrement",
  "error.fallback.failedToUpdateFacetVisibility": "Impossible de mettre à jour les types de médias affichés.",
  "error.fallback.failedToUpdateSponsorPreference": "Impossible de mettre à jour la préférence Sponsor.",
  "error.fallback.importFailed": "Échec de l'importation",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain": "Le résultat de la création est incertain. Rechargez les applications OAuth avant de réessayer.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI": "Cette requête OAuth a un client ou une URI de redirection non valide.",
  "error.fallback.unableToAuthorizeThisIntegration": "Impossible d'autoriser cette intégration.",
  "error.fallback.unableToCancelImport": "Impossible d'annuler l'importation.",
  "error.fallback.unableToCreateAPIKey": "Impossible de créer la clé d'API.",
  "error.fallback.unableToDeleteOAuthApplication": "Impossible de supprimer l'application OAuth.",
  "error.fallback.unableToLoadAPIKeys": "Impossible de charger les clés d'API.",
  "error.fallback.unableToLoadOAuthApplications": "Impossible de charger les applications OAuth.",
  "error.fallback.unableToRevokeAPIKey": "Impossible de révoquer la clé d'API.",
  "error.fallback.unableToSaveOAuthApplication": "Impossible d'enregistrer l'application OAuth.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING": "Une autre recherche est en cours. Attendez qu'elle se termine ou annulez-la avant de lancer cette recherche.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED": "La boucle de redirection de l'artefact de téléchargement a été épuisée.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED": "L'artefact de téléchargement a dépassé la limite de redirections.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP": "La redirection de l'artefact de téléchargement a bouclé.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED": "Les redirections d'artefact de téléchargement doivent utiliser des URL HTTP(S) ou magnet.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE": "Le téléchargement d'artefact n'est pas pris en charge : aucun résolveur d'artefact d'indexeur n'est branché.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE": "La recherche automatique nécessite un titre.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM": "La recherche automatique nécessite un titre et ne peut pas sélectionner un élément recherché.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE": "La limite de bande passante doit être supérieure ou égale à zéro.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID": "La soumission canonique d'un téléchargement nécessite un identifiant de téléchargement.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "L'identifiant du client est requis.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED": "Le test de connexion n'est pas pris en charge pour ce type de client de téléchargement.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID": "L'emplacement de redirection de l'artefact de téléchargement n'était pas valide.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION": "La redirection de l'artefact de téléchargement ne comportait pas d'emplacement.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED": "La release n'a aucun artefact de téléchargement à récupérer.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED": "L'URL de téléchargement a été résolue, mais le résultat n'était ni un NZB, ni une URI magnet, ni un fichier torrent.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID": "L'URL de l'artefact de téléchargement n'est pas valide.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID": "Le client de téléchargement n'a pas d'URL de base valide.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID": "JSON de configuration du client de téléchargement non valide.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND": "La configuration du client de téléchargement est introuvable.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd nécessite une clé API ou un nom d'utilisateur et un mot de passe.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED": "Le client de téléchargement est désactivé.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED": "Impossible de calculer l'URL de base à partir de la configuration : l'hôte est requis.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND": "L'élément du client de téléchargement est introuvable.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND": "Le client de téléchargement est introuvable.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND": "Aucun client de téléchargement n'est configuré pour ce type.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED": "Ce type de client de téléchargement n'est pas pris en charge.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE": "Le client de téléchargement est absent ou désactivé.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY": "Au moins un champ de configuration du client de téléchargement doit être fourni.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN": "L'URL ne doit pas contenir d'identifiants intégrés.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED": "L'URL doit inclure un hôte.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "URL non valide.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED": "L'URL doit utiliser http ou https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE": "Le téléchargeur HTTP nécessite un chemin absolu pour le répertoire de téléchargement.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY": "Le répertoire de téléchargement n'est pas un répertoire.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE": "Le répertoire de téléchargement n'est pas accessible en écriture.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED": "Le téléchargeur HTTP a besoin d'un répertoire de téléchargement.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE": "Le répertoire de téléchargement est inaccessible.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE": "Un téléchargement ne peut pas être mis en pause.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE": "Un téléchargement ne peut pas être repris.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH": "L'URL de téléchargement passée par le proxy ne correspond pas à l'origine de l'indexeur attribué.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED": "Le proxy attribué au client de téléchargement est désactivé.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND": "Le proxy de téléchargement est introuvable.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE": "Le client de téléchargement sélectionné n'est plus éligible. Actualisez le routage et réessayez.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL": "La source du téléchargement doit être une URL NZB.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED": "Une indication de source est requise pour mettre un téléchargement en file.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND": "La soumission du téléchargement est introuvable.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "Valeur d'épisode non valide.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED": "Les redirections d'artefact de téléchargement doivent utiliser des URL HTTP(S).",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED": "Ce téléchargement a déjà été soumis au téléchargeur HTTP.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND": "Le téléchargement HTTP est introuvable.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE": "La file du téléchargeur HTTP n'est pas accessible en écriture.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE": "La file du téléchargeur HTTP ne peut pas être inspectée.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE": "Un paramètre du téléchargeur HTTP est hors de sa plage autorisée.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED": "Type de recherche par identifiant non pris en charge.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED": "Une source d'artefact d'indexeur est requise.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "L'URL de base de l'indexeur n'est pas valide.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "L'actualisation des capacités de l'indexeur nécessite son URL de base.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED": "L'actualisation des capacités de l'indexeur n'a pas reçu son proxy attribué ; refus de l'envoyer directement.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "Les paramètres de l'indexeur ne sont pas valides.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND": "La configuration de l'indexeur est introuvable.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID": "Curseur d'erreurs d'indexeur non valide.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED": "La correspondance de l'indexeur a changé ; actualisez le routage et réessayez.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND": "L'indexeur est introuvable.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED": "Ce fournisseur d'indexeur n'est pas pris en charge.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED": "Le proxy est désactivé pour cet indexeur.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND": "Le proxy de l'indexeur est introuvable.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM": "L'indexeur a résolu un autre élément ; refus de soumettre.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE": "L'indexeur a résolu une autre page ; refus de soumettre.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE": "Le routage des indexeurs est indisponible.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE": "Les paramètres de l'indexeur ont changé pendant la validation ; rechargez et réessayez.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY": "Au moins un champ de configuration de l'indexeur doit être fourni.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL": "Un magnet nécessite le protocole torrent.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT": "Le lancement d'une recherche de cycle de vie nécessite une intention de reçu acceptée.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID": "Le lancement d'une recherche de cycle de vie nécessite un identifiant d'exécution de tâche préalloué.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND": "Le titre correspondant est introuvable.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING": "Les épisodes correspondants sont en pause ou déjà en téléchargement. Reprenez l'acquisition en pause ou attendez la fin du téléchargement.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT": "Aucun client de téléchargement compatible et activé n'est autorisé par le routage.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "L'ID de tâche NZBGet n'est pas valide.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED": "Le paramètre KeepHistory de NZBGet vaut 0 ; les téléchargements terminés sont donc supprimés avant que Scryer puisse les importer. Réglez KeepHistory sur au moins 1 dans NZBGet.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE": "NZBGet ne prend pas en charge cette signature de requête.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "L'ID de file d'attente NZBGet n'est pas valide.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED": "Cette version de NZBGet est trop ancienne. Scryer nécessite NZBGet 12.0 ou une version plus récente.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE": "L'artefact NZB résolu dépasse la limite de taille.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED": "La charge utile NZB téléchargée est un fichier ; seuls les NZB bruts, gzip, zlib ou zstd peuvent être préparés.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED": "La charge utile NZB compressée n'a pas pu être décompressée.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML": "La charge utile NZB téléchargée ne ressemblait pas à du XML.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID": "L'élément racine de la charge utile NZB téléchargée doit être <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED": "Le décodage du texte XML du NZB a échoué.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT": "La charge utile NZB téléchargée contient du contenu hors de son élément racine.",
  "error.reason.ACQUISITION_NZB_XML_INVALID": "La charge utile NZB téléchargée n'était pas du XML valide : fin de fichier inattendue.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID": "Le nom de sortie n'est pas un simple nom de fichier.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED": "L'identifiant de la tâche et le mot de passe de remplacement sont requis.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE": "L'acquisition est en pause pour du contenu couvert par cette release. Reprenez-la avant de lancer une recherche.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING": "L'acquisition a été mise en pause pendant que cette recherche attendait. Reprenez-la avant de lancer une recherche.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED": "Prowlarr a rejeté les identifiants configurés.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID": "La configuration de Prowlarr n'est pas valide.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED": "Les configurations parentes Prowlarr servent uniquement à la gestion ; recherchez via les indexeurs enfants synchronisés.",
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
  "scoring.mandatoryRejection": "Exigence obligatoire non satisfaite",
  "scoring.finalScoreRejection": "Score final refusé",
  "settings.refFnBlockScore":
    "Renvoie -10000 comme pénalité que les autres scores peuvent compenser",
  "label.ready": "Prêt",
  "label.moreInfo": "Plus d'informations",
  "label.search": "Rechercher",
  "label.autoSearch": "Recherche automatique",
  "label.interactiveSearch": "Recherche interactive",
  "label.interactive": "Interactive",
  "label.searching": "Recherche en cours",
  "help.autoSearchTooltip":
    "Recherche automatique et mise en file d'attente de la dernière version correspondante pour cet élément.",
  "help.interactiveSearchTooltip":
    "Lancer une recherche maintenant et ouvrir le sélecteur de versions pour choisir quoi mettre en file d'attente.",
  "series.searchSeason": "Rechercher un pack de saison",
  "help.seasonSearchTooltip":
    "Rechercher sur les indexeurs un pack de saison pour cette saison.",
  "label.refresh": "Actualiser",
  "label.refreshing": "Actualisation…",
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
  "label.actions": "Actions",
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
  "error.passwordLengthRequirement":
    "Le mot de passe ne respecte pas la longueur requise par la configuration.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "Le défi TOTP a expiré ou n'existe pas. Reconnectez-vous.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Modifiez votre propre mot de passe depuis votre profil, pas depuis la gestion des utilisateurs.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "Ce client de téléchargement utilise un proxy qui n'existe plus. Choisissez-lui un autre proxy.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG n'a renvoyé aucune métadonnée pour ce film.",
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
  "label.clear": "Effacer",
  "label.add": "Ajouter",
  "label.remove": "Retirer",
  "label.yes": "Oui",
  "label.no": "Non",
  "label.filter": "Filtre",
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
  "label.testConnection": "Tester la connexion",
  "external.openOn": "Ouvrir sur {{site}}",
  "label.unknown": "Inconnu",
  "label.deleting": "Suppression…",
  "label.default": "par défaut",
  "label.language": "Langue",
  "label.unknownType": "type inconnu",
  "label.yearUnknown": "année inconnue",
  "label.noArt": "pas d'illustration",
  "color.magenta": "Magenta",
  "nav.dashboard": "Tableau de bord",
  "nav.movies": "Films",
  "nav.series": "Séries",
  "nav.anime": "Animé",
  "nav.activity": "Activité",
  "nav.calendar": "Calendrier",
  "nav.settings": "Paramètres",
  "nav.library": "Bibliothèque",
  "nav.import": "Importer",
  "nav.requests": "Demandes",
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
  "dashboard.sourceImports": "imports",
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
  "dashboard.storageUnavailable": "Utilisation indisponible",
  "dashboard.storageUsage": "{{used}}/{{total}} To",
  "dashboard.tagLow": "FAIBLE",
  "dashboard.tagCrit": "CRIT",
  "dashboard.queueCount": "{{count}} actifs",
  "dashboard.queueCountOne": "1 actif",
  "settings.profile": "Profil",
  "settings.general": "Général",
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
  "settings.users": "Utilisateurs",
  "settings.indexers": "Indexeurs",
  "settings.indexerSearch": "Recherche d'indexeurs",
  "settings.pluginBeta": "Bêta",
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
    "SSH nécessite un nom d’utilisateur et une clé privée Ed25519. L’authentification par mot de passe n’est pas prise en charge.",
  "settings.proxyPrivateKey": "Clé privée",
  "settings.proxyPrivateKeyHelp":
    "seules les clés privées Ed25519 sont prises en charge ; générez-en une avec `ssh-keygen -t ed25519` et collez ici la clé privée OpenSSH",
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
    "Un tunnel SSH nécessite une clé privée Ed25519.",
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
  "settings.proxyTunnelKeepalive": "Keepalive",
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
  "jobs.startedAt": "Démarré {{value}}",
  "jobs.completedAt": "Complété {{value}}",
  "jobs.failedToTrigger": "Impossible de lancer la tâche",
  "jobs.column.name": "Nom",
  "jobs.column.schedule": "Planification",
  "jobs.column.nextRun": "Prochaine exécution",
  "jobs.column.lastRun": "Dernière exécution",
  "jobs.column.status": "État",
  "jobs.action.run": "Exécuter",
  "jobs.action.runNow": "Exécuter maintenant",
  "jobs.cancelSearchRequested":
    "Annulation demandée. L'étape de recherche en cours se terminera avant l'arrêt des suivantes.",
  "jobs.cancelSearchNotRunning": "Cette recherche n'est plus en cours.",
  "jobs.cancelSearchFailed": "Impossible d'annuler la recherche.",
  "jobs.status.idle": "Inactif",
  "jobs.status.queued": "En file d’attente",
  "jobs.status.discovering": "Découverte",
  "jobs.status.running": "En cours",
  "jobs.status.completed": "Complété",
  "jobs.status.warning": "Avertissement",
  "jobs.status.failed": "Échoué",
  "jobs.triggerSource.manual": "Manuel",
  "jobs.triggerSource.scheduledStartup": "Démarrage planifié",
  "jobs.triggerSource.scheduledInterval": "Intervalle planifié",
  "jobs.triggerSource.systemInternal": "Interne au système",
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
    "Supprime aussi {{names}} avec ses fichiers. Le fichier quitte le disque.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Supprime aussi le fichier de film de {{names}}. Les deux titres restent.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · fichiers: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "Vous ne pouvez pas retirer le nom de l'autre titre, seul le nom de ce titre peut donc être retiré.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} titres hors de cette sélection",
  "settings.movieSettingsSaved": "Paramètres des films enregistrés.",
  "settings.seriesSettingsSaved": "Paramètres des séries enregistrés.",
  "settings.qualityProfileSection": "Profil de qualité",
  "settings.qualityProfileGlobalLabel": "Profil de qualité par défaut (global)",
  "settings.qualityProfileNameRequired":
    "Le nom du profil de qualité est requis.",
  "settings.qualityProfileGlobalHelp":
    "Utilisé lorsqu'une catégorie ne le remplace pas.",
  "settings.qualityProfileOverrideLabel": "Remplacement qualité {{category}}",
  "settings.qualityProfileOverridesLabel":
    "Remplacements de profil de qualité par catégorie",
  "settings.qualityProfileOverrideHelp":
    "Utilisez « hériter » pour utiliser le profil global par défaut pour cette catégorie de contenu.",
  "settings.qualityProfileInheritLabel": "Hériter du global",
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
  "settings.acquisitionMaxScopesPerCycle":
    "Nombre max d'éléments évalués par cycle",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "Plafond d'évaluation par cycle de rattrapage. Les limites des indexeurs — pas cette valeur — déterminent le débit réel des requêtes.",
  "settings.acquisitionReconvergeDays": "Reconvergence après (jours)",
  "settings.acquisitionReconvergeDaysHelp":
    "0 le désactive (recommandé) : les éléments convergés sont surveillés via RSS. À n'activer qu'en dernier recours si un flux s'avère incomplet.",
  "settings.delayProfileExisting": "Profils de délai existants",
  "settings.delayProfileNone":
    "Aucun profil de délai configuré. Les versions seront récupérées immédiatement.",
  "settings.delayProfileCreate": "Créer un profil",
  "settings.delayProfileEdit": "Modifier le profil",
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
  "settings.downloadClientCreate": "Enregistrer le client de téléchargement",
  "settings.downloadClientUpdate": "Mettre à jour le client de téléchargement",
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
  "settings.downloadClientNamePlaceholder": "Mon client de téléchargement",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "ex. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Statut",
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
  "settings.indexerCategorySeries": "Series",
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
  "settings.renameTemplateLabel": "Modèle de renommage",
  "settings.renameTemplatePlaceholder": "Placeholder",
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
  "settings.renameTokenTitle": "Nom du titre",
  "settings.renameTokenYear": "Année de sortie",
  "settings.renameTokenTitleWithYear":
    "Nom du titre suivi de l'année, ajoutée seulement si le nom ne se termine pas déjà par celle-ci",
  "settings.renameTokenTitleWithoutYear":
    "Nom du titre sans l'année éventuelle à la fin",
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
  "settings.folderValidationUnknownToken":
    "Les modèles de dossier prennent en charge {title}, {year} et les jetons d'ID externes. Jeton invalide : {{token}}",
  "settings.renameValidationEmpty":
    "Le modèle de renommage ne peut pas être vide",
  "settings.mediaSettingsSaved": "Paramètres des médias enregistrés.",
  "rename.previewButton": "Aperçu du renommage",
  "rename.previewing": "Aperçu en cours…",
  "rename.applyButton": "Appliquer le renommage",
  "rename.applying": "Application en cours…",
  "rename.currentPath": "Actuel",
  "rename.proposedPath": "Proposé",
  "rename.planSummary":
    "{{total}} élément(s), {{renamable}} renommable(s), {{noop}} sans changement, {{conflicts}} conflit(s), {{errors}} erreur(s)",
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
  "settings.generalPlaceholder":
    "Configurez la langue et d'autres préférences globales.",
  "settings.historyRetentionTitle": "Rétention de l’historique",
  "settings.historyRetentionHelp":
    "Cela conserve l’historique visible par l’utilisateur et la piste d’audit de Scryer. Les modifications prendront effet lors de la prochaine exécution du nettoyage.",
  "settings.historyRetentionExternalHelp":
    "Le nettoyage opérationnel des données temporaires d’acquisition continue de s’exécuter, et ce réglage ne contrôle pas l’historique conservé par SABnzbd, NZBGet ou Weaver.",
  "settings.featuresHeader": "Fonctionnalités",
  "settings.experimentalFeaturesLabel":
    "Activer les fonctionnalités expérimentales",
  "settings.experimentalFeaturesHelp":
    "Affiche les fonctionnalités encore en cours de finalisation pour tous sur cette instance : le déplacement de titres entre bibliothèques et racines, et les règles de cycle de vie.",
  "settings.personalizedDiscoveryLabel": "Découverte personnalisée",
  "settings.personalizedDiscoveryHelp":
    "Envoie un résumé de votre bibliothèque à la passerelle de métadonnées afin que la Découverte puisse recommander des titres en fonction de ce que vous possédez. Désactivez cette option pour limiter la Découverte aux flux publics.",
  "settings.srrdbFilenameRecoveryLabel":
    "Récupérer les noms de fichiers obfusqués depuis srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "Lorsqu'un import automatique depuis SABnzbd ou NZBGet contient des fichiers vidéo aux noms obfusqués, Scryer envoie la somme de contrôle CRC-32 et la taille de chaque fichier à srrdb.com, un service tiers, afin de retrouver le nom d'origine. Rien d'autre concernant votre bibliothèque ou le fichier n'est envoyé. Les fichiers sur le disque ne sont jamais renommés.",
  "discovery.personalizedDisabled":
    "La découverte personnalisée est désactivée pour cette instance.",
  "discovery.section.fromYourWatchlist": "De votre liste à regarder",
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
  "settings.historyRetentionValidation":
    "Le nombre de jours de rétention de l’historique doit être au moins de 1, sauf si l’historique est conservé indéfiniment.",
  "settings.languageChangeTitle": "Changer de langue",
  "settings.languageChangeWarning":
    "Le passage à {{language}} téléchargera à nouveau les métadonnées de tous les titres de votre bibliothèque (noms, descriptions, titres de tri) dans la nouvelle langue. Cela peut prendre plusieurs minutes en fonction de la taille de votre bibliothèque. L'interface changera immédiatement.",
  "settings.languageChangeConfirm": "Changer de langue",
  "settings.metadataRehydrationStarted":
    "La réhydratation des métadonnées a commencé. Les titres seront mis à jour en arrière-plan.",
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
  "search.addConfigMonitorType": "Type de surveillance",
  "search.addConfigNoQualityProfiles": "Aucun profil de qualité configuré.",
  "search.seasonFolder.enabled": "Activé",
  "search.seasonFolder.disabled": "Désactivé",
  "search.monitorType.monitored": "Surveillé",
  "search.monitorType.unmonitored": "Non surveillé",
  "search.monitorType.futureEpisodes": "Épisodes futurs",
  "search.monitorType.missingAndFutureEpisodes": "Épisodes manquants + futurs",
  "search.monitorType.allEpisodes": "Tous les épisodes",
  "search.monitorType.none": "Aucun",
  "search.adding": "Ajout en cours…",
  "search.facetMovie": "Film",
  "search.facetSeries": "Series",
  "search.facetAnime": "Animé",
  "search.metadataSearch": "Recherche de métadonnées",

  "toast.catalogAdded": "Ajouté au catalogue",
  "toast.catalogAddedAutoSearch":
    "Recherche automatique mise en file d’attente.",
  "toast.viewInCatalog": "Voir dans le catalogue",

  "label.back": "Retour",
  "label.copy": "Copier",
  "label.copied": "Copié",
  "label.dismiss": "Fermer",
  "pwa.offline":
    "Vous êtes hors ligne. Certaines fonctionnalités peuvent être indisponibles.",
  "pwa.installApp": "Installer Scryer",
  "pwa.iosInstallHint":
    "Appuyez sur le bouton de partage et sélectionnez « Ajouter à l'écran d'accueil » pour installer.",
  "title.addAndQueue": "Ajouter et mettre en file",
  "title.addToCatalog": "Ajouter au catalogue",
  "title.name": "Nom du titre",
  "title.namePlaceholder": "Rechercher sur TVDB par titre",
  "title.facet": "Type",
  "title.manageMovies": "Gérer les films",
  "title.manageSeries": "Gérer les séries",
  "title.manageAnime": "Gérer les anime",
  "title.monitored": "Surveillé",
  "title.ended": "Terminé",
  "title.continuing": "En production",
  "title.upcoming": "À venir",
  "title.backToFacet": "Retour à {{facet}}",
  "title.notFound": "Titre introuvable.",
  "title.noPoster": "Pas d'affiche",
  "title.addedAt": "Ajouté le {{date}}",
  "title.monitorAction": "Surveiller",
  "title.unmonitorAction": "Ne plus surveiller",
  "title.filterPlaceholder": "Filtrer les titres gérés",
  "title.loading": "Aucune donnée chargée",
  "title.noManaged": "Aucun titre trouvé pour cette section.",
  "title.statusTemplate": "{{count}} titre(s) chargé(s).",
  "title.contextPanelTitle": "Détails du titre",
  "title.contextForYouTitle": "Recommandé depuis votre bibliothèque",
  "title.contextForYouTop": "Top",
  "title.contextForYouGenre": "Parce que vous aimez {{genre}}",
  "title.contextForYouEmptyTitle": "Pas encore de recommandations",
  "title.contextForYouEmptyBody":
    "Ajoutez ou analysez des titres pour créer cette vue de bibliothèque.",
  "title.topBilledCast": "Tête d'affiche",
  "title.dubCast": "Voix de doublage",
  "title.dubCastLanguage": "Langue",
  "title.contextMoreLikeThis": "Titres similaires",
  "title.contextAdded": "Ajouté",
  "title.table.facet": "Type",
  "title.table.monitored": "Surveillé",
  "title.table.qualityTier": "Qualité",
  "title.table.profile": "Profil",
  "title.table.episodes": "Épisodes",
  "title.table.status": "État",
  "title.table.size": "Taille",
  "title.viewModeToggle": "Mode d'affichage",
  "title.viewModeCompact": "Compact",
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
  "title.seasonMonitored": "Saison surveillée",
  "title.episodeMonitored": "Épisode surveillé",
  "title.seriesMovieMonitored": "Film de série surveillé",
  "title.deleteFilesOnDisk": "Supprimer les fichiers sur le disque",
  "title.seasonsAndEpisodes": "Saisons et épisodes",
  "title.noTrackedSeasons":
    "Aucune saison n'est encore suivie pour cette série.",
  "title.fetchingData": "Récupération des données",
  "title.noFilesTracked": "Aucun fichier suivi.",
  "title.noFilesTrackedHint":
    "Lancez une analyse de la bibliothèque pour détecter les fichiers sur le disque.",
  "title.configureRootFoldersHint":
    "Configurez vos dossiers racine de données dans les paramètres de cette section avant d’analyser cette bibliothèque.",
  "title.configureRootFoldersButton": "Configurer les dossiers racine",
  "title.descriptionUnavailable": "Aucune description disponible.",
  "title.canon": "Canon",
  "title.mixed": "Mixte",
  "title.specials": "Épisodes spéciaux",
  "title.seasonNumber": "Saison {{number}}",
  "title.episodeRange": "Épisodes {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} épisode",
  "title.episodeCountOther": "{{count}} épisodes",
  "title.noReleasesFound": "Aucune publication trouvée pour {{name}}.",
  "title.searchNeedsDownloadClientTitle":
    "La recherche nécessite un client de téléchargement",
  "title.searchNeedsDownloadClientDescription":
    "Configurez au moins un client de téléchargement avant d'utiliser la recherche ou la recherche interactive depuis cette page de titre.",
  "title.searchNeedsDownloadClientAction":
    "Ouvrir les clients de téléchargement",
  "title.qualityProfile": "Profil de qualité",
  "title.rootFolder": "Dossier racine",
  "title.defaultRootFolder": "Par défaut ({{path}})",
  "title.inheritDefault": "Hériter du défaut",
  "title.monitoredSection": "{{facet}} surveillé(s)",
  "title.searchReleasesAction": "Search Releases",
  "title.queueLatest": "Récupérer le dernier",
  "search.addConfigRequiredAudio": "Langue audio requise",
  "search.addConfigPreferredAudio": "Langue audio préférée",
  "search.addConfigAudioChoose": "Choisir des langues",
  "search.addConfigAudioRequireNone": "N'en exiger aucune",
  "title.preferredAudioLanguages": "Langues audio préférées",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "Scryer ne reconnaît pas cette langue audio.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "La clé des sauvegardes automatiques ne peut pas être effacée tant que les sauvegardes automatiques sont activées. Désactivez d'abord les sauvegardes automatiques.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "Ce type de média n'a pas de bibliothèque par défaut.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "La disponibilité par défaut des films doit être announced, in_cinemas ou released.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Chaque entrée de routage des clients de téléchargement doit indiquer un client de téléchargement.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Chaque entrée de routage des indexeurs doit indiquer un indexeur.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "« Surveiller les spéciaux et OVA » n'est disponible que pour les bibliothèques d'anime.",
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
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "Aucun plugin de sous-titres installé ne prend en charge ce type de fournisseur.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "Les paramètres du fournisseur de sous-titres doivent être un objet JSON valide.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "Ce fournisseur de sous-titres n'est pas configuré.",
  "lists.refusal.routeAudioLanguageUnknown":
    "Scryer ne reconnaît pas la langue audio d'une route.",
  "requests.requestedAudioLanguages": "Langues audio demandées",
  "requests.requestedRequiredAudio": "Requises : {{languages}}",
  "requests.requestedPreferredAudio": "Préférées : {{languages}}",
  "title.requiredAudioLanguages": "Langues audio requises",
  "title.originalAudioLanguagePerTitle": "Langue d’origine (par titre)",
  "title.requiredAudioLanguagesFacetInfo":
    "Ces langues sont appliquées lors de la sélection des versions et de la validation de l'importation pour cette facette.",
  "title.fixMatchHeading": "Corriger la correspondance des métadonnées",
  "title.fixMatchAction": "Corriger la correspondance",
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
  "pendingImports.title": "Importations en attente",
  "pendingImports.description":
    "Résolvez les éléments sur disque sans correspondance pour {{facet}} en sélectionnant la correspondance de métadonnées correcte.",
  "pendingImports.loading": "Chargement des importations en attente…",
  "pendingImports.loadFailed":
    "Échec du chargement des importations en attente.",
  "pendingImports.empty": "Aucune importation en attente pour cette facette.",
  "pendingImports.path": "Chemin",
  "pendingImports.searchPlaceholder": "Rechercher des titres de métadonnées",
  "pendingImports.searching": "Recherche de métadonnées…",
  "pendingImports.searchFailed": "Échec de la recherche des métadonnées.",
  "pendingImports.noSearchResults":
    "Aucune correspondance de métadonnées trouvée.",
  "pendingImports.searchAction": "Rechercher et faire correspondre",
  "pendingImports.match": "Associer",
  "pendingImports.resolveSuccess":
    "Résolu en attente d'importation pour {{name}}.",
  "pendingImports.resolveFailed":
    "Échec de la résolution de l'importation en attente.",
  "pendingImports.prev": "Précédent",
  "pendingImports.next": "Suivant",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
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
  "nzb.searchFailed": "La recherche de publications a échoué.",
  "nzb.queue": "File d'attente",
  "nzb.queueAdditionalFile": "Ajouter comme fichier supplémentaire",
  "nzb.noConsideredResults":
    "Aucune version n'a satisfait le profil de qualité.",
  "nzb.showScoringLog": "Afficher le journal de scoring",
  "nzb.hideScoringLog": "Masquer le journal de scoring",
  "nzb.score": "Score",
  "nzb.size": "Taille",
  "nzb.scoringLog": "Journal de scoring",
  "nzb.total": "Total",
  "media.posterAlt": "Affiche de {{name}}",
  "activity.history": "Historique",
  "activity.scryerSubmitted": "Envoyé par Scryer",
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
  "queue.state.importing": "Importing",
  "queue.state.importPending": "Importation en attente",
  "queue.state.importBlocked": "Importation bloquée",
  "queue.state.failed": "Échoué",
  "queue.state.ignored": "Ignoré",
  "queue.state.unknown": "Inconnu",
  "queue.manualImport": "Importation manuelle",
  "queue.manualImporting": "Ajout à la file…",
  "queue.transfer.copying": "Copying",
  "queue.transfer.extracting": "Extracting",
  "queue.transfer.finalizing": "Finalizing",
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
  "queue.assignTitleQueued": "Titre attribué. L'importation sera réévaluée.",
  "queue.assignTitleFailed": "Échec de l'attribution du titre.",
  "queue.assignTitleBeforeImport":
    "Attribuez un titre avant de lancer l’importation manuelle.",
  "queue.ignore": "Ignorer",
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
  "queue.pause": "Pause",
  "queue.pauseSuccess": "Téléchargement mis en pause.",
  "queue.pauseFailed": "Échec de la mise en pause du téléchargement.",
  "queue.resume": "Reprendre",
  "queue.resumeSuccess": "Téléchargement repris.",
  "queue.resumeFailed": "Échec de la reprise du téléchargement.",
  "queue.deleting": "Suppression…",
  "queue.deleteQueued": "Suppression du téléchargeur mise en file d'attente.",
  "queue.deleteFailed":
    "Échec de la suppression du téléchargement du téléchargeur.",
  "queue.removeFromDownloader": "Supprimer du téléchargeur",
  "queue.deleteConfirmTitle": "Supprimer du téléchargeur",
  "queue.deleteConfirmDescription":
    "Supprimer ce téléchargement du téléchargeur ? Il sera ignoré une fois la suppression confirmée par le téléchargeur.",
  "queue.manualUnavailableForResult":
    "La mise en file manuelle n’est pas disponible pour ce résultat.",
  "importHistory.retry": "Réessayer l’importation",
  "importHistory.retryHelp":
    "Réévalue les fichiers déjà téléchargés avec l’affectation et le profil de qualité actuels. Ne relance pas le téléchargement.",
  "importHistory.retryWithPassword":
    "Réessayer l’importation avec un mot de passe",
  "importHistory.passwordRequired": "Mot de passe requis",
  "importHistory.passwordPlaceholder": "Mot de passe de l'archive",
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
  "settings.createUser": "Créer un utilisateur",
  "settings.username": "Nom d'utilisateur",
  "settings.password": "Mot de passe",
  "settings.permissions": "Droits",
  "settings.noUsers": "Aucun utilisateur chargé.",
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
  "settings.indexerUpdate": "Mettre à jour l'indexeur",
  "settings.indexerCreate": "Créer un indexeur",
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
  "settings.rules": "Règles personnalisées",
  "settings.noRulesFound": "Aucune règle personnalisée configurée.",
  "settings.trashPacksTitle": "Packs de langue TRaSH Guides",
  "settings.trashPacksHelp":
    "Packs de score dérivés des TRaSH Guides. Sélectionnez un pack pour appliquer sa politique de langue prédéfinie.",
  "settings.trashPackFrenchConflict":
    "« {{name}} » est déjà activé. Désactivez-le avant d'activer un autre pack français.",
  "settings.ruleCreate": "Créer une règle",
  "settings.ruleUpdate": "Mettre à jour la règle",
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
  "settings.ruleLibraryCommunityEmpty":
    "Aucun pack de règles communautaires disponible. Actualisez le registre des plugins pour rechercher de nouveaux packs.",
  "settings.subtitles": "Sous-titres",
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
  "settings.pp.created": "Script créé.",
  "settings.pp.updated": "Script mis à jour.",
  "settings.pp.deleted": "Script supprimé.",
  "settings.pp.toggled": "Script {{state}}.",
  "settings.plugins": "Plugins",
  "settings.scripts": "Scripts",
  "settings.pluginsRefresh": "Actualiser le registre",
  "settings.pluginAutoUpdateEnabled":
    "Mettre à jour automatiquement les correctifs des plugins",
  "settings.pluginAutoUpdateEnabledHelp":
    "Lorsque cette option est activée, la tâche planifiée « Plugin Catalog Refresh » (ou son exécution manuelle) met à jour les plugins officiels vers leur dernière version corrective, p. ex. 1.0.1 → 1.0.2, et installe les versions optimisées de la version installée lorsqu’il en existe une. Les versions mineures et majeures restent à la charge de l’opérateur.",
  "settings.host": "Hôte",
  "settings.port": "Port",
  "settings.baseUrl": "URL de base",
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
    "Failed to install plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "Le plugin « {{name}} » a été rétabli vers la version intégrée.",
  "status.pluginUninstalled": "Plugin « {{name}} » désinstallé.",
  "status.pluginUpgraded":
    "Plugin « {{name}} » mis à niveau vers v{{version}}.",
  "status.pluginAutoUpdateSettingsSaved":
    "Paramètre de mise à jour automatique des plugins enregistré.",
  "status.pluginToggled": "Plugin « {{name}} » {{state}}.",
  "form.indexerNamePlaceholder": "Mon indexeur Newznab",
  "form.providerTypePlaceholder": "Type de fournisseur",
  "form.apiKeyInputPlaceholder": "clé API",
  "form.apiKeyStoredPlaceholder": "enregistrée (laissez vide pour conserver)",
  "form.usernamePlaceholder": "nom d'utilisateur",
  "form.passwordPlaceholder": "mot de passe",
  "form.newPasswordPlaceholder": "nouveau mot de passe",
  "form.indexerValidation":
    "Le nom, le type de fournisseur et l'URL de base sont requis.",
  "qualityProfile.noProfilesFound": "Aucun profil trouvé.",
  "qualityProfile.editProfile": "Modifier le profil de qualité",
  "qualityProfile.profileNameLabel": "Nom du profil",
  "qualityProfile.qualityTiersAndArchival":
    "Paliers de qualité et qualité d'archivage",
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
  "qualityProfile.personaEfficient": "Efficient",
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
  "episode.filler": "Filler",
  "episode.recap": "Récapitulatif",
  "episode.titleTba": "À annoncer",
  "episode.special": "Spécial",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternatif",
  "mediaFile.pendingScan": "Analyse en attente",
  "mediaFile.scanFailed": "Échec de l'analyse",
  "mediaFile.primary": "Principal",
  "mediaFile.additional": "Supplémentaire",
  "mediaFile.makePrimary": "Définir comme principal",
  "mediaFile.audioCount": "{{count}} audio",
  "mediaFile.subtitleCount": "{{count}} sous-titres",
  "mediaFile.delete": "Supprimer le fichier",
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
  "subtitle.providerUnavailableTitle": "Service de sous-titres indisponible",
  "subtitle.providerUnavailableBody":
    "Le service de sous-titres est actuellement indisponible pour ce fichier.",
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
  "settings.monitorSpecialsLabel": "Surveiller les spéciaux et OVA",
  "settings.monitorSpecialsDescription":
    "Surveiller automatiquement les épisodes spéciaux et les OVA lors de l'ajout d'anime",
  "settings.interSeasonMoviesLabel": "Films inter-saisons",
  "settings.interSeasonMoviesDescription":
    "Créer des entrées narratives pour les films canoniques entre les saisons",
  "settings.monitorFillerMoviesLabel": "Films de remplissage de moniteur",
  "settings.monitorFillerMoviesDescription":
    "Inclure les films classés comme remplissage dans la file d'attente de téléchargement",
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
  "settings.nfoWriteOnImportLabel": "Écrire les NFO à l'importation",
  "settings.nfoWriteOnImportDescription":
    "Écrire des fichiers de métadonnées .nfo compatibles Kodi/Jellyfin/Emby à côté des médias importés ; un fichier .nfo existant n'est jamais écrasé",
  "settings.plexmatchWriteOnImportLabel": "Écrire .plexmatch à l'importation",
  "settings.plexmatchWriteOnImportDescription":
    "Écrire des fichiers indicatifs Plex pour une correspondance de séries précise sans devinette de nom",
  "settings.minAvailabilityLabel": "Disponibilité minimum",
  "settings.minAvailability.announced": "Annoncé",
  "settings.minAvailability.in_cinemas": "En salles",
  "settings.minAvailability.released": "Sorti",
  "status.titleRequired": "Le titre est requis.",
  "status.facetRequired": "Le type est requis.",
  "status.catalogAddSuccess": "{{name}} ajouté au catalogue.",
  "status.catalogAddSuccessAutoSearch":
    "{{name}} ajouté au catalogue. Recherche automatique mise en file d'attente.",
  "status.queueSuccess": "{{name}} mis en file d'attente",
  "status.primaryMovieFileUpdated": "Fichier principal du film mis à jour",
  "status.queuedLatest": "Dernière version récupérée pour {{name}}",
  "status.nothingFound": "Aucun résultat trouvé.",
  "status.searchingTvdb": "Recherche de métadonnées TVDB pour « {{query}} ».",
  "status.foundTvdb": "{{count}} résultat(s) TVDB trouvé(s).",
  "status.foundNzb": "{{count}} résultat(s) NZBGeek trouvé(s).",
  "status.renamePreviewGenerated":
    "Aperçu du renommage prêt : {{renamable}} sur {{total}} fichier(s) peut/peuvent être renommé(s).",
  "status.releaseMissingCandidateToken":
    "La version sélectionnée ne possède pas de jeton candidat vérifié.",
  "status.deleteCatalogConfirm":
    "Retirer {{name}} du catalogue ? Utilisez l'option ci-dessous pour supprimer également les fichiers locaux.",
  "status.titleMatchUpdated": "Correspondance mise à jour pour {{name}}.",
  "status.languageChanged": "Langue de l'interface définie sur {{language}}.",
  "status.editingIndexer": "Modification de l'indexeur {{name}}",
  "status.editingDownloadClient":
    "Modification du client de téléchargement {{name}}",
  "status.deletingUser": "Supprimer l'utilisateur {{name}} ?",
  "status.deletingUserListsWarning":
    "Les listes suivies par cet utilisateur et leur historique de synchronisation sont également supprimés.",
  "status.deletingIndexer": "Supprimer l'indexeur {{name}} ?",
  "status.userRequired": "Le nom d'utilisateur et le mot de passe sont requis.",
  "status.passwordRequired": "Le mot de passe est requis.",
  "status.failedToCreate": "Échec de la création de l'élément.",
  "status.failedToDelete": "Échec de la suppression de l'élément.",
  "status.failedToLoad": "Échec du chargement des données.",
  "status.failedToUpdate": "Échec de la mise à jour de l'élément.",
  "status.indexerCreated": "Indexeur enregistré.",
  "status.indexerUpdated": "Indexeur mis à jour.",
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
  "status.ruleCreated": "Règle enregistrée.",
  "status.ruleUpdated": "Règle mise à jour.",
  "status.ruleDeleted": "Règle {{name}} supprimée.",
  "status.ruleToggled": "Règle {{name}} {{state}}.",
  "status.editingRule": "Modification de la règle {{name}}",
  "status.deletingRule": "Supprimer la règle {{name}} ?",
  "status.downloadClientCreated": "Client de téléchargement enregistré.",
  "status.downloadClientUpdated": "Client de téléchargement mis à jour.",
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
  "status.apiError": "La requête a échoué",
  "user.created": "Utilisateur {{name}} créé.",
  "user.permissionsUpdated": "Droits mis à jour pour {{name}}.",
  "user.passwordUpdated": "Mot de passe mis à jour pour {{name}}.",
  "profile.accountInfo": "Compte",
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
  "profile.passkeyDeleteFailed": "Échec de la suppression de la passkey.",
  "profile.passkeyOperationFailed": "La requête de passkey a échoué.",
  "auth.signIn": "Se connecter",
  "auth.signingIn": "Connexion en cours…",
  "auth.username": "Nom d'utilisateur",
  "auth.password": "Mot de passe",
  "auth.passkeySigningIn": "Connexion avec passkey…",
  "auth.passkeyUnsupported":
    "Ce navigateur ne prend pas en charge les passkeys.",
  "auth.passkeyCancelled": "La demande de passkey a été annulée.",
  "auth.logoutButton": "Se déconnecter",
  "nav.wanted": "À rechercher",
  "wanted.title": "Éléments recherchés",
  "wanted.refreshing": "Actualisation…",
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
  "wanted.decision.qualityBlocked": "Bloqué par la qualité",
  "wanted.decision.episodeAvailabilityBlocked":
    "En attente de la date de diffusion",
  "wanted.decision.upgradeRejected": "Mise à niveau rejetée",
  "wanted.decision.pendingDelay": "Délai en attente",
  "wanted.decision.alreadyActive": "Déjà actif",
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
  "wanted.decDelta": "Delta",
  "wanted.decSize": "Taille",
  "wanted.decDate": "Date",
  "wanted.tabWanted": "Éléments recherchés",
  "wanted.tabCutoff": "Cutoff non atteint",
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
  "settings.notificationChannelUpdate": "Mettre à jour le canal",
  "settings.notificationSubscriptionCreate": "Ajouter un abonnement",
  "settings.notificationSubscriptionUpdate": "Mettre à jour l'abonnement",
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
  "pending.forceGrab": "Récupérer maintenant",
  "pending.dismiss": "Ignorer",
  "pending.grabbed": "Version récupérée.",
  "pending.dismissed": "Version ignorée.",
  "setup.welcomeTitle": "Bienvenue sur Scryer",
  "setup.welcomeDescription": "Configurons l'essentiel pour vous lancer.",
  "setup.freshSetup": "Configurer à partir de zéro",
  "setup.freshSetupDescription":
    "Configurez les chemins de médias, installez des fournisseurs comme qBittorrent, et ajoutez des clients et indexeurs étape par étape.",
  "setup.importSetup": "Importer depuis Sonarr / Radarr",
  "setup.importSetupDescription":
    "Intégrer votre configuration existante dans Scryer.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Chemins des médias",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Client de téléchargement",
  "setup.stepIndexer": "Indexeur",
  "setup.stepSummary": "Résumé",
  "setup.stepConnect": "Connexion",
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
  "setup.mediaPathsTitle": "Où sont stockés vos médias ?",
  "setup.mediaPathsDescription":
    "Définissez les dossiers racine où Scryer organisera vos films et séries.",
  "setup.moviesPath": "Chemin des films",
  "setup.seriesPath": "Chemin des séries",
  "setup.animePath": "Chemin des anime",
  "setup.optional": "(optionnel)",
  "setup.browse": "Parcourir",
  "setup.mediaPathNotReachable": "Pas encore accessible",
  "setup.mediaPathsNotReachableWarning":
    "Certains chemins de médias ne sont pas encore accessibles. Ils ont été enregistrés et peuvent être modifiés plus tard dans les Paramètres.",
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
  "setup.apiKeyMasked":
    "Sonarr/Radarr masque cette clé API. Saisissez-la manuellement pour poursuivre l’importation :",
  "settings.runSetupWizard": "Lancer l'assistant de configuration",
  "history.title": "Historique",
  "history.empty": "Aucun événement dans l'historique",
  "history.event": "Événement",
  "history.titleColumn": "Titre",
  "history.date": "Date",
  "history.allEvents": "Tous les événements",
  "history.grabbed": "Récupéré",
  "history.downloadFailed": "Téléchargement échoué",
  "history.blocklisted": "Bloqué",
  "history.imported": "Importé",
  "history.importFailed": "Échec de l'importation",
  "history.importSkipped": "Importation ignorée",
  "history.importRejectedByRule": "Rejetée par une règle",
  "history.downloadCompleted": "Téléchargé",
  "history.fileDeleted": "Supprimé",
  "history.fileRestored": "Restauré",
  "history.fileRenamed": "Renommé",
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
  "settings.recycleBin": "Corbeille",
  "settings.recycleBinEnabled": "Activer la corbeille",
  "settings.recycleBinEnabledHelp":
    "Les fichiers multimédias supprimés et remplacés sont déplacés dans la corbeille avant suppression définitive.",
  "settings.recycleBinEnabledReadonly":
    "L’état de la corbeille est contrôlé par les utilisateurs autorisés à gérer la configuration.",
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
  "status.recycleBinSettingsSaved": "Paramètres de la corbeille enregistrés.",
  "settings.recycleBinPathExistingItems":
    "Changer de dossier déplace les éléments déjà recyclés vers le nouveau dossier. Un élément qui ne peut pas être déplacé reste dans l'ancien dossier et est listé ici après l'enregistrement.",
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
  "settings.lifecycleRuleView": "Voir",
  "settings.lifecycleRuleViewTitle": "Voir la règle intégrée",
  "settings.lifecycleRuleSystemOwnedNote":
    "Cette règle est fournie avec Scryer et ne peut pas être modifiée. Changez son état depuis la liste des règles.",
  "settings.lifecycleRuleGraceDays": "Jours de grâce",
  "settings.lifecycleRuleGraceDaysHelp":
    "Jours après la première correspondance de la règle avant que l'action ne s'exécute (aucune action ne s'exécute pour l'instant).",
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
  "settings.refLifecycleSeasonId": "ID de la saison en cours de décision.",
  "settings.refLifecycleEpisodeId": "ID de l'épisode en cours de décision.",
  "settings.refLifecycleStorageRootId": "ID de la racine configurée.",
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
  "move.destinationRootHelp":
    "Changer la destination ouvre le flux de déplacement au lieu d'enregistrer le titre.",
  "move.destinationNoSelection": "Aucun titre sélectionné.",
  "move.destinationMixedSourceLibraries":
    "La sélection couvre plusieurs bibliothèques ; déplacez une bibliothèque à la fois.",
  "move.destinationCrossLibraryNotice":
    "Ces titres quittent leur bibliothèque actuelle et rejoignent {{library}}.",
  "move.destinationLibraryInMoveWorkflow":
    "Choisissez une autre bibliothèque dans le flux de déplacement, après avoir sélectionné une racine de destination.",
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
  "indexerSearch.health.skipped": "ignoré",
  "indexerSearch.skipReason.indexerDisabled": "L'indexeur est désactivé",
  "indexerSearch.skipReason.temporarilyDisabled": "Désactivé temporairement",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Désactivé temporairement jusqu'à {{time}}",
  "indexerSearch.skipReason.backedOff": "En pause après des échecs récents",
  "indexerSearch.skipReason.backedOffUntil": "En pause jusqu'à {{time}}",
  "indexerSearch.skipReason.noTextSearch":
    "Ne prend pas en charge la recherche textuelle",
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
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Détail de la release",
  "indexerSearch.detail.publishDate": "Publiée",
  "indexerSearch.detail.releaseGroup": "Groupe de release",
  "indexerSearch.detail.openOnIndexer": "Ouvrir sur l'indexeur",
  "indexerSearch.detail.notAvailable": "Non communiqué",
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
  "grabDialog.client": "Client de téléchargement",
  "grabDialog.client.placeholder": "Choisir un client de téléchargement",
  "grabDialog.client.none": "Aucun client de téléchargement n'est activé.",
  "grabDialog.importPath": "Chemin d'import",
  "grabDialog.importPath.clientDefault": "valeur par défaut du client",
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
  "settings.requestDecisionHeld": "retenue",
  "search.keepFor": "Conserver pendant",
  "search.keepForForever": "Pour toujours",
  "search.keepForDays": "{{count}} jours",
  "search.keepForCustom": "Un nombre de jours…",
  "search.keepForCustomLabel": "Jours de conservation",
  "search.keepForHelp":
    "Combien de temps Scryer conserve ce média pour vous. Une fois le délai écoulé, une règle de cycle de vie peut le supprimer ; « pour toujours » n'expire jamais.",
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
    "No tags are defined yet. An administrator defines them in Settings > Tags.",
  "title.bulkAddTags": "Ajouter des étiquettes",
  "title.bulkRemoveTags": "Retirer des étiquettes",
  "title.catalogFilters.themes": "Thèmes",
  "title.catalogFilters.selectThemes": "Sélectionner des thèmes...",
  "title.catalogFilters.userTags": "Étiquettes",
  "title.catalogFilters.selectUserTags": "Sélectionner des étiquettes...",

  // Series-movie tags and the lifecycle tag actions (WP4). The long-form
  // sentences carry the English string where no translation is available yet,
  // the same way the WP3 block above does.
  "settings.titleTagSeriesMovieCount": "Films de série",
  "settings.lifecycleActionAddTags": "Ajouter des tags",
  "settings.lifecycleActionRemoveTags": "Retirer des tags",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Marqué pour suppression",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Caution: this template deletes the title and its files. It matches anything carrying the "remove" tag, after a week\'s grace, so tagging a title by hand is the whole trigger and untagging it inside the week calls the deletion off. Define "remove" in Settings > Tags first.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Marquer pour révision",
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
    "Déduit du nom de la piste, car la piste n'a pas de champ de langue.",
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
  "lists.filter.ratingScale": "Source de la note",
  "lists.filter.ratingPlaceholder": "Toutes",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Année de sortie",
  "lists.filter.yearFrom": "De",
  "lists.filter.yearTo": "À",
  "lists.filter.excludeGenres": "Ignorer des genres",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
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
  "lists.exclusions.addHeading": "Exclure un titre",
  "lists.exclusions.titleLabel": "Titre",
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
  "settings.refLifecycleWatcherUserId": "ID de l'utilisateur Scryer.",
  "settings.refLifecycleWatchProgressUserId": "ID de l'utilisateur Scryer.",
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
  "lists.tab.personal": "Personnel",
  "lists.accounts.heading": "Vos comptes",
  "lists.accounts.copy":
    "Connectez un compte pour suivre vos listes privées et listes à regarder. Vous seul pouvez voir vos comptes et listes personnelles.",
  "lists.accounts.connect": "Connecter",
  "lists.accounts.connected": "Connecté",
  "lists.accounts.reconnect": "Reconnecter",
  "lists.accounts.waiting":
    "Terminez l’autorisation dans la fenêtre du fournisseur. L’approbation est vérifiée automatiquement.",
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
  "settings.refLifecycleFactsWatchedByAnyone":
    "Si quelqu'un ayant un compte sur un serveur multimédia connecté l'a lu, lié à Scryer ou non ; ne nomme personne",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "Quand quelqu'un ayant un compte sur un serveur multimédia connecté l'a lu pour la dernière fois",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True lorsqu'un compte quelconque d'un serveur multimédia activé l'a lu, que ce compte soit lié ou non à un utilisateur Scryer ; pour les saisons et les séries, tout épisode diffusé compte. Inconnu avec le motif audience_not_read tant qu'une synchronisation des dernières 48 heures n'a pas lu tous les comptes de toutes les connexions activées, et avec les motifs habituels chaque fois que les faits de visionnage sont inconnus.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "Horodatage RFC3339 de la lecture la plus récente par un compte quelconque ; absent avec le motif never_watched lorsque personne ne l'a lu, et inconnu avec le motif play_time_missing (episode_play_time_missing pour les saisons et les séries) lorsqu'une lecture n'a pas d'heure enregistrée, ou audience_not_read lorsque tous les comptes n'ont pas été lus",
  "settings.lifecyclePreviewFacts": "Faits lus par la règle",
  "uiText.mON": "Surv.",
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
  "qualityProfile.decidedBy": "Décidé par : {{step}}",
  "qualityProfile.cutoffScore": "Score limite",
  "qualityProfile.cutoffScoreInfo":
    "Dès que le fichier sur le disque atteint ce score, le profil cesse de chercher des mises à niveau. Laissez vide pour ne pas utiliser de score limite.",
  "qualityProfile.cutoffScorePlaceholder": "Pas de score limite",
  "qualityProfile.decisionStepDrag": "Faire glisser pour réordonner {{value}}",
  "qualityProfile.decisionStepMoveUp": "Monter {{value}}",
  "qualityProfile.decisionStepMoveDown": "Descendre {{value}}",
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
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE": "Ce signalement n'est pas éligible à l'action sélectionnée.",
  "error.reason.MEDIA_RECYCLE_FAILED": "Le fichier n'a pas pu être supprimé.",
  "error.reason.MEDIA_DETAILS_TOO_LONG": "Les détails sont trop longs. Utilisez au plus 4096 caractères.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS": "Décrivez le problème lorsque le motif est « Autre chose ».",
  "error.reason.MEDIA_REASON_UNKNOWN": "Ce motif de signalement n'est pas reconnu.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE": "Ce fichier a d'autres liens physiques ; le supprimer ne libérerait donc pas d'espace. Marquez-le plutôt comme défectueux.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY": "Ce fichier est lié physiquement à sa copie de téléchargement. Supprimez les deux noms, ou annulez.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM": "La suppression d'un fichier signalé n'est pas prise en charge sur cette plateforme. Marquez-le plutôt comme défectueux.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE": "Cet élément est un fichier marqué comme défectueux pour son titre. Confirmez pour le restaurer et retirer ce marquage.",
};

export default fr;
